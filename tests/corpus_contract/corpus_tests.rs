//! Checks over the committed corpus in `tests/corpus/`.
//!
//! The committed corpus is loaded through `cap_std`, validated with every
//! check enabled, compared cell by cell with the marked tables in
//! `docs/consumer-baselines.md` (`L-2`), and inspected for the witnesses
//! `INV-8` requires. Witness presence is computed from the committed bytes,
//! not from a label, so replacing a witness input with ASCII fails the gate.

use cap_std::{ambient_authority, fs_utf8::Dir};
use pretty_assertions::assert_eq as pretty_assert_eq;

use crate::{
    checks::Checks,
    load::{load_corpus, open_corpus},
    model::{CitationClass, Consumer, Dialect, EvidenceState, InputKind, Relation, Requirement},
    records::{CaseRecord, InputListing, Manifest},
    render::{parse_marked_table, render_matrix, render_register},
    test_paths::repository_root,
    validate::validate,
    validate_coverage::is_counting_case,
    validate_inputs::parse_invocation,
};

/// The marker token Netsuke uses for its placeholder occurrences.
const PLACEHOLDER: &str = "__NETSUKE_INS_PLACEHOLDER__";

/// The benign canary the corpus carries as a withheld-content witness.
const CANARY: &str = "SYNTHETIC-CANARY";

/// The merged Netsuke fixes that each need an `implemented` case (`D17`), with
/// the case that supplies it.
const MERGED_FIX_CASES: &[(&str, &str)] = &[
    ("#967", "netsuke-r1-transport-bytes"),
    ("#971", "netsuke-r2-comment-boundary"),
    ("#980", "netsuke-r3-windows-interpreter"),
    ("#984", "netsuke-r1-active-backslash-marker"),
    ("#988", "netsuke-r6-heredoc-active-backslash"),
    ("#990", "netsuke-r1-glob-backslash"),
    ("#991", "netsuke-r2-pending-heredoc"),
    ("#992", "netsuke-r2-ansi-c-string"),
    ("#993", "netsuke-r3-powershell-list"),
    ("#998", "netsuke-r2-heredoc-delimiter"),
    ("#999", "netsuke-r2-case-pattern"),
    ("#1000", "netsuke-r2-backtick-quote"),
    ("#1017", "netsuke-r5-glob-comma"),
];

/// Load the committed corpus from the repository root.
fn committed_corpus() -> Result<(Manifest, InputListing), String> {
    let root = repository_root().join("tests/corpus");
    let dir = open_corpus(&root).map_err(|err| format!("open corpus: {err}"))?;
    load_corpus(&dir).map_err(|err| format!("load corpus: {err}"))
}

/// Read `docs/consumer-baselines.md` through the repository capability.
fn baselines_document() -> Result<String, String> {
    let dir = Dir::open_ambient_dir(repository_root(), ambient_authority())
        .map_err(|err| format!("open repository root: {err}"))?;
    dir.read_to_string("docs/consumer-baselines.md")
        .map_err(|err| format!("read consumer-baselines.md: {err}"))
}

/// The case a `D17` merged fix names, if the corpus carries it.
fn find_case<'a>(manifest: &'a Manifest, id: &str) -> Option<&'a CaseRecord> {
    manifest.cases.iter().find(|case| case.id == id)
}

/// Whether any input file holds at least `count` occurrences of `needle`.
fn inputs_with_occurrences<'a>(
    inputs: &'a InputListing,
    needle: &str,
    count: usize,
) -> Vec<&'a str> {
    inputs
        .iter()
        .filter(|(_, bytes)| {
            std::str::from_utf8(bytes).is_ok_and(|text| text.matches(needle).count() >= count)
        })
        .map(|(path, _)| path.as_str())
        .collect()
}

/// Whether any input has a non-ASCII UTF-8 character.
fn has_multibyte_utf8(inputs: &InputListing) -> Option<&str> {
    inputs
        .iter()
        .find(|(_, bytes)| std::str::from_utf8(bytes).is_ok_and(|text| !text.is_ascii()))
        .map(|(path, _)| path.as_str())
}

/// One decoded structured invocation: its file and its argument vectors.
type DecodedInvocation = (String, Vec<Vec<u8>>);

/// Decoded argument vectors of every structured-invocation input.
fn invocation_arguments(
    manifest: &Manifest,
    inputs: &InputListing,
) -> Result<Vec<DecodedInvocation>, String> {
    let mut decoded = Vec::new();
    for case in &manifest.cases {
        if case.input.kind != InputKind::StructuredInvocation {
            continue;
        }
        let Some(bytes) = inputs.get(&case.input.file) else {
            continue;
        };
        let text = std::str::from_utf8(bytes)
            .map_err(|err| format!("{} is not UTF-8: {err}", case.input.file))?;
        let arguments = parse_invocation(text)
            .map_err(|fault| format!("{} does not decode: {fault:?}", case.input.file))?;
        decoded.push((case.input.file.clone(), arguments));
    }
    Ok(decoded)
}

