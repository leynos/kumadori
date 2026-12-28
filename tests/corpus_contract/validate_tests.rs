//! Fault tables and the ablation table for the validator (`INV-1`–`INV-4`,
//! `INV-9`, and the `L-1` deterministic rows).
//!
//! Each row starts from the admissible manifest built by
//! `support_manifest::admissible`, applies one mutation, and asserts that
//! validation returns exactly the fault set the mutation predicts. The
//! ablation table then disables one check at a time and asserts that exactly
//! that check's fault disappears, so no check is dead.

use rstest::rstest;

use crate::{
    checks::{CheckKind, Checks},
    faults::Fault,
    model::{BaselineKind, Consumer, Requirement},
    records::InputListing,
    support_manifest::{Built, admissible, admissible_with_diapason_r6_waiver},
    support_mutation::{Mutation, apply},
    validate::validate,
};

/// Sort a fault list by its content key, as `validate` does, so a predicted
/// set compares equal regardless of the order the mutation produced it in.
fn sorted(mut faults: Vec<Fault>) -> Vec<Fault> {
    faults.sort_by(Fault::sort_cmp);
    faults
}

/// The exact fault list `validate` returns for `built`.
fn faults_of(built: &Built, checks: &Checks) -> Vec<Fault> {
    match validate(&built.manifest, &built.inputs, checks) {
        Ok(()) => Vec::new(),
        Err(faults) => faults,
    }
}

#[test]
fn the_admissible_manifest_validates() {
    let built = admissible();
    let result = validate(&built.manifest, &built.inputs, &Checks::all());
    assert_eq!(
        result,
        Ok(()),
        "the admissible manifest must validate with every check enabled"
    );
}

#[test]
fn the_waiver_manifest_validates() {
    let built = admissible_with_diapason_r6_waiver();
    let result = validate(&built.manifest, &built.inputs, &Checks::all());
    assert_eq!(
        result,
        Ok(()),
        "a sole waiver for Diapason R6 must satisfy coverage"
    );
}

#[rstest]
#[case(Mutation::DropSoleCover, "uncovered-requirement")]
#[case(Mutation::DropRedundant, "")]
#[case(Mutation::BlankId, "blank-case-field")]
#[case(Mutation::BlankStatement, "blank-case-field")]
#[case(Mutation::BlankCaseOwner, "blank-case-field")]
#[case(Mutation::BlankBehaviourOwner, "blank-case-field")]
#[case(Mutation::MissingBaseline, "unknown-baseline")]
#[case(Mutation::OtherConsumerBaseline, "baseline-consumer-mismatch")]
#[case(Mutation::OtherKindBaseline, "unlisted-citation-pairing")]
#[case(Mutation::FlipState, "state-mismatch")]
#[case(Mutation::DuplicateId, "duplicate-case-id")]
#[case(Mutation::ConflictingWaiver, "case-and-waiver")]
#[case(Mutation::UnpermittedRequirement, "requirement-not-permitted")]
#[case(Mutation::BlankGap, "missing-gap")]
#[case(Mutation::ExtraGap, "unexpected-gap")]
#[case(Mutation::PermuteCases, "")]
#[case(Mutation::MissingContractCitation, "missing-contract-citation")]
#[case(
    Mutation::ContractCitationNotDocument,
    "contract-citation-not-document"
)]
#[case(Mutation::UnlistedPairing, "unlisted-citation-pairing")]
fn each_mutation_returns_exactly_its_predicted_fault(
    #[case] mutation: Mutation,
    #[case] kind: &str,
) {
    let mut built = base_for(mutation);
    let predicted = sorted(apply(&mut built, mutation));
    let actual = faults_of(&built, &Checks::all());
    if kind.is_empty() {
        assert!(
            predicted.is_empty(),
            "mutation {mutation:?} is predicted admissible, so the prediction list must be empty"
        );
    } else {
        assert!(
            predicted.iter().any(|fault| fault.kind() == kind),
            "mutation {mutation:?} should predict a {kind} fault, got {predicted:?}"
        );
    }
    assert_eq!(
        actual, predicted,
        "validation of mutation {mutation:?} must equal the predicted fault set exactly"
    );
}

