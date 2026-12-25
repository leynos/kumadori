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
    /// `Z`, UTC.
    Utc,
    /// A signed `HH:MM` numeric offset.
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
    if !has_date_widths(year, month, day) {
        return None;
    }
    Some((
        parse_digits(year)?,
        parse_digits(month)?,
        parse_digits(day)?,
    ))
}

/// Whether the three date parts have their fixed widths.
fn has_date_widths(year: &str, month: &str, day: &str) -> bool {
    [year.len(), month.len(), day.len()] == [4, 2, 2]
}

/// Parse a short run of ASCII digits, rejecting any other byte.
fn parse_digits(value: &str) -> Option<u32> {
    value.bytes().try_fold(0u32, |acc, byte| {
        byte.is_ascii_digit()
            .then(|| acc * 10 + u32::from(byte - b'0'))
    })
}

/// An RFC 3339 timestamp: a calendar date, `T`, a clock, and a timezone
/// designator. An unqualified local time is not RFC 3339.
fn is_rfc3339(value: &str) -> bool {
    let Some((date, time)) = value.split_once('T') else {
        return false;
    };
    if !is_date(date) {
        return false;
    }
    let Some((clock, designator)) = split_time_offset(time) else {
        return false;
    };
    is_clock(clock)
        && match designator {
            Designator::Utc => true,
            Designator::Offset(offset) => is_offset(offset),
        }
}

/// Split a time into its clock and timezone designator, or `None` when the
/// designator is missing.
fn split_time_offset(time: &str) -> Option<(&str, Designator<'_>)> {
    if let Some(clock) = time.strip_suffix('Z') {
        return Some((clock, Designator::Utc));
    }
    time.rsplit_once(['+', '-'])
        .map(|(clock, offset)| (clock, Designator::Offset(offset)))
}

/// A `HH:MM:SS` clock within RFC 3339 ranges, optionally with a fractional
/// part. Seconds may be 60 for a leap second.
fn is_clock(value: &str) -> bool {
    let (hms, fraction) = match value.split_once('.') {
        Some((hms, fraction)) => (hms, Some(fraction)),
        None => (value, None),
    };
    let parts: Vec<&str> = hms.split(':').collect();
    let [hour_text, minute_text, second_text] = parts.as_slice() else {
        return false;
    };
    let Some((hours, minutes, seconds)) = clock_values(hour_text, minute_text, second_text) else {
        return false;
    };
    hours <= 23
        && minutes <= 59
        && seconds <= 60
        && fraction
            .is_none_or(|part| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit()))
}

/// Parse the three two-digit clock fields.
fn clock_values(hours: &str, minutes: &str, seconds: &str) -> Option<(u32, u32, u32)> {
    if ![hours, minutes, seconds]
        .iter()
        .all(|field| field.len() == 2)
    {
        return None;
    }
    Some((
        parse_digits(hours)?,
        parse_digits(minutes)?,
        parse_digits(seconds)?,
    ))
}

/// A `HH:MM` numeric offset within RFC 3339 ranges.
fn is_offset(offset: &str) -> bool {
    let Some((hours, minutes)) = offset.split_once(':') else {
        return false;
    };
    if hours.len() != 2 || minutes.len() != 2 {
        return false;
    }
    parse_digits(hours).is_some_and(|value| value <= 23)
        && parse_digits(minutes).is_some_and(|value| value <= 59)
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
