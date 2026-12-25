//! The `L-1` and `L-3` properties over generated manifests.
//!
//! One property per mutation class, selected by `rstest` cases so every class
//! runs deterministically. The generator varies the manifest's size within the
//! plan's domain (2–6 baselines, 14–24 cases, 0–7 waivers) and the free text a
//! mutation needs, while the oracle is the mutation's own prediction, computed
//! from the model without calling `validate`. Equality of fault sets, not
//! containment, rejects a validator that reports everything.
//!
//! The runner is built from a literal `Config` and driven through
//! `TestRunner` instead of the `proptest!` macro: the macro reapplies
//! `PROPTEST_*` environment overrides, and the `fork` and `timeout` features
//! are disabled in `Cargo.toml`, so no environment variable can change the
//! case count or start a subprocess. Failures persist to a proptest
//! regression file beside the crate root.

use proptest::{
    prelude::*,
    test_runner::{
        Config as ProptestConfig,
        FileFailurePersistence,
        RngAlgorithm,
        RngSeed,
        TestCaseError,
        TestError,
        TestRunner,
        noop_result_cache,
    },
};
use rstest::rstest;

use crate::{
    checks::Checks,
    faults::Fault,
    model::{BaselineKind, Consumer, Requirement},
    records::{InputListing, Manifest},
    support::{PIN_NETSUKE, commit_baseline, finish_case, standard_parts, waiver},
    support_manifest::{Built, admissible},
    support_mutation::{Mutation, apply},
    validate::validate,
};

/// The explicit runner configuration: a fixed case count, a committed
/// regression file, and every field written out so `Config::default()` (which
/// reads `PROPTEST_*` variables) is never called.
fn test_runner() -> TestRunner {
    TestRunner::new(ProptestConfig {
        cases: 24,
        max_local_rejects: 65_536,
        max_global_rejects: 1024,
        max_flat_map_regens: 1_000_000,
        failure_persistence: Some(Box::new(FileFailurePersistence::SourceParallel(
            "proptest-regressions",
        ))),
        source_file: Some(file!()),
        test_name: None,
        max_shrink_time: 0,
        max_shrink_iters: u32::MAX,
        max_default_size_range: 100,
        result_cache: noop_result_cache,
        verbose: 0,
        rng_algorithm: RngAlgorithm::ChaCha,
        rng_seed: RngSeed::Random,
        _non_exhaustive: (),
    })
}

/// Diapason pairs beyond R1 that a shape may waive instead of covering.
const WAIVABLE_DIAPASON: [Requirement; 6] = [
    Requirement::R6,
    Requirement::R5,
    Requirement::R4,
    Requirement::R3,
    Requirement::R2,
    Requirement::R7,
];

/// The parameters of a generated admissible manifest.
#[derive(Debug, Clone, Copy)]
struct Shape {
    /// Redundant netsuke R1 cases added on top of those needed for coverage.
    extra_cases: usize,
    /// Extra netsuke default-branch baselines beyond the referenced ones.
    extra_baselines: usize,
    /// Waive netsuke R6 and R7, dropping their cases and baseline pins.
    drop_netsuke_r6_r7: bool,
    /// Diapason non-R1 pairs waived instead of covered by a case (0–6).
    extra_waivers: usize,
}

/// A strategy for admissible manifest shapes within the plan's domain: 2–6
/// baselines, 14–24 cases, and 0–7 waivers.
fn shape_strategy() -> impl Strategy<Value = Shape> {
    (0usize..=10, 0usize..=4, any::<bool>(), 0usize..=6).prop_map(
        |(extra_cases, extra_baselines, drop_netsuke_r6_r7, raw_waivers)| {
            let limit = if drop_netsuke_r6_r7 { 5 } else { 6 };
            Shape {
                extra_cases,
                extra_baselines,
                drop_netsuke_r6_r7,
                extra_waivers: raw_waivers.min(limit),
            }
        },
    )
}

/// The consumer-requirement pairs `shape` waives instead of covering.
fn waived_pairs(shape: &Shape) -> Vec<(Consumer, Requirement)> {
    let mut pairs = Vec::new();
    if shape.drop_netsuke_r6_r7 {
        pairs.push((Consumer::Netsuke, Requirement::R6));
        pairs.push((Consumer::Netsuke, Requirement::R7));
    }
    let extra = shape.extra_waivers.min(WAIVABLE_DIAPASON.len());
    pairs.extend(
        WAIVABLE_DIAPASON
            .iter()
            .take(extra)
            .map(|requirement| (Consumer::Diapason, *requirement)),
    );
    pairs
}