/// Compare the marked tables in `document` with the cells rendered from
/// `manifest`; the error names the first differing cell.
fn document_agreement(document: &str, manifest: &Manifest) -> Result<(), String> {
    let tables = [
        ("corpus-rendered-register", render_register(manifest)),
        ("corpus-traceability-matrix", render_matrix(manifest)),
    ];
    for (name, rendered) in tables {
        let Some(parsed) = parse_marked_table(document, name) else {
            return Err(format!("the document has no usable `{name}` table"));
        };
        if let Some((row, column)) = first_cell_difference(&parsed, &rendered) {
            let document_cell = parsed
                .get(row)
                .and_then(|r| r.get(column))
                .map_or("", String::as_str);
            let rendered_cell = rendered
                .get(row)
                .and_then(|r| r.get(column))
                .map_or("", String::as_str);
            return Err(format!(
                concat!("`{}` differs at row {} column {}: document has `{}`, rendered has `{}`"),
                name, row, column, document_cell, rendered_cell,
            ));
        }
    }
    Ok(())
}

/// The first cell position at which two cell grids differ, if any.
fn first_cell_difference(left: &[Vec<String>], right: &[Vec<String>]) -> Option<(usize, usize)> {
    if left.len() != right.len() {
        return Some((left.len().min(right.len()), 0));
    }
    left.iter()
        .zip(right)
        .enumerate()
        .find_map(|(row, (lrow, rrow))| first_row_difference(row, lrow, rrow))
}

/// The first differing column of two rows, or the shorter row index when
/// their widths differ.
fn first_row_difference(row: usize, left: &[String], right: &[String]) -> Option<(usize, usize)> {
    if left.len() != right.len() {
        return Some((row, left.len().min(right.len())));
    }
    left.iter()
        .zip(right)
        .position(|(lcell, rcell)| lcell != rcell)
        .map(|column| (row, column))
}

#[test]
fn the_committed_corpus_validates() {
    let (manifest, inputs) = committed_corpus().expect("the committed corpus must load");
    let result = validate(&manifest, &inputs, &Checks::all());
    assert!(
        result.is_ok(),
        "the committed corpus must validate with every check enabled, got:\n{}",
        result
            .err()
            .map_or_else(String::new, |faults| crate::render::render_faults(&faults))
    );
}

/// The first consumer and requirement that has neither a counting case nor a
/// waiver, or `None` when every pair is covered.
pub(crate) fn missing_coverage(manifest: &Manifest) -> Option<(Consumer, Requirement)> {
    Consumer::ALL.into_iter().find_map(|consumer| {
        Requirement::ALL
            .into_iter()
            .find_map(|requirement| missing_pair(manifest, consumer, requirement))
    })
}

/// The pair itself when it has neither a counting case nor a waiver.
fn missing_pair(
    manifest: &Manifest,
    consumer: Consumer,
    requirement: Requirement,
) -> Option<(Consumer, Requirement)> {
    let uncovered = !has_counting_case(manifest, consumer, requirement)
        && !has_waiver(manifest, consumer, requirement);
    uncovered.then_some((consumer, requirement))
}

/// Whether a counting case covers the pair.
fn has_counting_case(manifest: &Manifest, consumer: Consumer, requirement: Requirement) -> bool {
    manifest.cases.iter().any(|case| {
        is_counting_case(case)
            && case.consumer == consumer
            && case.requirements.contains(&requirement)
    })
}

/// Whether a waiver covers the pair.
fn has_waiver(manifest: &Manifest, consumer: Consumer, requirement: Requirement) -> bool {
    manifest
        .waivers
        .iter()
        .any(|waiver| waiver.consumer == consumer && waiver.requirement == requirement)
}

#[test]
fn every_consumer_and_requirement_has_a_case_or_waiver() {
    let (manifest, _) = committed_corpus().expect("the committed corpus must load");
    let missing = missing_coverage(&manifest);
    assert!(
        missing.is_none(),
        "every consumer and requirement needs an initial-profile case or a waiver, missing          {missing:?}"
    );
}

#[test]
fn the_document_tables_agree_with_the_validated_manifest() {
    let (manifest, inputs) = committed_corpus().expect("the committed corpus must load");
    assert!(
        validate(&manifest, &inputs, &Checks::all()).is_ok(),
        "the manifest must validate before its rendered tables are compared"
    );
    let document = baselines_document().expect("consumer-baselines.md must be readable");
    let agreement = document_agreement(&document, &manifest);
    assert!(
        agreement.is_ok(),
        "the document tables must equal the rendered cells: {}",
        agreement.err().unwrap_or_default()
    );
}

#[test]
fn changing_one_document_cell_is_reported_by_name() {
    let (manifest, _) = committed_corpus().expect("the committed corpus must load");
    let document = baselines_document().expect("consumer-baselines.md must be readable");
    let before = document.len();
    let mutated = document
        .split_once("netsuke-r1-active-backslash-marker")
        .map_or_else(String::new, |(head, tail)| {
            format!("{head}netsuke-r9-active-backslash-marker{tail}")
        });
    assert!(
        mutated.len() == before && mutated != document,
        "the negative control must change exactly one matrix cell"
    );
    let error = document_agreement(&mutated, &manifest)
        .expect_err("a changed cell must fail the document-agreement check");
    assert!(
        error.contains("corpus-traceability-matrix") && error.contains("netsuke-r9-"),
        "the failure must name the table and both cell values, got: {error}"
    );
}

