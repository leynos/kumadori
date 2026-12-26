//! Generated range properties for calendar dates, clocks, and UTC offsets.
//!
//! The validator's date and RFC 3339 predicates cover large numeric ranges, so
//! `proptest` checks them against an oracle computed from the generated
//! components with the Gregorian calendar and RFC 3339 syntax, not by
//! re-parsing the value through the validator. Explicit boundary rows pin the
//! century leap years and the clock and offset edges the generator is unlikely
//! to hit on its own.
//!
//! Scope: the oracle follows RFC 3339's syntax rules, including `T`/`t` and
//! `Z`/`z`, an offset equivalent of UTC 23:59 for a leap second, and the
//! note that `-00:00` means an unknown local offset that RFC 3339 still
//! permits. Whether a leap second was scheduled is not consulted.
//!
//! The runner comes from `support::test_runner`, so the `proptest!` macro is
//! not used, `PROPTEST_*` variables cannot change the case count, and the
//! disabled `fork` and `timeout` features start no subprocess.

use proptest::{prelude::*, strategy::BoxedStrategy};
use rstest::rstest;

use crate::{
    checks::Checks,
    faults::Fault,
    model::BaselineKind,
    support::test_runner,
    support_manifest::{Built, admissible},
    validate::validate,
};

/// The exact sorted fault list `validate` returns for `built`.
fn faults_of(built: &Built) -> Vec<Fault> {
    match validate(&built.manifest, &built.inputs, &Checks::all()) {
        Ok(()) => Vec::new(),
        Err(faults) => faults,
    }
}

/// Days in `month` of Gregorian `year`, by the calendar's definition.
fn month_length(year: u32, month: u32) -> u32 {
    match month {
        2 if leap_year(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => 0,
    }
}

/// Whether `year` obeys the Gregorian century rule.
fn leap_year(year: u32) -> bool {
    year.is_multiple_of(400) || (year.is_multiple_of(4) && !year.is_multiple_of(100))
}

/// A generated `YYYY-MM-DD` value and the oracle's verdict on its components.
fn date_strategy() -> impl Strategy<Value = (String, bool)> {
    let years = prop_oneof![
        prop::sample::select(vec![1899u32, 1900, 1999, 2000, 2100, 2400, 9999, 10_000]),
        1900u32..=9999,
    ];
    (years, 0u32..=13, 0u32..=32).prop_map(|(year, month, day)| {
        let value = format!("{year:04}-{month:02}-{day:02}");
        let valid = (1900..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=month_length(year, month)).contains(&day);
        (value, valid)
    })
}

/// A generated clock string and the oracle's verdict on its components.
fn clock_strategy() -> impl Strategy<Value = (String, bool)> {
    let fractions = prop_oneof![
        Just(None::<String>),
        Just(Some(String::new())),
        "[0-9]{1,9}".prop_map(Some),
        "[0-9a]{1,4}".prop_map(Some),
    ];
    (0u32..=24, 0u32..=60, 0u32..=61, fractions).prop_map(|(hours, minutes, seconds, fraction)| {
        let suffix = fraction
            .as_deref()
            .map_or_else(String::new, |part| format!(".{part}"));
        let value = format!("{hours:02}:{minutes:02}:{seconds:02}{suffix}");
        let fraction_ok = fraction
            .as_deref()
            .is_none_or(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()));
        let leap_second_ok = seconds < 60 || (hours == 23 && minutes == 59);
        let valid = hours <= 23 && minutes <= 59 && seconds <= 60 && fraction_ok && leap_second_ok;
        (value, valid)
    })
}

/// A generated signed UTC offset and the oracle's verdict on its components.
fn offset_strategy() -> impl Strategy<Value = (String, bool)> {
    (prop::sample::select(vec!['+', '-']), 0u32..=24, 0u32..=60).prop_map(
        |(sign, hours, minutes)| {
            let value = format!("{sign}{hours:02}:{minutes:02}");
            let valid = hours <= 23 && minutes <= 59;
            (value, valid)
        },
    )
}

/// The baseline field a range case writes, and the fault a rejected value
/// raises.
#[derive(Debug, Clone, Copy)]
enum Field {
    /// The first baseline's inspection date.
    Inspected,
    /// The tracker baseline's retrieval time.
    Retrieved,
}

impl Field {
    /// Write `value` into the field and return the fault a rejected value
    /// raises, or an error when the admissible fixture lacks the baseline.
    fn write(self, built: &mut Built, value: &str) -> Result<Fault, TestCaseError> {
        match self {
            Self::Inspected => {
                let Some(baseline) = built.manifest.baselines.first_mut() else {
                    return Err(TestCaseError::fail(
                        "the admissible manifest must carry a baseline",
                    ));
                };
                baseline.inspected = value.to_owned();
                Ok(Fault::InvalidInspectedDate {
                    baseline: baseline.id.clone(),
                })
            }
            Self::Retrieved => {
                let Some(tracker) = built
                    .manifest
                    .baselines
                    .iter_mut()
                    .find(|baseline| baseline.kind == BaselineKind::Tracker)
                else {
                    return Err(TestCaseError::fail(
                        "the admissible register must carry a tracker baseline",
                    ));
                };
                tracker.retrieved = Some(value.to_owned());
                Ok(Fault::MissingBaselineRetrieved {
                    baseline: tracker.id.clone(),
                })
            }
        }
    }
}

/// Write `value` into `field` and compare the faults with the oracle's verdict.
fn check_field(field: Field, value: &str, valid: bool) -> Result<(), TestCaseError> {
    let mut built = admissible();
    let fault = field.write(&mut built, value)?;
    let expected = if valid { Vec::new() } else { vec![fault] };
    let actual = faults_of(&built);
    if actual == expected {
        Ok(())
    } else {
        Err(TestCaseError::fail(format!(
            "`{value}`: predicted {expected:?}, got {actual:?}"
        )))
    }
}