/// Remove the cases (and their inputs) for `waived` pairs, then add one waiver
/// for each pair.
fn replace_with_waivers(built: &mut Built, waived: &[(Consumer, Requirement)]) {
    for &(consumer, requirement) in waived {
        built.manifest.waivers.push(waiver(consumer, requirement));
    }
    let mut removed_files = Vec::new();
    built.manifest.cases.retain(|case| {
        let is_waived = waived.iter().any(|&(consumer, requirement)| {
            case.consumer == consumer && case.requirements.contains(&requirement)
        });
        if is_waived {
            removed_files.push(case.input.file.clone());
        }
        !is_waived
    });
    remove_inputs(&mut built.inputs, &removed_files);
}

/// Drop the inputs of removed cases so no orphan input remains.
fn remove_inputs(inputs: &mut InputListing, files: &[String]) {
    for file in files {
        inputs.remove(file);
    }
}

/// The baselines a remaining case references, plus the tracker baseline
/// `OtherKindBaseline` retargets the Netsuke R6 document case to.
fn retained_baselines(manifest: &Manifest) -> std::collections::BTreeSet<String> {
    let mut retained: std::collections::BTreeSet<String> = manifest
        .cases
        .iter()
        .map(|case| case.baseline.clone())
        .collect();
    let has_r6_document = manifest.cases.iter().any(|case| {
        case.consumer == Consumer::Netsuke
            && case.requirements.contains(&Requirement::R6)
            && case.citation.class == crate::model::CitationClass::Document
    });
    if has_r6_document {
        retained.insert("netsuke-tracker-1104".to_owned());
    }
    retained
}

/// Keep only the retained baselines, then add `extras` netsuke default-branch
/// baselines, bounded by the domain's six-baseline top.
fn set_baselines(manifest: &mut Manifest, extras: usize, suffix: &str) {
    let referenced = retained_baselines(manifest);
    manifest
        .baselines
        .retain(|baseline| referenced.contains(&baseline.id));
    let slots = 6usize.saturating_sub(manifest.baselines.len());
    for index in 0..extras.min(slots) {
        manifest.baselines.push(commit_baseline(
            &format!("extra-baseline-{index}-{suffix}"),
            Consumer::Netsuke,
            BaselineKind::DefaultBranch,
            PIN_NETSUKE,
        ));
    }
}

/// Add redundant netsuke R1 cases so the manifest holds at least the domain's
/// fourteen cases and at most its twenty-four.
fn add_redundant_cases(built: &mut Built, extra: usize, suffix: &str) {
    let shortfall = 14usize.saturating_sub(built.manifest.cases.len());
    for index in 0..extra.max(shortfall) {
        let parts = crate::support::CaseParts {
            id: format!("redundant-{index}-{suffix}"),
            ..standard_parts(Consumer::Netsuke, Requirement::R1)
        };
        built
            .manifest
            .cases
            .push(finish_case(parts, &mut built.inputs));
    }
}

/// Build an admissible manifest of `shape`, with `suffix` folded into the
/// generated identifiers so values vary without breaking validity.
fn build(shape: &Shape, suffix: &str) -> Built {
    let mut built = admissible();
    let waived = waived_pairs(shape);
    replace_with_waivers(&mut built, &waived);
    set_baselines(&mut built.manifest, shape.extra_baselines, suffix);
    add_redundant_cases(&mut built, shape.extra_cases, suffix);
    let baselines = built.manifest.baselines.len();
    let cases = built.manifest.cases.len();
    let waivers = built.manifest.waivers.len();
    assert!(
        (2..=6).contains(&baselines),
        "a generated manifest must have 2–6 baselines, got {baselines}"
    );
    assert!(
        (14..=24).contains(&cases),
        "a generated manifest must have 14–24 cases, got {cases}"
    );
    assert!(
        waivers <= 7,
        "a generated manifest must have 0–7 waivers, got {waivers}"
    );
    built
}

/// The actual fault list for `built`.
fn faults(built: &Built) -> Vec<Fault> {
    match validate(&built.manifest, &built.inputs, &Checks::all()) {
        Ok(()) => Vec::new(),
        Err(faults) => faults,
    }
}

