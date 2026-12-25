//! Behaviour scenarios 1 to 8 for the conformance corpus contract.
//!
//! The Gherkin text lives in `tests/features/conformance_corpus.feature`; these
//! step definitions drive the validator and loader. Scenario 1 runs over the
//! committed corpus in `tests/corpus/`.

use camino::Utf8Path;
use rstest_bdd_macros::{given, scenario, then, when};

use crate::{
    checks::Checks,
    faults::Fault,
    load::{LoadError, parse_manifest},
    model::{Consumer, Requirement},
    support_scenarios::{
        CorpusState,
        Outcome,
        blank_behaviour_owner,
        blank_gap,
        case_states_gap,
        corpus_state,
        gap_r3,
        no_diapason_r6,
        open_pr_declared_implemented,
        powershell_only_r3,
    },
    validate::validate,
};

/// The result type step functions return.
type StepResult = rstest_bdd::StepResult<(), String>;

/// Call `validate` on a built manifest and store the outcome.
fn validate_built(corpus_state: &CorpusState, built: crate::support_manifest::Built) {
    let result = validate(&built.manifest, &built.inputs, &Checks::all());
    corpus_state.outcome.set(Outcome::Validated(result));
    corpus_state.built.set(built);
}

/// Fail the step when there is no recorded validation outcome.
fn validated_outcome(
    corpus_state: &CorpusState,
) -> Result<std::result::Result<(), Vec<Fault>>, String> {
    match corpus_state.outcome.get() {
        Some(Outcome::Validated(result)) => Ok(result),
        Some(Outcome::Loaded(_)) => Err("expected a validation outcome, found a load".to_owned()),
        None => Err("no manifest has been validated in this scenario".to_owned()),
    }
}

#[given("the committed corpus manifest")]
fn committed_manifest(corpus_state: &CorpusState) -> StepResult {
    let built = crate::support_scenarios::committed_built()?;
    validate_built(corpus_state, built);
    Ok(())
}

#[given("a manifest in which one case has an empty behaviour owner")]
fn empty_behaviour_owner(corpus_state: &CorpusState) {
    let (built, target) = blank_behaviour_owner();
    corpus_state.target.set(target);
    validate_built(corpus_state, built);
}

#[given("a case that cites an open pull request baseline")]
fn open_pr_baseline(corpus_state: &CorpusState) {
    let (built, target) = open_pr_declared_implemented();
    corpus_state.target.set(target);
    validate_built(corpus_state, built);
}

#[given("the case declares the implemented state")]
fn case_declares_implemented(corpus_state: &CorpusState) {
    assert!(
        corpus_state.built.is_filled(),
        "the case was not prepared before declaring its state"
    );
}

#[given("a manifest with no Diapason case for R6 and no waiver")]
fn no_diapason_r6_case(corpus_state: &CorpusState) {
    validate_built(corpus_state, no_diapason_r6());
}

#[given("a manifest whose only Netsuke case for R3 has the powershell dialect")]
fn powershell_only(corpus_state: &CorpusState) {
    let (built, target) = powershell_only_r3();
    corpus_state.target.set(target);
    validate_built(corpus_state, built);
}

#[given("a manifest whose only initial-profile Netsuke case for R3 is a gap")]
fn gap_only(corpus_state: &CorpusState) {
    let (built, target) = gap_r3();
    corpus_state.target.set(target);
    validate_built(corpus_state, built);
}

#[given("the case states what Netsuke lacks for that dialect")]
fn gap_states_lacking(corpus_state: &CorpusState) -> StepResult {
    let Some(built) = corpus_state.built.get() else {
        return Err("no manifest was built".to_owned());
    };
    let Some(target) = corpus_state.target.get() else {
        return Err("no target case was recorded".to_owned());
    };
    if case_states_gap(&built, &target) {
        Ok(())
    } else {
        Err(format!("case {target} should state the gap"))
    }
}

