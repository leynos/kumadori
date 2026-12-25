//! Rendering of register, traceability-matrix, and fault-report output.
//!
//! The document-agreement test (`L-2`) compares the cells of the marked tables
//! in `docs/consumer-baselines.md` with the cells rendered here, so the tables
//! live in one place and survive `make fmt` re-aligning them. Fault reports
//! render one line per fault with its class name; a `Fault` carries no input
//! bytes, so a rendered report cannot leak source text.

use std::collections::BTreeSet;

use crate::{
    faults::Fault,
    model::{BaselineKind, Consumer, Requirement},
    records::{Baseline, Manifest},
};

/// Render the baseline register: a header row and one row per baseline.
pub(crate) fn render_register(manifest: &Manifest) -> Vec<Vec<String>> {
    let mut rows = vec![header(&[
        "ID",
        "Consumer",
        "Repository",
        "Kind",
        "Pin",
        "Inspected",
    ])];
    for baseline in &manifest.baselines {
        rows.push(vec![
            baseline.id.clone(),
            baseline.consumer.as_str().to_owned(),
            baseline.repository.clone(),
            baseline_kind_name(baseline.kind).to_owned(),
            pin_cell(baseline),
            baseline.inspected.clone(),
        ]);
    }
    rows
}

/// The spelling a document table uses for a baseline kind.
pub(crate) const fn baseline_kind_name(kind: BaselineKind) -> &'static str {
    match kind {
        BaselineKind::DefaultBranch => "default-branch",
        BaselineKind::OpenPullRequest => "open-pull-request",
        BaselineKind::Tracker => "tracker",
    }
}

/// A baseline's pin cell: the commit for a commit kind, or the issue and
/// retrieval time for a tracker.
fn pin_cell(baseline: &Baseline) -> String {
    match baseline.kind {
        BaselineKind::Tracker => match (baseline.issue, baseline.retrieved.as_deref()) {
            (Some(issue), Some(retrieved)) => format!("issue #{issue}, retrieved {retrieved}"),
            _ => "unrecorded".to_owned(),
        },
        BaselineKind::DefaultBranch | BaselineKind::OpenPullRequest => {
            baseline.pin.clone().unwrap_or_default()
        }
    }
}

/// Render the traceability matrix: a header row and one row per consumer.
/// Each cell lists the counting cases for that consumer and requirement, or
/// `waiver` when only a waiver covers it, or `none`.
pub(crate) fn render_matrix(manifest: &Manifest) -> Vec<Vec<String>> {
    let mut header_cells = vec!["Consumer".to_owned()];
    header_cells.extend(Requirement::ALL.iter().map(|req| req.as_str().to_owned()));
    let mut rows = vec![header_cells];
    for consumer in Consumer::ALL {
        let mut row = vec![consumer.as_str().to_owned()];
        for requirement in Requirement::ALL {
            row.push(matrix_cell(manifest, consumer, requirement));
        }
        rows.push(row);
    }
    rows
}

/// The matrix cell for one consumer and requirement.
fn matrix_cell(manifest: &Manifest, consumer: Consumer, requirement: Requirement) -> String {
    let cases: BTreeSet<&str> = manifest
        .cases
        .iter()
        .filter(|case| {
            case.consumer == consumer
                && case.requirements.contains(&requirement)
                && case.dialect.is_initial_profile()
                && case.relation != crate::model::Relation::ConsumerOwnedSurface
        })
        .map(|case| case.id.as_str())
        .collect();
    if !cases.is_empty() {
        return cases.into_iter().collect::<Vec<_>>().join(", ");
    }
    let has_waiver = manifest
        .waivers
        .iter()
        .any(|waiver| waiver.consumer == consumer && waiver.requirement == requirement);
    if has_waiver {
        "waiver".to_owned()
    } else {
        "none".to_owned()
    }
}

/// Render a fault report: one line per fault, class name first.
pub(crate) fn render_faults(faults: &[Fault]) -> String {
    let mut out = String::new();
    for fault in faults {
        out.push_str(fault.kind());
        out.push_str(": ");
        out.push_str(&fault.to_string());
        out.push('\n');
    }
    out
}

/// A header row from string slices.
fn header(cells: &[&str]) -> Vec<String> { cells.iter().map(|cell| (*cell).to_owned()).collect() }

/// Extract the cells of a Markdown table wrapped by the pair of HTML comment
/// markers `<!-- NAME: start -->` and `<!-- NAME: end -->`. Returns `None`
/// when a marker is missing, a row has a different cell count from the
/// header, or there are no rows. Cells are trimmed and surrounding backticks
/// removed so formatting choices such as alignment survive.
pub(crate) fn parse_marked_table(markdown: &str, name: &str) -> Option<Vec<Vec<String>>> {
    let start = format!("<!-- {name}: start -->");
    let end = format!("<!-- {name}: end -->");
    let body = markdown.split_once(&start)?.1.split_once(&end)?.0;
    let mut rows = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('|') || is_separator_row(trimmed) {
            continue;
        }
        rows.push(split_row(trimmed)?);
    }
    if rows.is_empty() {
        return None;
    }
    let width = rows.first()?.len();
    if rows.iter().any(|row| row.len() != width) {
        return None;
    }
    Some(rows)
}

/// Whether a Markdown table row is the header separator (`| --- |`), with or
/// without alignment colons (`| :--- | :---: | ---: |`).
fn is_separator_row(line: &str) -> bool {
    let inner = line.trim_matches('|');
    !inner.is_empty() && inner.split('|').all(is_separator_cell)
}

/// Whether one separator cell is hyphens with optional alignment colons.
fn is_separator_cell(cell: &str) -> bool {
    let trimmed = cell.trim();
    let without_prefix = trimmed.strip_prefix(':').unwrap_or(trimmed);
    let core = without_prefix.strip_suffix(':').unwrap_or(without_prefix);
    !core.is_empty() && core.chars().all(|c| c == '-')
}

/// Split one table row into trimmed cells, removing one layer of backticks.
fn split_row(line: &str) -> Option<Vec<String>> {
    let inner = line.strip_prefix('|')?.strip_suffix('|')?;
    Some(
        inner
            .split('|')
            .map(|cell| {
                let trimmed = cell.trim();
                trimmed
                    .strip_prefix('`')
                    .and_then(|rest| rest.strip_suffix('`'))
                    .unwrap_or(trimmed)
                    .to_owned()
            })
            .collect(),
    )
}
