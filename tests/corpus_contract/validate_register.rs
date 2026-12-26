//! Register, citation, waiver, and owner well-formedness (`INV-9`).
//!
//! These checks cover the shapes that do not depend on another record: a
//! baseline's pin, issue, retrieval time, and inspection date; a citation's
//! path, line range, status line, and reference; a waiver's reason; and an
//! owner's identifier, side, and tracker reference.

use std::collections::BTreeSet;

use crate::{
    faults::{CitationSite, Fault},
    model::{BaselineKind, CitationClass, OwnerRole, OwnerSide},
    records::{Baseline, Citation, Manifest, Owner},
    validate::is_present,
};

/// `INV-9`: baselines, owners, citations, and waivers are well-formed.
pub(crate) fn check_register_wellformedness(manifest: &Manifest) -> Vec<Fault> {
    let mut faults = Vec::new();
    faults.extend(check_baselines(&manifest.baselines));
    faults.extend(check_owners(&manifest.owners));
    for case in &manifest.cases {
        let site = CitationSite::Case(case.id.clone());
        faults.extend(check_citation(&case.citation, &site));
        if let Some(citation) = &case.contract_citation {
            faults.extend(check_citation(citation, &site));
        }
    }
    for waiver in &manifest.waivers {
        faults.extend(check_waiver(waiver));
    }
    faults
}

/// Baseline identifiers are unique and each baseline record is well-formed.
fn check_baselines(baselines: &[Baseline]) -> Vec<Fault> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut faults = Vec::new();
    for baseline in baselines {
        if !seen.insert(baseline.id.as_str()) {
            faults.push(Fault::DuplicateBaseline {
                baseline: baseline.id.clone(),
            });
        }
        faults.extend(check_baseline_record(baseline));
    }
    faults
}

/// Owner identifiers are unique, non-blank, and side and tracker are sane.
fn check_owners(owners: &[Owner]) -> Vec<Fault> {
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut faults = Vec::new();
    for owner in owners {
        if !is_present(&owner.id) {
            faults.push(Fault::OwnerBlankId);
        } else if !seen.insert(owner.id.as_str()) {
            faults.push(Fault::DuplicateOwner {
                owner: owner.id.clone(),
            });
        }
        if owner
            .tracker
            .as_deref()
            .is_some_and(|tracker| !is_present(tracker))
        {
            faults.push(Fault::OwnerBlankTracker {
                owner: owner.id.clone(),
            });
        }
    }
    faults
}

/// One baseline's pin, issue, retrieval time, and inspection date are shaped
/// as its kind requires.
fn check_baseline_record(baseline: &Baseline) -> Vec<Fault> {
    let mut faults = Vec::new();
    let id = baseline.id.clone();
    match baseline.kind {
        BaselineKind::DefaultBranch | BaselineKind::OpenPullRequest => {
            faults.extend(check_commit_pin(&id, baseline.pin.as_deref()));
        }
        BaselineKind::Tracker => {
            faults.extend(check_tracker_fields(baseline));
        }
    }
    if !is_date(&baseline.inspected) {
        faults.push(Fault::InvalidInspectedDate { baseline: id });
    }
    faults
}

/// A commit-kind baseline carries exactly one 40-digit lowercase pin.
fn check_commit_pin(id: &str, pin: Option<&str>) -> Vec<Fault> {
    match pin {
        None => vec![Fault::MissingBaselinePin {
            baseline: id.to_owned(),
        }],
        Some(value) if !is_commit_pin(value) => vec![Fault::InvalidBaselinePin {
            baseline: id.to_owned(),
        }],
        Some(_) => Vec::new(),
    }
}

/// A tracker baseline has no pin, an issue number, and a retrieval time.
fn check_tracker_fields(baseline: &Baseline) -> Vec<Fault> {
    let id = baseline.id.clone();
    let mut faults = Vec::new();
    if baseline.pin.is_some() {
        faults.push(Fault::UnexpectedBaselinePin {
            baseline: id.clone(),
        });
    }
    if baseline.issue.is_none() {
        faults.push(Fault::MissingBaselineIssue {
            baseline: id.clone(),
        });
    }
    if !baseline.retrieved.as_deref().is_some_and(is_rfc3339) {
        faults.push(Fault::MissingBaselineRetrieved { baseline: id });
    }
    faults
}