/// The predicted and actual sorted fault lists for `built`.
fn compare(built: &Built, mut predicted: Vec<Fault>) -> Result<(), String> {
    predicted.sort_by(Fault::sort_cmp);
    let actual = faults(built);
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

/// Adjust `shape` so `mutation` finds its target in every generated manifest.
fn adjusted(mutation: Mutation, mut shape: Shape) -> Shape {
    // The tracker target and the netsuke R6 document target are absent when
    // netsuke R6 and R7 are waived, so those mutations keep both cases.
    if matches!(
        mutation,
        Mutation::OtherKindBaseline | Mutation::UnlistedPairing
    ) {
        shape.drop_netsuke_r6_r7 = false;
    }
    // `DuplicateWaiver` needs an existing waiver to duplicate.
    if mutation == Mutation::DuplicateWaiver && waived_pairs(&shape).is_empty() {
        shape.extra_waivers = 1;
    }
    shape
}

/// Generate a manifest, apply `mutation`, and compare its faults exactly.
fn evaluate(mutation: Mutation, (shape, suffix): (Shape, String)) -> Result<(), TestCaseError> {
    let mut built = build(&adjusted(mutation, shape), &suffix);
    let predicted = apply(&mut built, mutation);
    check(&built, predicted)
}

/// The property for one mutation class: its shape and free suffix vary, and
/// the predicted fault set must equal the actual one for every generated case.
fn property_for(mutation: Mutation) -> impl Strategy<Value = Result<(), TestCaseError>> {
    (shape_strategy(), "[a-z0-9]{1,8}")
        .prop_map(move |(shape, suffix)| evaluate(mutation, (shape, suffix)))
}

/// Run `mutation`'s property through the explicit runner.
fn run_property(mutation: Mutation) -> Result<(), TestError<Result<(), TestCaseError>>> {
    let mut runner = test_runner();
    let strategy = property_for(mutation);
    runner.run(&strategy, |outcome| outcome)
}

/// One `rstest` row per mutation class, so every class runs deterministically.
#[rstest]
#[case(Mutation::DropSoleCover)]
#[case(Mutation::DropRedundant)]
#[case(Mutation::BlankId)]
#[case(Mutation::BlankStatement)]
#[case(Mutation::BlankCaseOwner)]
#[case(Mutation::BlankBehaviourOwner)]
#[case(Mutation::MissingBaseline)]
#[case(Mutation::OtherConsumerBaseline)]
#[case(Mutation::OtherKindBaseline)]
#[case(Mutation::FlipState)]
#[case(Mutation::DuplicateId)]
#[case(Mutation::ConflictingWaiver)]
#[case(Mutation::UnpermittedRequirement)]
#[case(Mutation::BlankGap)]
#[case(Mutation::ExtraGap)]
#[case(Mutation::PermuteCases)]
#[case(Mutation::MissingContractCitation)]
#[case(Mutation::ContractCitationNotDocument)]
#[case(Mutation::UnlistedPairing)]
#[case(Mutation::DuplicateWaiver)]
#[case(Mutation::InputIntegrityFault)]
#[case(Mutation::InvalidPin)]
fn each_mutation_class_satisfies_its_property(#[case] mutation: Mutation) {
    let outcome = run_property(mutation);
    assert!(
        outcome.is_ok(),
        "the L-1 property for {mutation:?} must hold over the generated domain, got {}",
        outcome
            .err()
            .map_or_else(String::new, |err| err.to_string())
    );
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

/// A swap list and a mutation to apply before permuting.
fn permutation_strategy() -> impl Strategy<Value = (Vec<(u32, u32)>, Mutation)> {
    (
        prop::collection::vec((any::<u32>(), any::<u32>()), 1..=12),
        prop::sample::select(vec![
            Mutation::DropSoleCover,
            Mutation::FlipState,
            Mutation::DuplicateId,
        ]),
    )
}

#[test]
fn permuting_cases_does_not_change_validation() {
    let mut runner = test_runner();
    let strategy = permutation_strategy().prop_map(|(swaps, mutation)| {
        let mut built = admissible();
        let mut predicted = apply(&mut built, mutation);
        predicted.sort_by(Fault::sort_cmp);
        let before = faults(&built);
        permute(&mut built.manifest, &swaps);
        let after = faults(&built);
        (predicted, before, after)
    });
    let outcome = runner.run(&strategy, |(predicted, before, after)| {
        prop_assert_eq!(
            &before,
            &after,
            "permuting cases must not change validation"
        );
        prop_assert_eq!(
            &predicted,
            &after,
            "the permuted result must equal the predicted faults"
        );
        Ok(())
    });
    assert!(
        outcome.is_ok(),
        "the L-3 permutation property must hold, got {}",
        outcome
            .err()
            .map_or_else(String::new, |err| err.to_string())
    );
}