#[test]
fn every_merged_netsuke_fix_supplies_an_implemented_code_case() {
    let (manifest, _) = committed_corpus().expect("the committed corpus must load");
    for (fix, case_id) in MERGED_FIX_CASES {
        let case = find_case(&manifest, case_id)
            .unwrap_or_else(|| panic!("the corpus must carry a case for {fix}: {case_id}"));
        pretty_assert_eq!(
            case.evidence_state,
            EvidenceState::Implemented,
            "the case for {fix} must be implemented evidence"
        );
        pretty_assert_eq!(
            case.citation.class,
            CitationClass::Code,
            "the case for {fix} must cite the fixed code"
        );
    }
}

#[test]
fn the_committed_corpus_contains_the_inv8_witnesses() {
    let (manifest, inputs) = committed_corpus().expect("the committed corpus must load");
    assert!(
        has_multibyte_utf8(&inputs).is_some(),
        "the corpus must hold an input with a multibyte UTF-8 sequence"
    );
    let invocations =
        invocation_arguments(&manifest, &inputs).expect("structured invocations must decode");
    assert!(
        invocations
            .iter()
            .any(|(_, args)| args.iter().any(Vec::is_empty)),
        "the corpus must hold an invocation with an empty argument"
    );
    assert!(
        invocations
            .iter()
            .any(|(_, args)| args.iter().any(|arg| std::str::from_utf8(arg).is_err())),
        "the corpus must hold an invocation with a non-UTF-8 argument"
    );
    let composed_case = find_case(&manifest, "netsuke-r1-composed-fragments")
        .expect("the corpus must declare the composed-fragments witness");
    let composed_bytes = inputs
        .get(&composed_case.input.file)
        .expect("the composed-fragments input must be listed");
    let composed_text =
        std::str::from_utf8(composed_bytes).expect("the composed-fragments input is UTF-8");
    let fragments: Vec<&str> = composed_text.split("# fragment ").skip(1).collect();
    assert_eq!(
        fragments.len(),
        2,
        "the composed-fragments witness must declare two fragments, got {fragments:?}"
    );
    assert!(
        fragments
            .iter()
            .all(|fragment| fragment.matches(PLACEHOLDER).count() == 1),
        concat!(
            "each composed fragment must hold one placeholder occurrence of identical ",
            "spelling, got {:?}"
        ),
        fragments
    );
    let heredoc_case = find_case(&manifest, "netsuke-r6-heredoc-marker")
        .expect("the corpus must declare the heredoc-marker delimiter witness");
    let heredoc_bytes = inputs
        .get(&heredoc_case.input.file)
        .expect("the heredoc-marker input must be listed");
    assert!(
        std::str::from_utf8(heredoc_bytes).is_ok_and(|text| text.matches(PLACEHOLDER).count() >= 2),
        "the heredoc-marker witness must keep the placeholder as delimiter and body text"
    );
    assert!(
        inputs.values().any(|bytes| std::str::from_utf8(bytes)
            .is_ok_and(|text| text.contains("&&") && text.contains("||"))),
        "the corpus must hold an and-list and or-list after a command of unknown status"
    );
    assert!(
        !inputs_with_occurrences(&inputs, CANARY, 1).is_empty(),
        "the corpus must hold a benign canary value"
    );
}

#[test]
fn the_corpus_records_a_gap_a_divergence_and_a_waiver() {
    let (manifest, _) = committed_corpus().expect("the committed corpus must load");
    let gap = manifest
        .cases
        .iter()
        .find(|case| case.relation == Relation::GapAddressedByKumadori)
        .expect("the corpus must record the Netsuke POSIX R3 gap");
    pretty_assert_eq!(
        gap.consumer,
        Consumer::Netsuke,
        "the recorded gap case must belong to Netsuke"
    );
    assert!(
        gap.requirements.contains(&Requirement::R3),
        "the gap case must witness R3, got {:?}",
        gap.requirements
    );
    pretty_assert_eq!(
        gap.dialect,
        Dialect::Posix,
        "the recorded gap case must use the POSIX dialect"
    );
    let divergence = manifest
        .cases
        .iter()
        .find(|case| case.relation == Relation::DivergesFromCitedContract)
        .expect("the corpus must record a Diapason divergence");
    pretty_assert_eq!(
        divergence.consumer,
        Consumer::Diapason,
        "the recorded divergence case must belong to Diapason"
    );
    assert!(
        divergence.contract_citation.is_some(),
        "a divergence must carry the consumer's own document as its second citation"
    );
    let waiver = manifest
        .waivers
        .iter()
        .find(|waiver| {
            waiver.consumer == Consumer::Diapason && waiver.requirement == Requirement::R6
        })
        .expect("Diapason R6 must carry a waiver");
    assert!(
        waiver.reason.contains("non-goal")
            || waiver.reason.contains("does not automatically rewrite"),
        "the waiver must state why Diapason has no R6 witness, got: {}",
        waiver.reason
    );
}
