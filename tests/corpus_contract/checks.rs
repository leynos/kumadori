//! The ablation switches for the validator's invariants.
//!
//! `Checks` exists so that the ablation table can disable one invariant at a
//! time and prove that no check is dead. The committed corpus always runs
//! every check through `Checks::ALL`. The disabled set is stored as a
//! collection rather than a row of booleans so the structure cannot acquire
//! an impossible combination.

use std::collections::BTreeSet;

/// One of the six check switches, for the ablation table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum CheckKind {
    /// `INV-1` coverage by a counting case or a single waiver.
    Coverage,
    /// `INV-2` case completeness and permitted requirements.
    Completeness,
    /// `INV-3` baseline resolution.
    BaselineResolution,
    /// `INV-4` evidence-state rule, divergence citation, and gap statements.
    StateRule,
    /// `INV-5` input file integrity.
    InputIntegrity,
    /// `INV-9` register, citation, and waiver well-formedness.
    RegisterWellformedness,
}

impl CheckKind {
    /// Every check, in a stable order.
    pub(crate) const ALL: [Self; 6] = [
        Self::Coverage,
        Self::Completeness,
        Self::BaselineResolution,
        Self::StateRule,
        Self::InputIntegrity,
        Self::RegisterWellformedness,
    ];
}

/// Which invariant checks run. `Checks::ALL` is what the corpus runs; a test
/// may disable one check for the ablation table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Checks {
    disabled: BTreeSet<CheckKind>,
}

impl Checks {
    /// Every check enabled.
    pub(crate) fn all() -> Self {
        Self {
            disabled: BTreeSet::new(),
        }
    }

    /// The same set with exactly one check disabled.
    pub(crate) fn without(mut self, disabled: CheckKind) -> Self {
        self.disabled.insert(disabled);
        self
    }

    /// Whether `kind` runs.
    pub(crate) fn is_enabled(&self, kind: CheckKind) -> bool { !self.disabled.contains(&kind) }
}
