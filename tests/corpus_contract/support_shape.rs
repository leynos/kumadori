//! Standard case shapes for each consumer and requirement.
//!
//! Every shape is admissible by construction against the standard baselines
//! and owners in `support.rs`, so the manifest builder can produce a manifest
//! that validates without writing a document.

use crate::{
    model::{Consumer, Dialect, EvidenceState, ObservationKind, Relation, Requirement},
    records::Citation,
    support::{code_citation, document_citation, tracker_citation},
};

/// The fields that distinguish one standard case shape from another.
pub(crate) struct Shape {
    /// Shell dialect the case observes.
    pub(crate) dialect: Dialect,
    /// Observation kind, which decides permitted requirements.
    pub(crate) observation: ObservationKind,
    /// Factual relation to the cited source.
    pub(crate) relation: Relation,
    /// Evidence state Table 3 derives for the baseline and citation.
    pub(crate) state: EvidenceState,
    /// Baseline identifier the citation resolves in.
    pub(crate) baseline: &'static str,
    /// Primary citation.
    pub(crate) citation: Citation,
}

/// Choose the shape for a consumer and requirement so that every pair is
/// admissible by construction.
pub(crate) fn standard_shape(consumer: Consumer, requirement: Requirement) -> Shape {
    match consumer {
        Consumer::Netsuke => netsuke_shape(requirement),
        Consumer::Diapason => diapason_shape(requirement),
    }
}

/// The Netsuke shape for each requirement, using its merged fixes and RFC.
fn netsuke_shape(requirement: Requirement) -> Shape {
    match requirement {
        Requirement::R1 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::SourceBytesPreserved,
            relation: Relation::Mirrors,
            state: EvidenceState::Implemented,
            baseline: "netsuke-main",
            citation: code_citation("src/ir/cmd_interpolate/mod.rs", 10, 20),
        },
        Requirement::R2 => Shape {
            dialect: Dialect::Bash,
            observation: ObservationKind::PossibleEffectRetained,
            relation: Relation::Mirrors,
            state: EvidenceState::Implemented,
            baseline: "netsuke-main",
            citation: code_citation("src/ninja_gen/recipe_shell/mod.rs", 30, 40),
        },
        Requirement::R3 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::ContextFieldUnknownRetained,
            relation: Relation::GapAddressedByKumadori,
            state: EvidenceState::Implemented,
            baseline: "netsuke-main",
            citation: code_citation("src/ir/from_manifest/support/command_resolution.rs", 43, 67),
        },
        Requirement::R4 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::NoSubjectExecution,
            relation: Relation::Mirrors,
            state: EvidenceState::Implemented,
            baseline: "netsuke-main",
            citation: code_citation("src/ninja_gen/command_list/mod.rs", 50, 60),
        },
        Requirement::R5 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::InvalidInputRejected,
            relation: Relation::Mirrors,
            state: EvidenceState::Implemented,
            baseline: "netsuke-main",
            citation: code_citation("src/lint/rules/shellscan/mod.rs", 20, 30),
        },
        Requirement::R6 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::UntouchedBytesPreserved,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "netsuke-rfc-0036",
            citation: document_citation(
                "docs/rfcs/rfc-0036-shell-parsing.md",
                100,
                120,
                "Proposed",
            ),
        },
        Requirement::R7 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::OwnershipSeparated,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "netsuke-tracker-1104",
            citation: tracker_citation("leynos/netsuke#1104"),
        },
    }
}

/// The Diapason shape for each requirement, citing the merged design.
fn diapason_shape(requirement: Requirement) -> Shape {
    match requirement {
        Requirement::R1 => Shape {
            dialect: Dialect::StructuredInvocation,
            observation: ObservationKind::ArgumentBoundariesPreserved,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "diapason-main",
            citation: diapason_design(190, 210),
        },
        Requirement::R2 => Shape {
            dialect: Dialect::Bash,
            observation: ObservationKind::PossibleEffectRetained,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "diapason-main",
            citation: diapason_design(220, 240),
        },
        Requirement::R3 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::ContextFieldUnknownRetained,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "diapason-main",
            citation: diapason_design(250, 270),
        },
        Requirement::R4 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::NoSubjectExecution,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "diapason-main",
            citation: diapason_design(280, 300),
        },
        Requirement::R5 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::ProtectedContentWithheld,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "diapason-main",
            citation: diapason_design(310, 330),
        },
        Requirement::R6 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::UntouchedBytesPreserved,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "diapason-main",
            citation: document_citation(
                "docs/rfcs/rfc-0001-diapason-shell-policy.md",
                40,
                60,
                "Proposed",
            ),
        },
        Requirement::R7 => Shape {
            dialect: Dialect::Posix,
            observation: ObservationKind::OwnershipSeparated,
            relation: Relation::Mirrors,
            state: EvidenceState::Proposed,
            baseline: "diapason-main",
            citation: diapason_design(340, 360),
        },
    }
}

/// A citation of Diapason's merged shell-policy design.
fn diapason_design(first: i64, last: i64) -> Citation {
    document_citation(
        "docs/design/diapason-shell-policy-design.md",
        first,
        last,
        "Draft target architecture; no implementation claim.",
    )
}