/// The admissible base a mutation starts from: the waiver base is needed for
/// the duplicate-waiver row, the plain base for the rest.
fn base_for(mutation: Mutation) -> Built {
    match mutation {
        Mutation::DuplicateWaiver => admissible_with_diapason_r6_waiver(),
        _ => admissible(),
    }
}

#[rstest]
#[case(CheckKind::Coverage, Mutation::DropSoleCover)]
#[case(CheckKind::Completeness, Mutation::BlankBehaviourOwner)]
#[case(CheckKind::BaselineResolution, Mutation::MissingBaseline)]
#[case(CheckKind::StateRule, Mutation::FlipState)]
#[case(CheckKind::InputIntegrity, Mutation::InputIntegrityFault)]
#[case(CheckKind::RegisterWellformedness, Mutation::InvalidPin)]
fn disabling_one_check_removes_exactly_its_faults(
    #[case] check: CheckKind,
    #[case] mutation: Mutation,
) {
    let mut built = admissible();
    let predicted = sorted(apply(&mut built, mutation));
    assert!(
        !predicted.is_empty(),
        "the ablation row for {check:?} must start from a manifest with at least one fault"
    );
    let with_check = faults_of(&built, &Checks::all());
    assert_eq!(
        with_check, predicted,
        "with every check enabled, the ablation manifest must return its predicted fault set"
    );
    let without_check = faults_of(&built, &Checks::all().without(check));
    assert!(
        without_check.is_empty(),
        "disabling {check:?} must remove its faults; remaining: {without_check:?}"
    );
    for other in CheckKind::ALL.into_iter().filter(|kind| *kind != check) {
        let still = faults_of(&built, &Checks::all().without(other));
        assert_eq!(
            still, predicted,
            "disabling {other:?} must not remove {check:?}'s faults"
        );
    }
}

#[test]
fn a_missing_input_file_is_an_input_integrity_fault() {
    let mut built = admissible();
    if let Some(case) = built.manifest.cases.first() {
        let file = case.input.file.clone();
        built.inputs.remove(&file);
    }
    let actual = faults_of(&built, &Checks::all());
    assert_eq!(
        actual.len(),
        1,
        "removing one input file must yield exactly one fault: {actual:?}"
    );
    assert!(
        matches!(actual.first(), Some(Fault::MissingInputFile { .. })),
        "the fault must be MissingInputFile, got {actual:?}"
    );
}

#[test]
fn an_orphan_input_file_is_an_input_integrity_fault() {
    let mut built = admissible();
    let mut listing: InputListing = built.inputs.clone();
    listing.insert("cases/orphan.sh".to_owned(), b"orphan\n".to_vec());
    built.inputs = listing;
    let actual = faults_of(&built, &Checks::all());
    assert_eq!(
        actual,
        vec![Fault::OrphanInputFile {
            file: "cases/orphan.sh".to_owned()
        }],
        "an unreferenced input file must produce exactly one orphan fault"
    );
}

#[rstest]
#[case("not-a-baseline-pin")]
#[case("707F8514710884918CBCC45B35799C61EA7DA370")]
#[case("707f8514")]
fn a_malformed_baseline_pin_is_a_register_fault(#[case] pin: &str) {
    let mut built = admissible();
    if let Some(baseline) = built.manifest.baselines.first_mut() {
        baseline.pin = Some(pin.to_owned());
    }
    let actual = faults_of(&built, &Checks::all());
    assert_eq!(
        actual.len(),
        1,
        "a malformed pin must yield exactly one fault: {actual:?}"
    );
    assert!(
        matches!(actual.first(), Some(Fault::InvalidBaselinePin { .. })),
        "the fault must be InvalidBaselinePin, got {actual:?}"
    );
}