#[given("a manifest in which a gap case has an empty gap statement")]
fn empty_gap(corpus_state: &CorpusState) {
    let (built, target) = blank_gap();
    corpus_state.target.set(target);
    validate_built(corpus_state, built);
}

#[given("a manifest whose case observes the kind \"allow\"")]
fn observes_allow(corpus_state: &CorpusState) {
    corpus_state
        .text
        .set(crate::support_scenarios::allow_observation_text());
}

#[when("the corpus contract is validated")]
fn corpus_validated(corpus_state: &CorpusState) -> StepResult {
    match corpus_state.outcome.get() {
        Some(Outcome::Validated(_)) => Ok(()),
        Some(Outcome::Loaded(_)) => Err("the manifest was loaded, not validated".to_owned()),
        None => Err("no manifest is ready to validate".to_owned()),
    }
}

#[when("the manifest is loaded")]
fn manifest_loaded(corpus_state: &CorpusState) -> StepResult {
    let Some(text) = corpus_state.text.get() else {
        return Err("no manifest text was prepared".to_owned());
    };
    let result = parse_manifest(&text, Utf8Path::new("manifest.toml"));
    corpus_state.outcome.set(Outcome::Loaded(result));
    Ok(())
}

#[then("validation succeeds")]
fn validation_succeeds(corpus_state: &CorpusState) -> StepResult {
    match validated_outcome(corpus_state)? {
        Ok(()) => Ok(()),
        Err(faults) => Err(format!(
            "validation should succeed, got: {}",
            crate::render::render_faults(&faults)
        )),
    }
}

#[then("each consumer has a case or a waiver for each of R1 to R7")]
fn each_requirement_covered(corpus_state: &CorpusState) -> StepResult {
    let Some(built) = corpus_state.built.get() else {
        return Err("no manifest was loaded in this scenario".to_owned());
    };
    match crate::corpus_tests::missing_coverage(&built.manifest) {
        None => Ok(()),
        Some((consumer, requirement)) => Err(format!(
            "no initial-profile case or waiver for {} {requirement}",
            consumer.as_str()
        )),
    }
}

#[then("validation fails with a missing-owner fault naming that case")]
fn fails_missing_owner(corpus_state: &CorpusState) -> StepResult {
    let target = corpus_state.target.get().unwrap_or_default();
    expect_fault(
        corpus_state,
        &target,
        |fault| matches!(fault, Fault::BlankCaseField { case_id, .. } if case_id == &target),
        "a blank required field",
    )
}

#[then("validation fails with a state-mismatch fault naming that case")]
fn fails_state_mismatch(corpus_state: &CorpusState) -> StepResult {
    let target = corpus_state.target.get().unwrap_or_default();
    expect_fault(
        corpus_state,
        &target,
        |fault| matches!(fault, Fault::StateMismatch { case_id, .. } if case_id == &target),
        "a state mismatch",
    )
}

#[then("validation fails with an uncovered-requirement fault for diapason R6")]
fn fails_uncovered_diapason_r6(corpus_state: &CorpusState) -> StepResult {
    expect_uncovered(corpus_state, Consumer::Diapason, Requirement::R6)
}

#[then("validation fails with an uncovered-requirement fault for netsuke R3")]
fn fails_uncovered_netsuke_r3(corpus_state: &CorpusState) -> StepResult {
    expect_uncovered(corpus_state, Consumer::Netsuke, Requirement::R3)
}

#[then("validation fails with a missing-gap fault naming that case")]
fn fails_missing_gap(corpus_state: &CorpusState) -> StepResult {
    let target = corpus_state.target.get().unwrap_or_default();
    expect_fault(
        corpus_state,
        &target,
        |fault| matches!(fault, Fault::MissingGap { case_id } if case_id == &target),
        "a missing gap",
    )
}

