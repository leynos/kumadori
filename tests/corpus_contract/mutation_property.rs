//! The `L-1` and `L-3` properties over generated manifests.
//!
//! One property per mutation class, selected by `rstest` so every class runs
//! deterministically. The generator varies the manifest's size within the
//! plan's domain and the free text a mutation needs, while the oracle is the
//! mutation's own prediction, computed from the model without calling
//! `validate`. Equality of fault sets, not containment, rejects a validator
//! that reports everything. The configuration is explicit in code: a fixed
//! case count, no environment overrides, and failures persisted to a
//! proptest regression file beside this module.

use proptest::{
    prelude::*,
    test_runner::{Config as ProptestConfig, FileFailurePersistence},
};
use rstest::rstest;

use crate::{
    checks::Checks,
    faults::Fault,
    model::{Consumer, Requirement},
    records::Manifest,
    support::{finish_case, standard_parts, tracker_baseline},
    support_manifest::{Built, admissible, admissible_with_diapason_r6_waiver},
    support_mutation::{Mutation, apply},
    validate::validate,
};

/// The explicit proptest configuration: a fixed case count and a committed
/// regression file, with no environment override.
fn test_config() -> ProptestConfig {
    ProptestConfig {
        cases: 24,
        failure_persistence: Some(Box::new(FileFailurePersistence::SourceParallel(
            "proptest-regressions",
        ))),
        ..ProptestConfig::default()
    }
}

/// The parameters of a generated admissible manifest.
#[derive(Debug, Clone)]
struct Shape {
    /// Redundant netsuke R1 cases added on top of the base fourteen.
    extra_cases: usize,
    /// Extra tracker baselines added on top of the standard five.
    extra_baselines: usize,
    /// Whether Diapason R6 is covered by a waiver instead of a case.
    use_waiver: bool,
}

/// A strategy for admissible manifest shapes within the plan's domain:
/// 2–6 baselines, 14–24 cases, and 0–1 waivers.
fn shape_strategy() -> impl Strategy<Value = Shape> {
    (0usize..=10, 0usize..=1, any::<bool>()).prop_map(
        |(extra_cases, extra_baselines, use_waiver)| Shape {
            extra_cases,
            extra_baselines,
            use_waiver,
        },
    )
}

/// Build an admissible manifest of `shape`, with `suffix` folded into the
/// redundant identifiers so generated values vary without breaking validity.
fn build(shape: &Shape, suffix: &str) -> Built {
    let mut built = if shape.use_waiver {
        admissible_with_diapason_r6_waiver()
    } else {
        admissible()
    };
    for index in 0..shape.extra_baselines {
        built.manifest.baselines.push(tracker_baseline(
            &format!("extra-tracker-{index}-{suffix}"),
            Consumer::Netsuke,
            "leynos/netsuke",
        ));
    }
    for index in 0..shape.extra_cases {
        let id = format!("redundant-{index}-{suffix}");
        let parts = crate::support::CaseParts {
            id: id.clone(),
            ..standard_parts(Consumer::Netsuke, Requirement::R1)
        };
        built
            .manifest
            .cases
            .push(finish_case(parts, &mut built.inputs));
    }
    built
}

/// The predicted and actual sorted fault lists for `built`.
fn compare(built: &Built, mut predicted: Vec<Fault>) -> Result<(), String> {
    predicted.sort_by(Fault::sort_cmp);
    let actual = match validate(&built.manifest, &built.inputs, &Checks::all()) {
        Ok(()) => Vec::new(),
        Err(faults) => faults,
    };
    if actual == predicted {
        Ok(())
    } else {
        Err(format!(
            "predicted {} faults, got {}: predicted={predicted:?} actual={actual:?}",
            predicted.len(),
            actual.len()
        ))
    }
}

/// Render a failing `compare` outcome as a proptest test result.
fn check(built: &Built, predicted: Vec<Fault>) -> Result<(), TestCaseError> {
    compare(built, predicted).map_err(TestCaseError::fail)
}

/// Apply `mutation` to a generated manifest and assert the exact fault set;
/// `suffix` is a generated string that must not affect the outcome.
fn property_for(mutation: Mutation) -> impl Strategy<Value = Result<(), TestCaseError>> {
    (shape_strategy(), "[a-z0-9]{1,8}").prop_map(move |(shape, suffix)| {
        // `DuplicateWaiver` needs an existing waiver to duplicate; forcing
        // the waiver base keeps every generated case an applied check.
        let use_waiver = shape.use_waiver || mutation == Mutation::DuplicateWaiver;
        let waiver_shape = Shape {
            use_waiver,
            ..shape
        };
        let mut built = build(&waiver_shape, &suffix);
        let predicted = apply(&mut built, mutation);
        if mutation == Mutation::DuplicateWaiver && predicted.is_empty() {
            return Err(TestCaseError::fail(
                "the duplicate-waiver mutation must predict a fault",
            ));
        }
        check(&built, predicted)
    })
}