/// Forty lowercase hexadecimal digits.
fn is_commit_pin(value: &str) -> bool {
    value.len() == 40
        && value
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The timezone designator closing an RFC 3339 timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Designator<'a> {
    /// `Z` or `z`, UTC.
    Utc,
    /// A signed `HH:MM` numeric offset, sign included.
    Offset(&'a str),
}

/// A `YYYY-MM-DD` date in the Gregorian calendar within the supported years.
fn is_date(value: &str) -> bool {
    let Some((year, month, day)) = split_date(value) else {
        return false;
    };
    (1900..=9999).contains(&year)
        && (1..=12).contains(&month)
        && (1..=days_in_month(year, month)).contains(&day)
}

/// Number of days in `month` of Gregorian `year`, or zero for a bad month.
fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// Whether `year` is a Gregorian leap year.
fn is_leap_year(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

/// Split a `YYYY-MM-DD` date into three numbers, or `None` if malformed.
fn split_date(value: &str) -> Option<(u32, u32, u32)> {
    let mut parts = value.split('-');
    let (Some(year), Some(month), Some(day), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return None;
    };
    if [year.len(), month.len(), day.len()] != [4, 2, 2] {
        return None;
    }
    Some((
        parse_digits(year)?,
        parse_digits(month)?,
        parse_digits(day)?,
    ))
}

/// Parse a short run of ASCII digits, rejecting any other byte.
fn parse_digits(value: &str) -> Option<u32> {
    value.bytes().try_fold(0u32, |acc, byte| {
        byte.is_ascii_digit()
            .then(|| acc * 10 + u32::from(byte - b'0'))
    })
}

/// An RFC 3339 timestamp: a calendar date, `T` or `t`, a clock, and a
/// timezone designator. An unqualified local time is not RFC 3339. Seconds
/// may be 60 only at 23:59:60 UTC or its offset equivalent, because RFC 3339
/// places leap seconds at that instant; whether a leap second was scheduled
/// is not consulted.
fn is_rfc3339(value: &str) -> bool {
    let Some((date, time)) = value.split_once(['T', 't']) else {
        return false;
    };
    is_date(date)
        && split_time_offset(time)
            .is_some_and(|(clock, designator)| designator.is_valid() && is_clock(clock, designator))
}

impl Designator<'_> {
    /// Whether the designator is UTC or a `HH:MM` numeric offset within RFC
    /// 3339 ranges.
    fn is_valid(self) -> bool {
        match self {
            Self::Utc => true,
            Self::Offset(offset) => format_offset(offset).is_some(),
        }
    }

    /// The UTC offset in minutes: zero for UTC, signed for a numeric offset.
    fn offset_minutes(self) -> Option<i32> {
        match self {
            Self::Utc => Some(0),
            Self::Offset(offset) => format_offset(offset),
        }
    }
}

/// Split a time into its clock and timezone designator, or `None` when the
/// designator is missing.
fn split_time_offset(time: &str) -> Option<(&str, Designator<'_>)> {
    if let Some(clock) = time.strip_suffix(['Z', 'z']) {
        return Some((clock, Designator::Utc));
    }
    let (clock, offset) = time.split_at_checked(time.rfind(['+', '-'])?)?;
    Some((clock, Designator::Offset(offset)))
}

/// A `HH:MM:SS` clock within RFC 3339 ranges, optionally with a fractional
/// part, whose leap second, if any, falls at 23:59 UTC for `offset_minutes`.
fn is_clock(value: &str, designator: Designator<'_>) -> bool {
    let (hms, fraction) = split_fraction(value);
    Clock::parse(hms).is_some_and(|clock| {
        clock.is_within_ranges()
            && fraction.is_none_or(is_fraction)
            && clock.leap_second_falls_at_utc_2359(designator)
    })
}

/// Split a clock into its `HH:MM:SS` part and its optional fractional part.
fn split_fraction(value: &str) -> (&str, Option<&str>) {
    value
        .split_once('.')
        .map_or((value, None), |(hms, fraction)| (hms, Some(fraction)))
}

/// A parsed `HH:MM:SS` clock.
#[derive(Debug, Clone, Copy)]
struct Clock {
    /// Hour of the day.
    hours: u32,
    /// Minute of the hour.
    minutes: u32,
    /// Second of the minute; 60 is a leap second.
    seconds: u32,
}

impl Clock {
    /// Parse a `HH:MM:SS` clock of three two-digit fields, or `None` when it
    /// is malformed.
    fn parse(hms: &str) -> Option<Self> {
        let parts: Vec<&str> = hms.split(':').collect();
        let [hours, minutes, seconds] = parts.as_slice() else {
            return None;
        };
        if ![hours, minutes, seconds]
            .iter()
            .all(|field| field.len() == 2)
        {
            return None;
        }
        Some(Self {
            hours: parse_digits(hours)?,
            minutes: parse_digits(minutes)?,
            seconds: parse_digits(seconds)?,
        })
    }

    /// Whether the fields are within 00–23 hours, 00–59 minutes, and 00–60
    /// seconds.
    fn is_within_ranges(self) -> bool {
        self.hours <= 23 && self.minutes <= 59 && self.seconds <= 60
    }

    /// The minute of a UTC day this clock names at `designator`, or `None`
    /// when the designator is out of range.
    fn utc_minute(self, designator: Designator<'_>) -> Option<i64> {
        let offset = designator.offset_minutes()?;
        let local = i64::from(self.hours) * 60 + i64::from(self.minutes);
        Some((local - i64::from(offset)).rem_euclid(24 * 60))
    }

    /// Whether second 60, if present, falls at 23:59 UTC for `designator`,
    /// the only minute RFC 3339 allows a leap second to begin.
    fn leap_second_falls_at_utc_2359(self, designator: Designator<'_>) -> bool {
        const LEAP_SECOND_MINUTE: i64 = 23 * 60 + 59;
        self.seconds < 60 || self.utc_minute(designator) == Some(LEAP_SECOND_MINUTE)
    }
}

/// Whether `fraction` is a non-empty run of ASCII digits.
fn is_fraction(fraction: &str) -> bool {
    !fraction.is_empty() && fraction.bytes().all(|byte| byte.is_ascii_digit())
}

/// A signed `HH:MM` numeric offset within RFC 3339 ranges, as minutes east
/// of UTC.
fn format_offset(offset: &str) -> Option<i32> {
    let (sign, rest) = offset.split_at_checked(1)?;
    let direction = match sign {
        "+" => 1,
        "-" => -1,
        _ => return None,
    };
    let (hour_field, minute_field) = rest.split_once(':')?;
    if hour_field.len() != 2 || minute_field.len() != 2 {
        return None;
    }
    let hours = parse_digits(hour_field)?;
    let minutes = parse_digits(minute_field)?;
    if hours > 23 || minutes > 59 {
        return None;
    }
    let magnitude = i32::try_from(hours * 60 + minutes).ok()?;
    Some(direction * magnitude)
}

/// A waiver's reason is non-blank and its citation is well-formed.
fn check_waiver(waiver: &crate::records::Waiver) -> Vec<Fault> {
    let mut faults = Vec::new();
    if !is_present(&waiver.reason) {
        faults.push(Fault::WaiverBlankReason {
            consumer: waiver.consumer,
            requirement: waiver.requirement,
        });
    }
    let site = CitationSite::Waiver {
        consumer: waiver.consumer,
        requirement: waiver.requirement,
    };
    faults.extend(check_citation(&waiver.citation, &site));
    faults
}

/// A citation is shaped as its class requires.
fn check_citation(citation: &Citation, site: &CitationSite) -> Vec<Fault> {
    match citation.class {
        CitationClass::Code | CitationClass::Document => check_span_citation(citation, site),
        CitationClass::Tracker => check_reference_citation(citation, site),
    }
}

/// A code or document citation has a path, a valid line range, and, for a
/// document, a status line.
fn check_span_citation(citation: &Citation, site: &CitationSite) -> Vec<Fault> {
    let mut faults = Vec::new();
    if !citation.path.as_deref().is_some_and(is_present) {
        faults.push(Fault::CitationMissingPath { site: site.clone() });
    }
    match citation.lines {
        None => faults.push(Fault::CitationMissingLines { site: site.clone() }),
        Some([first, last]) if first < 1 || first > last => {
            faults.push(Fault::CitationInvalidLineRange { site: site.clone() });
        }
        Some(_) => {}
    }
    if citation.class == CitationClass::Document
        && !citation.document_status.as_deref().is_some_and(is_present)
    {
        faults.push(Fault::CitationMissingDocumentStatus { site: site.clone() });
    }
    faults
}

/// A tracker citation has a non-blank reference.
fn check_reference_citation(citation: &Citation, site: &CitationSite) -> Vec<Fault> {
    if citation.reference.as_deref().is_some_and(is_present) {
        Vec::new()
    } else {
        vec![Fault::CitationMissingReference { site: site.clone() }]
    }
}

/// The side a role's owner is expected to come from.
pub(crate) const fn expected_side(role: OwnerRole) -> OwnerSide {
    match role {
        OwnerRole::Case => OwnerSide::Kumadori,
        OwnerRole::Behaviour => OwnerSide::Consumer,
    }
}