#[then("loading fails and names the unknown observation kind")]
fn load_fails_unknown_kind(corpus_state: &CorpusState) -> StepResult {
    match corpus_state.outcome.get() {
        Some(Outcome::Loaded(Err(LoadError::UnknownValue {
            vocabulary: crate::load_vocabulary::Vocabulary::ObservationKind,
            ..
        }))) => Ok(()),
        Some(Outcome::Loaded(Ok(_))) => {
            Err("loading should have failed for kind `allow`".to_owned())
        }
        Some(Outcome::Loaded(Err(other))) => {
            Err(format!("loading failed with an unexpected error: {other}"))
        }
        _ => Err("the manifest was not loaded in this scenario".to_owned()),
    }
}

/// Assert validation failed with a fault satisfying `matches` and naming the
/// expected case or pair.
fn expect_fault(
    corpus_state: &CorpusState,
    target: &str,
    matches: impl Fn(&Fault) -> bool,
    description: &str,
) -> StepResult {
    let faults = expect_failed(corpus_state)?;
    if faults.iter().any(matches) {
        Ok(())
    } else {
        Err(format!(
            "expected {description} naming `{target}`, got: {}",
            crate::render::render_faults(&faults)
        ))
    }
}

/// Assert validation failed with an uncovered-requirement fault for `pair`.
fn expect_uncovered(
    corpus_state: &CorpusState,
    consumer: Consumer,
    requirement: Requirement,
) -> StepResult {
    let faults = expect_failed(corpus_state)?;
    let matches = faults.iter().any(|fault| {
        matches!(
            fault,
            Fault::UncoveredRequirement {
                consumer: got_consumer,
                requirement: got_requirement,
            } if *got_consumer == consumer && *got_requirement == requirement
        )
    });
    if matches {
        Ok(())
    } else {
        Err(format!(
            "expected an uncovered-requirement fault for {} {requirement}, got: {}",
            consumer.as_str(),
            crate::render::render_faults(&faults)
        ))
    }
}

/// Return the fault list of a failed validation, or an error if it passed.
fn expect_failed(corpus_state: &CorpusState) -> Result<Vec<Fault>, String> {
    match validated_outcome(corpus_state)? {
        Err(faults) => Ok(faults),
        Ok(()) => Err("validation should have failed but succeeded".to_owned()),
    }
}

#[scenario(
    path = "tests/features/conformance_corpus.feature",
    name = "Every requirement has a consumer case or a cited waiver"
)]
fn every_requirement_covered(corpus_state: CorpusState) { let _ = &corpus_state; }

#[scenario(
    path = "tests/features/conformance_corpus.feature",
    name = "A case without a behaviour owner is rejected"
)]
fn case_without_behaviour_owner(corpus_state: CorpusState) { let _ = &corpus_state; }

#[scenario(
    path = "tests/features/conformance_corpus.feature",
    name = "Draft-stack evidence cannot be recorded as implemented"
)]
fn draft_stack_recorded_as_implemented(corpus_state: CorpusState) {}

#[scenario(
    path = "tests/features/conformance_corpus.feature",
    name = "A requirement with no honest witness needs a waiver"
)]
fn requirement_without_witness(corpus_state: CorpusState) {}

#[scenario(
    path = "tests/features/conformance_corpus.feature",
    name = "A PowerShell-only witness does not cover the initial profile"
)]
fn powershell_only_witness(corpus_state: CorpusState) {}

#[scenario(
    path = "tests/features/conformance_corpus.feature",
    name = "A recorded gap that Kumadori addresses covers the requirement"
)]
fn recorded_gap_covers(corpus_state: CorpusState) {}

#[scenario(
    path = "tests/features/conformance_corpus.feature",
    name = "A gap case must state the gap"
)]
fn gap_case_must_state_gap(corpus_state: CorpusState) {}

#[scenario(
    path = "tests/features/conformance_corpus.feature",
    name = "An authority-bearing observation is refused"
)]
fn authority_bearing_refused(corpus_state: CorpusState) {}
