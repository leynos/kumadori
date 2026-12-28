//! Manifest builders and shared state for the behaviour scenarios.
//!
//! Each behaviour scenario names a manifest shape in Gherkin; these builders
//! produce it from the admissible manifest, and `CorpusState` carries the
//! manifest, the validation or load outcome, and the case identifier the
//! scenario expects the fault to name between steps.

use rstest::fixture;
use rstest_bdd::Slot;

use crate::{
    faults::Fault,
    load::LoadError,
    model::{Consumer, Dialect, EvidenceState, Relation, Requirement},
    records::Manifest,
    support_manifest::{Built, admissible},
    support_mutation::{Mutation, apply},
};

/// The outcome a scenario's `When` step records.
#[derive(Clone)]
pub(crate) enum Outcome {
    /// The manifest was validated.
    Validated(std::result::Result<(), Vec<Fault>>),
    /// A manifest document was loaded.
    Loaded(std::result::Result<Manifest, LoadError>),
}

/// Shared state across one behaviour scenario.
#[derive(Default)]
pub(crate) struct CorpusState {
    /// The manifest under test, when it was built in memory.
    pub(crate) built: Slot<Built>,
    /// The manifest document under test, when it is loaded from text.
    pub(crate) text: Slot<String>,
    /// The recorded outcome of the `When` step.
    pub(crate) outcome: Slot<Outcome>,
    /// The case identifier a `Then` step expects a fault to name.
    pub(crate) target: Slot<String>,
}

impl std::fmt::Debug for CorpusState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CorpusState")
            .field("built", &self.built.is_filled())
            .field("text", &self.text.is_filled())
            .field("outcome", &self.outcome.is_filled())
            .field("target", &self.target.get())
            .finish()
    }
}

/// A fresh scenario state fixture.
// The explicit struct literal keeps the body off one line, because a single
// expression body trips Whitaker's `unused_braces` inside the generated
// rstest wrapper.
#[fixture]
pub(crate) fn corpus_state() -> CorpusState {
    CorpusState {
        built: Slot::default(),
        text: Slot::default(),
        outcome: Slot::default(),
        target: Slot::default(),
    }
}

/// Build an admissible manifest, then apply `mutation` to it.
fn mutated(mutation: Mutation) -> Built {
    let mut built = admissible();
    let _ = apply(&mut built, mutation);
    built
}

/// Mutate the first case matching `predicate` and return its identifier, or
/// an empty identifier when no case matches.
fn mutate_case(
    built: &mut Built,
    predicate: impl Fn(&crate::records::CaseRecord) -> bool,
    mutate: impl FnOnce(&mut crate::records::CaseRecord),
) -> String {
    built
        .manifest
        .cases
        .iter_mut()
        .find(|case| predicate(case))
        .map_or_else(String::new, |case| {
            mutate(case);
            case.id.clone()
        })
}

/// A manifest in which the first case's behaviour owner is blank.
pub(crate) fn blank_behaviour_owner() -> (Built, String) {
    let built = mutated(Mutation::BlankBehaviourOwner);
    let target = built
        .manifest
        .cases
        .first()
        .map_or_else(String::new, |case| case.id.clone());
    (built, target)
}

/// A manifest whose Diapason R1 case cites the open pull request baseline and
/// declares the implemented state.
pub(crate) fn open_pr_declared_implemented() -> (Built, String) {
    let mut built = admissible();
    let target = mutate_case(
        &mut built,
        |case| case.consumer == Consumer::Diapason && case.requirements.contains(&Requirement::R1),
        |case| {
            case.baseline = "diapason-prototype".to_owned();
            case.evidence_state = EvidenceState::Implemented;
        },
    );
    (built, target)
}

/// A manifest with no Diapason R6 case and no waiver.
pub(crate) fn no_diapason_r6() -> Built {
    let mut built = admissible();
    let removed: Vec<String> = built
        .manifest
        .cases
        .iter()
        .filter(|case| {
            case.consumer == Consumer::Diapason && case.requirements.contains(&Requirement::R6)
        })
        .map(|case| case.input.file.clone())
        .collect();
    built.manifest.cases.retain(|case| {
        !(case.consumer == Consumer::Diapason && case.requirements.contains(&Requirement::R6))
    });
    for file in removed {
        built.inputs.remove(&file);
    }
    built
}

/// A manifest whose only Netsuke R3 case is in the PowerShell dialect.
pub(crate) fn powershell_only_r3() -> (Built, String) {
    let mut built = admissible();
    let target = mutate_case(
        &mut built,
        |case| case.consumer == Consumer::Netsuke && case.requirements.contains(&Requirement::R3),
        |case| {
            case.dialect = Dialect::PowerShell;
            case.relation = Relation::Mirrors;
            case.gap = None;
        },
    );
    (built, target)
}

/// A manifest whose only initial-profile Netsuke R3 case is a gap case with a
/// gap statement.
pub(crate) fn gap_r3() -> (Built, String) {
    let built = admissible();
    let target = built
        .manifest
        .cases
        .iter()
        .find(|case| {
            case.consumer == Consumer::Netsuke && case.requirements.contains(&Requirement::R3)
        })
        .map_or_else(String::new, |case| case.id.clone());
    (built, target)
}

/// A manifest in which the gap case's gap statement is empty.
pub(crate) fn blank_gap() -> (Built, String) {
    let built = mutated(Mutation::BlankGap);
    let target = built
        .manifest
        .cases
        .iter()
        .find(|case| case.relation == Relation::GapAddressedByKumadori)
        .map_or_else(String::new, |case| case.id.clone());
    (built, target)
}

/// Whether the named case has a non-blank gap statement.
pub(crate) fn case_states_gap(built: &Built, case_id: &str) -> bool {
    built
        .manifest
        .cases
        .iter()
        .find(|case| case.id == case_id)
        .and_then(|case| case.gap.as_deref())
        .is_some_and(|gap| !gap.trim().is_empty())
}

/// Load the committed corpus from the repository root as a `Built`.
pub(crate) fn committed_built() -> Result<Built, String> {
    let root = crate::test_paths::repository_root().join("tests/corpus");
    let dir = crate::load::open_corpus(&root).map_err(|err| format!("open corpus: {err}"))?;
    let (manifest, inputs) =
        crate::load::load_corpus(&dir).map_err(|err| format!("load corpus: {err}"))?;
    Ok(Built { manifest, inputs })
}

/// The text of a manifest whose only observation kind is the authority-bearing
/// `allow`.
pub(crate) fn allow_observation_text() -> String {
    crate::load_tests::manifest_with_observation("allow")
}
