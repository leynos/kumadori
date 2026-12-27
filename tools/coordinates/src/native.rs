//! Keep native invocation evidence separate from strict source ingestion.
//! Capture Unix bytes and Windows code units without deriving source spans.
//! The benchmark routes source through the supplied analysis closure instead.
#[derive(Debug, PartialEq)]
pub(super) enum Native<'a> {
    Unix(&'a [u8]),
    Windows(&'a [u16]),
}

pub(super) enum Request<'a> {
    Source(&'a [u8]),
    Invocation(&'a [Native<'a>]),
}

/// Portable tagged evidence has no slot for a source span.
#[derive(Debug, PartialEq)]
pub(super) enum Argument {
    Unix(Vec<u8>),
    Windows(Vec<[u8; 2]>),
}

impl Argument {
    fn capture(value: &Native<'_>) -> Self {
        match value {
            Native::Unix(bytes) => Self::Unix(bytes.to_vec()),
            Native::Windows(units) => {
                Self::Windows(units.iter().map(|u| u.to_le_bytes()).collect())
            }
        }
    }

    fn preserves(&self, value: &Native<'_>) -> bool {
        match (self, value) {
            (Self::Unix(bytes), Native::Unix(original)) => bytes.as_slice() == *original,
            (Self::Windows(pairs), Native::Windows(original)) => pairs
                .iter()
                .copied()
                .map(u16::from_le_bytes)
                .eq(original.iter().copied()),
            _ => false,
        }
    }
}

#[derive(Debug, PartialEq)]
pub(super) enum Evidence {
    Syntax(crate::Probe<crate::Outcome>),
    Arguments(Vec<Argument>),
}

/// Route a source to analysis or preserve each native argument in order.
pub(super) fn inspect(
    request: Request<'_>,
    analyse: impl FnOnce(&[u8]) -> crate::Probe<crate::Outcome>,
) -> Evidence {
    match request {
        Request::Source(bytes) => Evidence::Syntax(analyse(bytes)),
        Request::Invocation(args) => {
            Evidence::Arguments(args.iter().map(Argument::capture).collect())
        }
    }
}