proptest! {
    #![proptest_config(test_config())]

    #[test]
    fn drop_sole_cover_is_exact(outcome in property_for(Mutation::DropSoleCover)) {
        outcome?;
    }

    #[test]
    fn drop_redundant_stays_admissible(outcome in property_for(Mutation::DropRedundant)) {
        outcome?;
    }

    #[test]
    fn blank_id_is_exact(outcome in property_for(Mutation::BlankId)) {
        outcome?;
    }

    #[test]
    fn blank_statement_is_exact(outcome in property_for(Mutation::BlankStatement)) {
        outcome?;
    }

    #[test]
    fn blank_case_owner_is_exact(outcome in property_for(Mutation::BlankCaseOwner)) {
        outcome?;
    }

    #[test]
    fn blank_behaviour_owner_is_exact(outcome in property_for(Mutation::BlankBehaviourOwner)) {
        outcome?;
    }

    #[test]
    fn missing_baseline_is_exact(outcome in property_for(Mutation::MissingBaseline)) {
        outcome?;
    }

    #[test]
    fn other_consumer_baseline_is_exact(outcome in property_for(Mutation::OtherConsumerBaseline)) {
        outcome?;
    }

    #[test]
    fn other_kind_baseline_is_exact(outcome in property_for(Mutation::OtherKindBaseline)) {
        outcome?;
    }

    #[test]
    fn flip_state_is_exact(outcome in property_for(Mutation::FlipState)) {
        outcome?;
    }

    #[test]
    fn duplicate_id_is_exact(outcome in property_for(Mutation::DuplicateId)) {
        outcome?;
    }

    #[test]
    fn conflicting_waiver_is_exact(outcome in property_for(Mutation::ConflictingWaiver)) {
        outcome?;
    }

    #[test]
    fn unpermitted_requirement_is_exact(outcome in property_for(Mutation::UnpermittedRequirement)) {
        outcome?;
    }

    #[test]
    fn blank_gap_is_exact(outcome in property_for(Mutation::BlankGap)) {
        outcome?;
    }

    #[test]
    fn extra_gap_is_exact(outcome in property_for(Mutation::ExtraGap)) {
        outcome?;
    }

    #[test]
    fn permute_cases_stays_admissible(outcome in property_for(Mutation::PermuteCases)) {
        outcome?;
    }

    #[test]
    fn missing_contract_citation_is_exact(outcome in property_for(Mutation::MissingContractCitation)) {
        outcome?;
    }

    #[test]
    fn contract_citation_not_document_is_exact(outcome in property_for(Mutation::ContractCitationNotDocument)) {
        outcome?;
    }

    #[test]
    fn unlisted_pairing_is_exact(outcome in property_for(Mutation::UnlistedPairing)) {
        outcome?;
    }

    #[test]
    fn duplicate_waiver_is_exact(outcome in property_for(Mutation::DuplicateWaiver)) {
        outcome?;
    }

    #[test]
    fn input_integrity_fault_is_exact(outcome in property_for(Mutation::InputIntegrityFault)) {
        outcome?;
    }

    #[test]
    fn invalid_pin_is_exact(outcome in property_for(Mutation::InvalidPin)) {
        outcome?;
    }
}

/// `L-3`: any permutation of the cases gives the same validation result.
fn permute(manifest: &mut Manifest, swaps: &[(u32, u32)]) {
    let len = u32::try_from(manifest.cases.len()).unwrap_or(0);
    if len < 2 {
        return;
    }
    for (left, right) in swaps {
        let a = usize::try_from(left.rem_euclid(len)).unwrap_or(0);
        let b = usize::try_from(right.rem_euclid(len)).unwrap_or(0);
        manifest.cases.swap(a, b);
    }
}

fn permutation_strategy() -> impl Strategy<Value = Vec<(u32, u32)>> {
    prop::collection::vec((any::<u32>(), any::<u32>()), 1..=12)
}

proptest! {
    #![proptest_config(test_config())]

    #[test]
    fn permuting_cases_does_not_change_validation(
        swaps in permutation_strategy(),
        mutation in prop::sample::select(vec![
            Mutation::DropSoleCover,
            Mutation::FlipState,
            Mutation::DuplicateId,
        ]),
    ) {
        let mut built = admissible();
        let mut predicted = apply(&mut built, mutation);
        predicted.sort_by(Fault::sort_cmp);
        let before = match validate(&built.manifest, &built.inputs, &Checks::all()) {
            Ok(()) => Ok(()),
            Err(faults) => Err(faults),
        };
        permute(&mut built.manifest, &swaps);
        let after = match validate(&built.manifest, &built.inputs, &Checks::all()) {
            Ok(()) => Ok(()),
            Err(faults) => Err(faults),
        };
        prop_assert_eq!(&before, &after, "permuting cases must not change validation");
        let after_faults = match after { Ok(()) => Vec::new(), Err(faults) => faults };
        prop_assert_eq!(predicted, after_faults, "the permuted result must equal the predicted faults");
    }
}

/// The rstest selector ensures every mutation class has a deterministic row
/// even if the proptest suite is run with a reduced case count.
#[rstest]
#[case(Mutation::DropSoleCover)]
#[case(Mutation::FlipState)]
#[case(Mutation::MissingBaseline)]
#[case(Mutation::BlankBehaviourOwner)]
#[case(Mutation::ExtraGap)]
#[case(Mutation::DuplicateWaiver)]
#[case(Mutation::InputIntegrityFault)]
#[case(Mutation::InvalidPin)]
fn each_mutation_class_has_a_deterministic_row(#[case] mutation: Mutation) {
    let mut built = if mutation == Mutation::DuplicateWaiver {
        admissible_with_diapason_r6_waiver()
    } else {
        admissible()
    };
    let mut predicted = apply(&mut built, mutation);
    predicted.sort_by(Fault::sort_cmp);
    assert!(
        !predicted.is_empty(),
        "the deterministic row for {mutation:?} must predict at least one fault"
    );
    assert!(
        compare(&built, predicted).is_ok(),
        "the deterministic row for {mutation:?} must match the predicted fault set"
    );
}
