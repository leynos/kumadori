//! Rendering tests, report snapshots, and the canary redaction control.
//!
//! The register and traceability matrix are rendered from the admissible
//! manifest; the fault report is snapshotted per fault class with `insta` and
//! paired with assertions on the typed faults. A fault carries no input
//! bytes by construction, so the real leak path is a TOML parse error that
//! quotes its source line; `load_tests` covers that path with a canary. This
//! module also checks that a canary placed in a case's text never reaches a
//! rendered fault report.

use pretty_assertions::assert_eq as pretty_assert_eq;
use rstest::rstest;

use crate::{
    checks::Checks,
    faults::Fault,
    render::{parse_marked_table, render_faults, render_matrix, render_register},
    support_manifest::admissible,
    support_mutation::{Mutation, apply},
    validate::validate,
};

/// Render the register for the admissible manifest: a header plus one row per
/// baseline.
#[test]
fn the_register_renders_a_header_and_one_row_per_baseline() {
    let built = admissible();
    let rows = render_register(&built.manifest);
    pretty_assert_eq!(
        rows.first().cloned().unwrap_or_default(),
        vec![
            "ID".to_owned(),
            "Consumer".to_owned(),
            "Repository".to_owned(),
            "Kind".to_owned(),
            "Pin".to_owned(),
            "Inspected".to_owned(),
        ],
        "the register header must name the six columns"
    );
    pretty_assert_eq!(
        rows.len(),
        built.manifest.baselines.len() + 1,
        "the register must have one row per baseline plus the header"
    );
}

/// A tracker baseline's pin cell names its issue and retrieval time, not a
/// commit.
#[test]
fn a_tracker_baseline_renders_its_issue_and_retrieval() {
    let built = admissible();
    let rows = render_register(&built.manifest);
    let tracker = rows
        .iter()
        .find(|row| row.first().is_some_and(|id| id == "netsuke-tracker-1104"))
        .cloned()
        .unwrap_or_default();
    let pin_cell = tracker.get(4).cloned().unwrap_or_default();
    assert!(
        pin_cell.contains("issue #1104") && pin_cell.contains("retrieved 2026-12-24T19:25:53Z"),
        "a tracker baseline's pin cell must name its issue and retrieval time, got `{pin_cell}`"
    );
}

/// The matrix has one row per consumer and one column per requirement.
#[test]
fn the_matrix_renders_one_row_per_consumer_and_one_column_per_requirement() {
    let built = admissible();
    let rows = render_matrix(&built.manifest);
    assert_eq!(
        rows.len(),
        3,
        "the matrix needs a header and one row for each of the two consumers"
    );
    let header = rows.first().cloned().unwrap_or_default();
    assert_eq!(
        header.len(),
        8,
        "the header must have a consumer column and seven requirement columns"
    );
    for row in rows.iter().skip(1) {
        assert!(
            row.iter().skip(1).all(|cell| !cell.is_empty()),
            "every consumer cell must name its covering cases, got {row:?}"
        );
    }
}

/// A fault report uses class names and never the case's free text.
#[test]
fn a_fault_report_uses_class_names_and_never_case_text() {
    let mut built = admissible();
    let canary = "SYNTHETIC-CANARY-report-4b2c";
    if let Some(case) = built.manifest.cases.first_mut() {
        case.observation.statement = canary.to_owned();
        case.behaviour_owner.clear();
    }
    let faults = validate(&built.manifest, &built.inputs, &Checks::all())
        .err()
        .unwrap_or_default();
    let rendered = render_faults(&faults);
    assert!(
        rendered.contains("blank-case-field"),
        "the report must name the fault class, got: {rendered}"
    );
    assert!(
        !rendered.contains(canary),
        "a fault reports a blank field by name, never its content: {rendered}"
    );
}

/// Snapshots of the rendered report for each fault class, paired with the
/// typed fault so the snapshot cannot drift from the structure it renders.
#[rstest]
#[case(Mutation::BlankBehaviourOwner, "blank-behaviour-owner")]
#[case(Mutation::FlipState, "state-mismatch")]
#[case(Mutation::MissingBaseline, "unknown-baseline")]
#[case(Mutation::ConflictingWaiver, "case-and-waiver")]
#[case(Mutation::UnpermittedRequirement, "requirement-not-permitted")]
#[case(Mutation::BlankGap, "missing-gap")]
#[case(Mutation::ExtraGap, "unexpected-gap")]
#[case(Mutation::MissingContractCitation, "missing-contract-citation")]
#[case(Mutation::UnlistedPairing, "unlisted-citation-pairing")]
fn a_fault_report_snapshot_matches_the_typed_fault(
    #[case] mutation: Mutation,
    #[case] snapshot: &str,
) {
    let mut built = admissible();
    let _ = apply(&mut built, mutation);
    let faults = validate(&built.manifest, &built.inputs, &Checks::all())
        .err()
        .unwrap_or_default();
    let typed_class = faults.first().map_or("none", Fault::kind);
    let rendered = render_faults(&faults);
    assert!(
        rendered.starts_with(typed_class),
        concat!("the rendered report must start with the typed fault's class `{}`, got: {}"),
        typed_class,
        rendered
    );
    insta::assert_snapshot!(snapshot, rendered);
}

/// The marked-table parser returns `None` for a missing marker.
#[test]
fn the_marked_table_parser_rejects_a_missing_marker() {
    let parsed = parse_marked_table("no table here", "corpus-rendered-register");
    assert!(parsed.is_none(), "a missing marker must return None");
}

/// A ragged row is rejected rather than silently truncated.
#[test]
fn the_marked_table_parser_rejects_a_ragged_row() {
    let wrapped = concat!(
        "<!-- corpus-rendered-register: start -->\n| a | b |\n| --- | --- |\n| 1 ",
        "|\n<!-- corpus-rendered-register: end -->\n"
    );
    let parsed = parse_marked_table(wrapped, "corpus-rendered-register");
    assert!(
        parsed.is_none(),
        "a ragged row must be rejected, got {parsed:?}"
    );
}

/// A Markdown table with aligned cells parses to trimmed, backtick-free
/// cells.
#[test]
fn the_marked_table_parser_trims_cells_and_removes_one_backtick_layer() {
    let wrapped =
        "<!-- t: start -->\n| `a` | b |\n| --- | --- |\n| `x`  | `y` |\n<!-- t: end -->\n";
    let parsed = parse_marked_table(wrapped, "t").unwrap_or_default();
    pretty_assert_eq!(
        parsed,
        vec![
            vec!["a".to_owned(), "b".to_owned()],
            vec!["x".to_owned(), "y".to_owned()],
        ],
        "the parser must trim cells and strip one layer of backticks"
    );
}

/// A separator row with alignment colons is not treated as a data row.
#[test]
fn the_marked_table_parser_skips_separators_with_alignment_colons() {
    let wrapped = concat!(
        "<!-- t: start -->\n| a | b | c |\n| :--- | :---: | ---: |\n| x | y | z |\n",
        "<!-- t: end -->\n"
    );
    let parsed = parse_marked_table(wrapped, "t").unwrap_or_default();
    pretty_assert_eq!(
        parsed,
        vec![
            vec!["a".to_owned(), "b".to_owned(), "c".to_owned()],
            vec!["x".to_owned(), "y".to_owned(), "z".to_owned()],
        ],
        "an aligned separator row must be skipped, not parsed as data"
    );
}