/// Check the argument count as well as each tagged payload in order.
fn verify(args: &[Argument], values: &[Native<'_>]) -> crate::Probe<()> {
    if args.len() != values.len()
        || !args
            .iter()
            .zip(values)
            .all(|(stored, input)| stored.preserves(input))
    {
        return Err("native evidence lost argument data");
    }
    Ok(())
}

/// Report the number of verified arguments, including both empty values.
///
/// For example, the Unix and Windows fixture pairs together yield `Ok(4)`.
pub(super) fn probe() -> crate::Probe<usize> {
    let mut verified = 0;
    for values in [
        [Native::Unix(b""), Native::Unix(&[0xff])],
        [Native::Windows(&[]), Native::Windows(&[0xd800])],
    ] {
        let Evidence::Arguments(args) = inspect(Request::Invocation(&values), |_| {
            Err("native data reached the parser")
        }) else {
            return Err("unexpected syntax evidence");
        };
        verify(&args, &values)?;
        verified += args.len();
    }
    Ok(verified)
}

#[cfg(test)]
mod tests {
    //! Check the actual dispatch path, native platform adapter and negative controls.
    use rstest::rstest;

    use super::*;
    use crate::index::Layout;
    #[test]
    fn both_native_probes_run() {
        assert_eq!(probe(), Ok(4), "expected two complete argument pairs");
    }

    #[rstest]
    #[case::unix(vec![Argument::Unix(vec![0xfe])], Native::Unix(&[0xff]))]
    #[case::windows(vec![Argument::Windows(vec![[0, 0xd9]])], Native::Windows(&[0xd800]))]
    #[case::missing(vec![], Native::Unix(&[]))]
    #[case::extra(vec![Argument::Unix(vec![]), Argument::Unix(vec![])], Native::Unix(&[]))]
    #[case::unix_as_windows(vec![Argument::Windows(vec![])], Native::Unix(&[]))]
    #[case::windows_as_unix(vec![Argument::Unix(vec![])], Native::Windows(&[]))]
    fn reject_changed_evidence(#[case] stored: Vec<Argument>, #[case] original: Native<'_>) {
        assert_eq!(
            verify(&stored, &[original]),
            Err("native evidence lost argument data"),
            "accepted altered evidence {stored:?}"
        );
    }

    #[rstest]
    fn separate_native_input(
        #[values(
            crate::Backend::Standard,
            crate::Backend::Compat,
            crate::Backend::Rogue
        )]
        backend: crate::Backend,
    ) {
        let calls = std::cell::Cell::new(0);
        let analyse = |bytes: &[u8]| {
            calls.set(calls.get() + 1);
            crate::analyse(bytes, backend, Layout::Sparse, false)
        };
        assert_eq!(
            inspect(Request::Source(&[0xff]), analyse),
            Evidence::Syntax(Ok(crate::Outcome::Invalid)),
            "invalid text accepted"
        );
        assert_eq!(calls.get(), 1, "source probe must exercise the validator");
        let unix = [Native::Unix(b""), Native::Unix(&[0xff])];
        let windows = [Native::Windows(&[]), Native::Windows(&[0xd800, 0x1234])];
        for args in [&unix, &windows] {
            let Evidence::Arguments(values) = inspect(Request::Invocation(args), analyse) else {
                panic!("native input gained syntax evidence")
            };
            assert_eq!(values.len(), args.len(), "argument count changed");
            for (value, original) in values.iter().zip(args) {
                assert!(value.preserves(original), "native value changed: {value:?}");
            }
        }
        assert_eq!(calls.get(), 1, "native input entered source validation");
        let repaired = Argument::Windows(vec![0xfffd_u16.to_le_bytes(), 0x1234_u16.to_le_bytes()]);
        assert!(
            !repaired.preserves(&windows[1]),
            "replacement character escaped detection"
        );
        assert!(
            !Argument::Unix("\u{fffd}".as_bytes().to_vec()).preserves(&unix[1]),
            "repaired bytes escaped detection"
        );
    }

    #[cfg(unix)]
    #[test]
    fn unix_os_value_round_trip() {
        use std::os::unix::ffi::{OsStrExt, OsStringExt};
        let original = std::ffi::OsStr::from_bytes(b"arg\xff");
        let Argument::Unix(bytes) = Argument::capture(&Native::Unix(original.as_bytes())) else {
            panic!("Unix tag lost")
        };
        assert_eq!(
            std::ffi::OsString::from_vec(bytes),
            original,
            "Unix bytes changed"
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_os_value_round_trip() {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let original = std::ffi::OsString::from_wide(&[0xd800, 0x61]);
        let units: Vec<_> = original.encode_wide().collect();
        let Argument::Windows(pairs) = Argument::capture(&Native::Windows(&units)) else {
            panic!("Windows tag lost")
        };
        let restored: Vec<_> = pairs.into_iter().map(u16::from_le_bytes).collect();
        assert_eq!(
            std::ffi::OsString::from_wide(&restored),
            original,
            "Windows units changed"
        );
    }
}

#[cfg(test)]
mod properties {
    //! Preserve arbitrary native data, including empty and ill-formed values.
    use proptest::prelude::*;

    use super::*;

    #[test]
    fn arbitrary_arguments() {
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        let data = (
            prop::collection::vec(any::<u8>(), 0..128),
            prop::collection::vec(any::<u16>(), 0..128),
        );
        runner
            .run(&data, |(bytes, units)| {
                let unix = Argument::capture(&Native::Unix(&bytes));
                let windows = Argument::capture(&Native::Windows(&units));
                prop_assert!(unix.preserves(&Native::Unix(&bytes)));
                prop_assert!(windows.preserves(&Native::Windows(&units)));
                prop_assert!(!unix.preserves(&Native::Windows(&units)));
                prop_assert!(!windows.preserves(&Native::Unix(&bytes)));
                prop_assert_eq!(unix, Argument::Unix(bytes));
                let expected = units
                    .into_iter()
                    .map(|u| [u as u8, (u >> 8) as u8])
                    .collect();
                prop_assert_eq!(windows, Argument::Windows(expected));
                Ok(())
            })
            .expect("native evidence must retain exact tagged data");
    }
}
