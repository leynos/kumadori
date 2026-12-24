//! Closed enumerations for the conformance corpus manifest.
//!
//! The manifest is test data, not library API, and these types are private to
//! the `corpus_contract` target. Every closed enumeration maps one-to-one onto
//! the tables in `docs/consumer-baselines.md`; the serde renames are the exact
//! spellings the manifest and the document use, so a misspelt value fails at
//! load time instead of silently widening the vocabulary.

use serde::Deserialize;

/// Design requirement R1 to R7 from `docs/kumadori-design.md` §2.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
pub(crate) enum Requirement {
    /// R1: preserve exact source, argument boundaries, and placeholder
    /// provenance.
    R1,
    /// R2: report possible effects and unresolved regions without inventing
    /// any.
    R2,
    /// R3: report context fields and dependency identity, keeping unknowns
    /// explicit.
    R3,
    /// R4: analyse without executing a subject command, and report limits
    /// explicitly.
    R4,
    /// R5: reject invalid input and withhold protected content.
    R5,
    /// R6: refuse unsafe edits and preserve untouched bytes.
    R6,
    /// R7: keep ownership separated and exclude runtime dependencies.
    R7,
}

impl Requirement {
    /// Every requirement the initial profile must cover, in order.
    pub(crate) const ALL: [Self; 7] = [
        Self::R1,
        Self::R2,
        Self::R3,
        Self::R4,
        Self::R5,
        Self::R6,
        Self::R7,
    ];

    /// Short spelling used in manifests and rendered tables.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::R1 => "R1",
            Self::R2 => "R2",
            Self::R3 => "R3",
            Self::R4 => "R4",
            Self::R5 => "R5",
            Self::R6 => "R6",
            Self::R7 => "R7",
        }
    }
}

/// The two first consumers a case can belong to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Consumer {
    /// Netsuke, the build compiler in `leynos/netsuke`.
    Netsuke,
    /// Diapason, the agent runtime in `leynos/vtcode`.
    Diapason,
}

impl Consumer {
    /// Every consumer, in order.
    pub(crate) const ALL: [Self; 2] = [Self::Netsuke, Self::Diapason];

    /// Short spelling used in manifests and rendered tables.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Netsuke => "netsuke",
            Self::Diapason => "diapason",
        }
    }
}

/// The shell dialect a case observes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Dialect {
    /// POSIX shell syntax.
    Posix,
    /// Bash extensions beyond POSIX.
    Bash,
    /// PowerShell syntax, deferred from the initial profile.
    #[serde(rename = "powershell")]
    PowerShell,
    /// An argument vector that never passes through shell parsing.
    StructuredInvocation,
}

impl Dialect {
    /// Whether a case in this dialect counts towards initial-profile
    /// coverage; design §12 defers PowerShell.
    pub(crate) const fn is_initial_profile(self) -> bool { !matches!(self, Self::PowerShell) }
}

/// How a baseline was observed; the first half of the evidence-state rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum BaselineKind {
    /// A commit on the consumer's default branch.
    DefaultBranch,
    /// The head of an open, unmerged pull request.
    OpenPullRequest,
    /// A tracker issue body, which is mutable and records a retrieval time.
    Tracker,
}

/// What kind of source a citation points at; the second half of the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum CitationClass {
    /// Wired, executable code at the pinned commit.
    Code,
    /// A document at the pinned commit, such as an RFC or design record.
    Document,
    /// A tracker issue body.
    Tracker,
}

/// The three evidence states, derived from the baseline kind and citation
/// class by Table 3 of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum EvidenceState {
    /// Wired code on the default branch.
    Implemented,
    /// A merged document, tracker text, or open pull request.
    Proposed,
    /// An unmerged pull request, the draft stack.
    DraftStack,
}

impl EvidenceState {
    /// Short spelling used in manifests and rendered tables.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Implemented => "implemented",
            Self::Proposed => "proposed",
            Self::DraftStack => "draft-stack",
        }
    }

    /// Derive the state Table 3 assigns to a pairing, or `None` when the
    /// pairing is not listed and is therefore a fault.
    pub(crate) const fn derive(kind: BaselineKind, class: CitationClass) -> Option<Self> {
        match (kind, class) {
            (BaselineKind::DefaultBranch, CitationClass::Code) => Some(Self::Implemented),
            (BaselineKind::DefaultBranch, CitationClass::Document)
            | (BaselineKind::Tracker, CitationClass::Tracker) => Some(Self::Proposed),
            (BaselineKind::OpenPullRequest, CitationClass::Code | CitationClass::Document) => {
                Some(Self::DraftStack)
            }
            _ => None,
        }
    }
}

/// A factual relation between the observation and the consumer's cited source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Relation {
    /// The observation restates what the cited source says or does.
    Mirrors,
    /// The consumer's code differs from the consumer's own cited document.
    DivergesFromCitedContract,
    /// The behaviour belongs to a surface Kumadori does not analyse.
    ConsumerOwnedSurface,
    /// The consumer has a need it does not meet in the case's dialect, and
    /// Kumadori supplies the analysis.
    GapAddressedByKumadori,
}

impl Relation {}