#[test]
fn an_uncovered_pair_names_its_consumer_and_requirement() {
    let mut built = admissible();
    built.manifest.cases.retain(|case| {
        !(case.consumer == Consumer::Diapason && case.requirements.contains(&Requirement::R6))
    });
    let file = "cases/diapason-R6.sh";
    built.inputs.remove(file);
    let actual = faults_of(&built, &Checks::all());
    assert_eq!(
        actual,
        vec![Fault::UncoveredRequirement {
            consumer: Consumer::Diapason,
            requirement: Requirement::R6,
        }],
        "removing the only Diapason R6 case must report an uncovered requirement for diapason R6"
    );
}

/// Two faults that share a site and class but differ in payload still sort
/// deterministically under case permutation.
#[test]
fn faults_sharing_a_site_and_class_sort_by_payload() {
    fn built_with(baselines: [&str; 2]) -> Built {
        let mut built = admissible();
        for (case, baseline) in built.manifest.cases.iter_mut().zip(baselines) {
            case.id = "shared".to_owned();
            case.baseline = baseline.to_owned();
        }
        built
    }
    let forward = faults_of(&built_with(["missing-a", "missing-b"]), &Checks::all());
    let reverse = faults_of(&built_with(["missing-b", "missing-a"]), &Checks::all());
    assert_eq!(
        forward, reverse,
        "reordering cases must not change faults that share a site and class"
    );
    let baselines: Vec<&str> = forward
        .iter()
        .filter_map(|fault| match fault {
            Fault::UnknownBaseline { baseline, .. } => Some(baseline.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        baselines,
        vec!["missing-a", "missing-b"],
        "unknown-baseline faults with the same site must sort by their baseline payload"
    );
}

#[rstest]
#[case("2024-02-29", false)]
#[case("2026-12-24", false)]
#[case("2026-02-29", true)]
#[case("2026-02-31", true)]
#[case("2026-04-31", true)]
#[case("2026-13-01", true)]
fn an_inspected_date_must_be_a_calendar_date(#[case] date: &str, #[case] rejected: bool) {
    let mut built = admissible();
    if let Some(baseline) = built.manifest.baselines.first_mut() {
        baseline.inspected = date.to_owned();
    }
    let actual = faults_of(&built, &Checks::all());
    let has_fault = actual
        .iter()
        .any(|fault| matches!(fault, Fault::InvalidInspectedDate { .. }));
    assert_eq!(
        has_fault, rejected,
        concat!("inspected date `{}` calendar rejection: expected {}, got {}; {:?}"),
        date, rejected, has_fault, actual
    );
}

#[rstest]
#[case("2026-12-24T19:25:53Z", false)]
#[case("2026-12-24T19:25:53+02:00", false)]
#[case("2026-12-24T19:25:53", true)]
#[case("2026-12-24T99:99:99Z", true)]
#[case("2026-12-24T19:25:53+24:00", true)]
#[case("2026-12-24T19:25:61Z", true)]
fn a_retrieved_timestamp_must_be_rfc3339(#[case] retrieved: &str, #[case] rejected: bool) {
    let mut built = admissible();
    let tracker = built
        .manifest
        .baselines
        .iter_mut()
        .find(|baseline| baseline.kind == BaselineKind::Tracker)
        .expect("the admissible register must carry a tracker baseline");
    tracker.retrieved = Some(retrieved.to_owned());
    let actual = faults_of(&built, &Checks::all());
    let has_fault = actual
        .iter()
        .any(|fault| matches!(fault, Fault::MissingBaselineRetrieved { .. }));
    assert_eq!(
        has_fault, rejected,
        concat!("retrieved timestamp `{}` RFC 3339 rejection: expected {}, got {}; {:?}"),
        retrieved, rejected, has_fault, actual
    );
}
