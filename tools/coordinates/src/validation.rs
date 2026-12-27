//! Compare Standard, Compat and Rogue at the raw UTF-8 ingestion boundary.
//! Borrow a valid &str or return InvalidEncoding with valid_up_to and error_len
//! so callers can distinguish truncated input from invalid sequences.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Backend {
    Standard,
    Compat,
    Rogue,
}

#[derive(Debug, PartialEq)]
pub(super) struct InvalidEncoding {
    valid_up_to: usize,
    error_len: Option<usize>,
}

impl Backend {
    /// For example, a truncated leading byte produces an unknown error length.
    pub(super) fn read(self, bytes: &[u8]) -> Result<&str, InvalidEncoding> {
        macro_rules! checked {
            ($result:expr) => {
                $result.map_err(|error| InvalidEncoding {
                    valid_up_to: error.valid_up_to(),
                    error_len: error.error_len(),
                })
            };
        }
        match self {
            Self::Standard => checked!(std::str::from_utf8(bytes)),
            Self::Compat => checked!(simdutf8::compat::from_utf8(bytes)),
            Self::Rogue => checked!(rogue_unit::utf8::validate(bytes)),
        }
    }
}

#[cfg(test)]
mod tests {
    //! Differential checks include the final partial vector.
    use rstest::rstest;

    use super::*;

    fn compare(bytes: &[u8]) {
        let expected = std::str::from_utf8(bytes).map_err(|e| InvalidEncoding {
            valid_up_to: e.valid_up_to(),
            error_len: e.error_len(),
        });
        for backend in [Backend::Standard, Backend::Compat, Backend::Rogue] {
            let actual = backend.read(bytes);
            assert_eq!(actual, expected, "{backend:?} disagrees for {bytes:?}");
            if let Ok(text) = actual {
                assert_eq!(
                    text.as_ptr(),
                    bytes.as_ptr(),
                    "{backend:?} copied the input"
                );
            }
        }
    }

    #[rstest]
    #[case(b"\xc0\x80")]
    #[case(b"\xe0\x80\x80")]
    #[case(b"\xed\xa0\x80")]
    #[case(b"\xf4\x90\x80\x80")]
    #[case(b"\xff")]
    #[case(b"\x80")]
    #[case("é".as_bytes())]
    #[case("界".as_bytes())]
    #[case("😀".as_bytes())]
    fn edges(#[case] sequence: &[u8]) {
        for start in 0..=132 {
            for length in 1..=sequence.len() {
                let mut bytes = vec![b'a'; start];
                bytes.extend_from_slice(&sequence[..length]);
                compare(&bytes);
                bytes.extend([b'z'; 67]);
                compare(&bytes);
            }
        }
    }

    #[test]
    fn arbitrary_bytes() {
        let mut runner = proptest::test_runner::TestRunner::deterministic();
        runner
            .run(
                &proptest::collection::vec(proptest::prelude::any::<u8>(), 0..4097),
                |bytes| {
                    compare(&bytes);
                    Ok(())
                },
            )
            .expect("byte differential must agree");
    }
}