/// The closed set of observation kinds, which must equal Table 4.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ObservationKind {
    /// Exact source bytes survive.
    SourceBytesPreserved,
    /// Argument boundaries survive.
    ArgumentBoundariesPreserved,
    /// Each occurrence records its provenance.
    OccurrenceProvenanceRecorded,
    /// A syntactic role is reported.
    SyntacticRoleReported,
    /// An unresolved region is reported rather than guessed at.
    UnresolvedRegionReported,
    /// A possible effect is retained without claiming it is certain.
    PossibleEffectRetained,
    /// Context fields the snapshot cannot record stay explicitly unknown.
    ContextFieldUnknownRetained,
    /// A dependency's identity is reported.
    DependencyIdentityReported,
    /// The subject was analysed without execution.
    NoSubjectExecution,
    /// Exhausting a limit is reported explicitly.
    LimitExhaustionReported,
    /// Invalid input is rejected.
    InvalidInputRejected,
    /// Protected content is withheld from diagnostics.
    ProtectedContentWithheld,
    /// An unsafe edit is refused.
    EditRefused,
    /// Untouched bytes survive an edit unchanged.
    UntouchedBytesPreserved,
    /// Ownership is separated between core and host.
    OwnershipSeparated,
    /// The dependency closure excludes runtime services.
    DependencyClosureExcludes,
}

impl ObservationKind {
    /// Every kind Table 4 lists, in the table's order.
    pub(crate) const ALL: [Self; 16] = [
        Self::SourceBytesPreserved,
        Self::ArgumentBoundariesPreserved,
        Self::OccurrenceProvenanceRecorded,
        Self::SyntacticRoleReported,
        Self::UnresolvedRegionReported,
        Self::PossibleEffectRetained,
        Self::ContextFieldUnknownRetained,
        Self::DependencyIdentityReported,
        Self::NoSubjectExecution,
        Self::LimitExhaustionReported,
        Self::InvalidInputRejected,
        Self::ProtectedContentWithheld,
        Self::EditRefused,
        Self::UntouchedBytesPreserved,
        Self::OwnershipSeparated,
        Self::DependencyClosureExcludes,
    ];

    /// Short spelling used in manifests and rendered tables.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::SourceBytesPreserved => "source-bytes-preserved",
            Self::ArgumentBoundariesPreserved => "argument-boundaries-preserved",
            Self::OccurrenceProvenanceRecorded => "occurrence-provenance-recorded",
            Self::SyntacticRoleReported => "syntactic-role-reported",
            Self::UnresolvedRegionReported => "unresolved-region-reported",
            Self::PossibleEffectRetained => "possible-effect-retained",
            Self::ContextFieldUnknownRetained => "context-field-unknown-retained",
            Self::DependencyIdentityReported => "dependency-identity-reported",
            Self::NoSubjectExecution => "no-subject-execution",
            Self::LimitExhaustionReported => "limit-exhaustion-reported",
            Self::InvalidInputRejected => "invalid-input-rejected",
            Self::ProtectedContentWithheld => "protected-content-withheld",
            Self::EditRefused => "edit-refused",
            Self::UntouchedBytesPreserved => "untouched-bytes-preserved",
            Self::OwnershipSeparated => "ownership-separated",
            Self::DependencyClosureExcludes => "dependency-closure-excludes",
        }
    }

    /// The requirements Table 4 permits this kind to witness.
    pub(crate) const fn permitted_requirements(self) -> &'static [Requirement] {
        use Requirement::{R1, R2, R3, R4, R5, R6, R7};
        match self {
            Self::SourceBytesPreserved => &[R1, R6],
            Self::ArgumentBoundariesPreserved | Self::OccurrenceProvenanceRecorded => &[R1],
            Self::SyntacticRoleReported => &[R1, R2],
            Self::UnresolvedRegionReported => &[R2, R5],
            Self::PossibleEffectRetained => &[R2],
            Self::ContextFieldUnknownRetained | Self::DependencyIdentityReported => &[R3],
            Self::NoSubjectExecution => &[R4],
            Self::LimitExhaustionReported => &[R4, R5],
            Self::InvalidInputRejected | Self::ProtectedContentWithheld => &[R5],
            Self::EditRefused | Self::UntouchedBytesPreserved => &[R6],
            Self::OwnershipSeparated | Self::DependencyClosureExcludes => &[R7],
        }
    }
}

/// What kind of input file a case carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum InputKind {
    /// Shell source in a POSIX, Bash, or PowerShell dialect.
    ShellSource,
    /// An argument vector that never passes through shell parsing.
    StructuredInvocation,
}

/// The side that owns a registered owner identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum OwnerSide {
    /// The Kumadori maintainers.
    Kumadori,
    /// The consumer's maintainers.
    Consumer,
}

/// Where an owner identifier is used by a case.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum OwnerRole {
    /// The case owner.
    Case,
    /// The behaviour owner.
    Behaviour,
}

impl OwnerRole {
    /// Manifest spelling used in diagnostics.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Case => "case_owner",
            Self::Behaviour => "behaviour_owner",
        }
    }
}

impl std::fmt::Display for Requirement {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::fmt::Display for Consumer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::fmt::Display for ObservationKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

impl std::fmt::Display for EvidenceState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