/// A generated range property: the field it writes and how it generates.
#[derive(Debug, Clone, Copy)]
enum RangeKind {
    /// Calendar dates written to the inspection date.
    CalendarDate,
    /// Clock times written to the retrieval timestamp.
    ClockTime,
    /// Signed UTC offsets written to the retrieval timestamp.
    UtcOffset,
}

impl RangeKind {
    /// Generate a value and its oracle verdict, then check the validator
    /// against the oracle.
    fn strategy(self) -> BoxedStrategy<Result<(), TestCaseError>> {
        match self {
            Self::CalendarDate => date_strategy()
                .prop_map(|(value, valid)| check_field(Field::Inspected, &value, valid))
                .boxed(),
            Self::ClockTime => clock_strategy()
                .prop_map(|(clock, valid)| {
                    check_field(Field::Retrieved, &format!("2026-12-24T{clock}Z"), valid)
                })
                .boxed(),
            Self::UtcOffset => offset_strategy()
                .prop_map(|(offset, valid)| {
                    check_field(
                        Field::Retrieved,
                        &format!("2026-12-24T12:00:00{offset}"),
                        valid,
                    )
                })
                .boxed(),
        }
    }
}

#[rstest]
#[case(RangeKind::CalendarDate)]
#[case(RangeKind::ClockTime)]
#[case(RangeKind::UtcOffset)]
fn generated_ranges_match_their_oracles(#[case] kind: RangeKind) {
    let mut runner = test_runner(file!());
    let strategy = kind.strategy();
    let outcome = runner.run(&strategy, |outcome| outcome);
    assert!(
        outcome.is_ok(),
        "{kind:?} property must hold over the generated range, got {}",
        outcome
            .err()
            .map_or_else(String::new, |err| err.to_string())
    );
}

#[rstest]
#[case(Field::Inspected, "1900-02-28", true)]
#[case(Field::Inspected, "1900-02-29", false)]
#[case(Field::Inspected, "2000-02-29", true)]
#[case(Field::Inspected, "2100-02-29", false)]
#[case(Field::Inspected, "2400-02-29", true)]
#[case(Field::Inspected, "1899-12-31", false)]
#[case(Field::Inspected, "9999-12-31", true)]
#[case(Field::Inspected, "10000-01-01", false)]
#[case(Field::Inspected, "2026-00-10", false)]
#[case(Field::Inspected, "2026-01-00", false)]
#[case(Field::Inspected, "2026-04-31", false)]
#[case(Field::Inspected, "2026-12-31", true)]
#[case(Field::Retrieved, "2026-12-24T00:00:00Z", true)]
#[case(Field::Retrieved, "2026-12-24T23:59:60Z", true)]
#[case(Field::Retrieved, "2026-12-24T12:00:60Z", false)]
#[case(Field::Retrieved, "2026-12-24T23:58:60Z", false)]
#[case(Field::Retrieved, "2026-12-24T00:59:60+01:00", true)]
#[case(Field::Retrieved, "2026-12-24T18:59:60-05:00", true)]
#[case(Field::Retrieved, "2026-12-24T23:59:60+01:00", false)]
#[case(Field::Retrieved, "2026-12-24t23:59:60z", true)]
#[case(Field::Retrieved, "2026-12-24T23:59:59.123456Z", true)]
#[case(Field::Retrieved, "2026-12-24T24:00:00Z", false)]
#[case(Field::Retrieved, "2026-12-24T23:60:00Z", false)]
#[case(Field::Retrieved, "2026-12-24T23:59:61Z", false)]
#[case(Field::Retrieved, "2026-12-24T23:59:59.Z", false)]
#[case(Field::Retrieved, "2026-12-24T23:59:59.1aZ", false)]
#[case(Field::Retrieved, "2026-12-24T1:00:00Z", false)]
#[case(Field::Retrieved, "2026-12-24t23:59:59Z", true)]
#[case(Field::Retrieved, "2026-12-24T12:00:00z", true)]
#[case(Field::Retrieved, "2026-12-24T12:00:00", false)]
#[case(Field::Retrieved, "2026-12-24T12:00:00+00:00", true)]
#[case(Field::Retrieved, "2026-12-24T12:00:00-00:00", true)]
#[case(Field::Retrieved, "2026-12-24T12:00:00+23:59", true)]
#[case(Field::Retrieved, "2026-12-24T12:00:00+24:00", false)]
#[case(Field::Retrieved, "2026-12-24T12:00:00-24:00", false)]
#[case(Field::Retrieved, "2026-12-24T12:00:00+00:60", false)]
#[case(Field::Retrieved, "2026-12-24T12:00:00+2:00", false)]
#[case(Field::Retrieved, "2026-12-24T12:00:00+02:0", false)]
#[case(Field::Retrieved, "2026-12-24T12:00:00+02:00:00", false)]
#[case(Field::Retrieved, "1900-02-29T00:00:00Z", false)]
#[case(Field::Retrieved, "2000-02-29T00:00:00Z", true)]
#[case(Field::Retrieved, "2100-02-29T00:00:00Z", false)]
fn boundary_values_follow_the_calendar_and_clock_rules(
    #[case] field: Field,
    #[case] value: &str,
    #[case] valid: bool,
) {
    let outcome = check_field(field, value, valid);
    assert!(
        outcome.is_ok(),
        "{value}: expected valid={valid}, got {}",
        outcome
            .err()
            .map_or_else(String::new, |err| err.to_string())
    );
}
