//! Typed validation faults for the conformance corpus manifest.
//!
//! A [`Fault`] names the case, waiver, baseline, or corpus site it concerns
//! and never carries input bytes or source text, so a rendered report cannot
//! leak a protected value. The class name and sort key live in `fault_class`.

use std::fmt;

use thiserror::Error;

use crate::model::{Consumer, EvidenceState, ObservationKind, OwnerRole, Requirement};

/// A field of a case that must be non-empty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum CaseField {
    /// The case identifier.
    Id,
    /// The observation statement.
    Statement,
    /// The registered case owner.
    CaseOwner,
    /// The registered behaviour owner.
    BehaviourOwner,
}

impl CaseField {
    /// Manifest spelling used in diagnostics.
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Statement => "observation.statement",
            Self::CaseOwner => "case_owner",
            Self::BehaviourOwner => "behaviour_owner",
        }
    }
}

/// Where a citation with a shape fault lives.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum CitationSite {
    /// A case citation, named by its case identifier.
    Case(String),
    /// A waiver citation, named by the consumer and requirement.
    Waiver {
        /// Consumer the waiver belongs to.
        consumer: Consumer,
        /// Requirement the waiver covers.
        requirement: Requirement,
    },
}

impl fmt::Display for CitationSite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Case(id) => write!(f, "case {id}"),
            Self::Waiver {
                consumer,
                requirement,
            } => write!(f, "waiver {}/{requirement}", consumer.as_str()),
        }
    }
}

/// One validation fault class. Each variant carries the site it concerns and
/// no input bytes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Error)]
pub(crate) enum Fault {
    /// A consumer and requirement pair has neither a counting case nor a
    /// waiver.
    #[error("corpus: uncovered requirement {consumer} {requirement}")]
    UncoveredRequirement {
        /// Consumer whose requirement is uncovered.
        consumer: Consumer,
        /// The uncovered requirement.
        requirement: Requirement,
    },
    /// A consumer and requirement pair has more than one waiver.
    #[error("corpus: duplicate waiver for {consumer} {requirement}")]
    DuplicateWaiver {
        /// Consumer the waivers belong to.
        consumer: Consumer,
        /// The doubly waived requirement.
        requirement: Requirement,
    },
    /// A consumer and requirement pair has both a counting case and a waiver.
    #[error("corpus: {consumer} {requirement} has both a case and a waiver")]
    CaseAndWaiver {
        /// Consumer the conflict belongs to.
        consumer: Consumer,
        /// The conflicting requirement.
        requirement: Requirement,
    },
    /// A required case field is blank.
    #[error("case {case_id}: blank `{field}`", field = field.as_str())]
    BlankCaseField {
        /// Identifier of the case, or empty when the identifier is blank.
        case_id: String,
        /// Which field is blank.
        field: CaseField,
    },
    /// An owner identifier is not registered.
    #[error("case {case_id}: {role} `{owner}` is not registered", role = role.as_str())]
    UnknownOwner {
        /// Identifier of the case.
        case_id: String,
        /// Which owner field holds the unknown identifier.
        role: OwnerRole,
        /// The unregistered identifier.
        owner: String,
    },
    /// Two or more cases share an identifier.
    #[error("case {case_id}: duplicate case identifier")]
    DuplicateCaseId {
        /// The duplicated identifier.
        case_id: String,
    },
    /// A case lists no requirements.
    #[error("case {case_id}: requirements list is empty")]
    EmptyRequirements {
        /// Identifier of the case.
        case_id: String,
    },
    /// A requirement is not permitted for the observation kind.
    #[error(
        "case {case_id}: requirement {requirement} is not permitted for observation kind {kind}",
        kind = kind.as_str()
    )]
    RequirementNotPermitted {
        /// Identifier of the case.
        case_id: String,
        /// The unpermitted requirement.
        requirement: Requirement,
        /// The observation kind that does not permit it.
        kind: ObservationKind,
    },
    /// A case names a baseline that is not registered.
    #[error("case {case_id}: baseline `{baseline}` does not exist")]
    UnknownBaseline {
        /// Identifier of the case.
        case_id: String,
        /// The unresolved baseline identifier.
        baseline: String,
    },
    /// A case names a baseline registered for the other consumer.
    #[error("case {case_id}: baseline `{baseline}` belongs to the other consumer")]
    BaselineConsumerMismatch {
        /// Identifier of the case.
        case_id: String,
        /// The mismatched baseline identifier.
        baseline: String,
    },
    /// The baseline kind and citation class are not a listed pairing.
    #[error("case {case_id}: citation pairing is not listed in the evidence-state rule")]
    UnlistedCitationPairing {
        /// Identifier of the case.
        case_id: String,
    },
    /// The declared evidence state differs from the derived state.
    #[error(
        "case {case_id}: evidence state {declared} does not match the derived state {derived}",
        declared = declared.as_str(),
        derived = derived.as_str()
    )]
    StateMismatch {
        /// Identifier of the case.
        case_id: String,
        /// The state the case declares.
        declared: EvidenceState,
        /// The state Table 3 derives.
        derived: EvidenceState,
    },
    /// A divergence case lacks its second citation of the consumer's document.
    #[error("case {case_id}: divergence lacks a contract citation")]
    MissingContractCitation {
        /// Identifier of the case.
        case_id: String,
    },
    /// A divergence case's contract citation is not of class document.
    #[error("case {case_id}: contract citation must be of class document")]
    ContractCitationNotDocument {
        /// Identifier of the case.
        case_id: String,
    },
    /// A gap case has no gap statement.
    #[error("case {case_id}: gap statement is missing or blank")]
    MissingGap {
        /// Identifier of the case.
        case_id: String,
    },
    /// A case of another relation carries a gap statement.
    #[error("case {case_id}: gap statement is only allowed for a gap-addressed case")]
    UnexpectedGap {
        /// Identifier of the case.
        case_id: String,
    },
    /// A declared input file is absent from the listing.
    #[error("case {case_id}: input file `{file}` is missing")]
    MissingInputFile {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A listed input file is referenced by no case.
    #[error("input file `{file}` is not referenced by any case")]
    OrphanInputFile {
        /// The unreferenced file path.
        file: String,
    },
    /// More than one case references the same input file. Every referencing
    /// case receives this fault, so the fault set is independent of order.
    #[error("case {case_id}: input file `{file}` is referenced more than once")]
    DuplicateInputReference {
        /// Identifier of a referencing case.
        case_id: String,
        /// The multiply referenced file path.
        file: String,
    },
    /// The file's byte length differs from the declared length.
    #[error("case {case_id}: input file `{file}` length differs from the declared length")]
    InputLengthMismatch {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A shell-source input declared as UTF-8 does not decode.
    #[error("case {case_id}: input file `{file}` is not valid UTF-8")]
    InvalidUtf8Input {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A shell-source input declares an encoding other than UTF-8.
    #[error("case {case_id}: input file `{file}` declares an unsupported encoding")]
    UnsupportedInputEncoding {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A shell-source input declares no encoding.
    #[error("case {case_id}: input file `{file}` declares no encoding")]
    MissingInputEncoding {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A structured invocation decodes to a different argument count.
    #[error("case {case_id}: input file `{file}` argument count differs from the declared count")]
    ArgumentCountMismatch {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A structured invocation file is not the argument-vector format.
    #[error("case {case_id}: input file `{file}` is not a valid argument vector")]
    MalformedInvocation {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A structured invocation argument has no encoding tag.
    #[error("case {case_id}: input file `{file}` has an argument with no encoding tag")]
    MissingArgumentEncoding {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A structured invocation argument declares an encoding tag other than
    /// `utf-8` or `hex`.
    #[error("case {case_id}: input file `{file}` has an argument with an unsupported encoding")]
    UnsupportedArgumentEncoding {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// A hexadecimal argument value does not decode.
    #[error("case {case_id}: input file `{file}` has an undecodable hexadecimal argument")]
    UndecodableHexArgument {
        /// Identifier of the case.
        case_id: String,
        /// Declared file path.
        file: String,
    },
    /// Two or more baselines share an identifier.
    #[error("register: duplicate baseline `{baseline}`")]
    DuplicateBaseline {
        /// The duplicated baseline identifier.
        baseline: String,
    },
    /// A commit-kind baseline's pin is not 40 lowercase hexadecimal digits.
    #[error("register: baseline `{baseline}` pin must be 40 lowercase hexadecimal digits")]
    InvalidBaselinePin {
        /// The baseline identifier.
        baseline: String,
    },
    /// A commit-kind baseline has no pin.
    #[error("register: baseline `{baseline}` has no commit pin")]
    MissingBaselinePin {
        /// The baseline identifier.
        baseline: String,
    },
    /// A tracker baseline carries a commit pin.
    #[error("register: tracker baseline `{baseline}` must not carry a commit pin")]
    UnexpectedBaselinePin {
        /// The baseline identifier.
        baseline: String,
    },
    /// A tracker baseline has no issue number.
    #[error("register: tracker baseline `{baseline}` has no issue number")]
    MissingBaselineIssue {
        /// The baseline identifier.
        baseline: String,
    },
    /// A tracker baseline has no retrieval time.
    #[error("register: tracker baseline `{baseline}` has no retrieval time")]
    MissingBaselineRetrieved {
        /// The baseline identifier.
        baseline: String,
    },
    /// A baseline's inspection date is not a `YYYY-MM-DD` date.
    #[error("register: baseline `{baseline}` inspection date is not a date")]
    InvalidInspectedDate {
        /// The baseline identifier.
        baseline: String,
    },
    /// A code or document citation has no path.
    #[error("{site}: citation has no path")]
    CitationMissingPath {
        /// The citation's site.
        site: CitationSite,
    },
    /// A code or document citation has no line range.
    #[error("{site}: citation has no line range")]
    CitationMissingLines {
        /// The citation's site.
        site: CitationSite,
    },
    /// A citation's line range is not `1 <= a <= b`.
    #[error("{site}: citation line range must satisfy 1 <= a <= b")]
    CitationInvalidLineRange {
        /// The citation's site.
        site: CitationSite,
    },
    /// A document citation has no status line.
    #[error("{site}: document citation has no status line")]
    CitationMissingDocumentStatus {
        /// The citation's site.
        site: CitationSite,
    },
    /// A tracker citation has no reference.
    #[error("{site}: tracker citation has no reference")]
    CitationMissingReference {
        /// The citation's site.
        site: CitationSite,
    },
    /// A registered owner has a blank identifier.
    #[error("register: owner has a blank identifier")]
    OwnerBlankId,
    /// Two or more owners share an identifier.
    #[error("register: duplicate owner `{owner}`")]
    DuplicateOwner {
        /// The duplicated owner identifier.
        owner: String,
    },
    /// A registered owner has a blank tracker reference.
    #[error("register: owner `{owner}` tracker reference is blank")]
    OwnerBlankTracker {
        /// The owner identifier.
        owner: String,
    },
    /// A case owner is registered on the wrong side.
    #[error(
        "case {case_id}: {role} `{owner}` is registered on the wrong side",
        role = role.as_str()
    )]
    OwnerSideMismatch {
        /// Identifier of the case.
        case_id: String,
        /// Which owner field holds the mismatched identifier.
        role: OwnerRole,
        /// The owner identifier.
        owner: String,
    },
    /// A waiver's reason is blank.
    #[error("waiver {consumer}/{requirement}: reason is blank", consumer = consumer.as_str())]
    WaiverBlankReason {
        /// Consumer the waiver belongs to.
        consumer: Consumer,
        /// Requirement the waiver covers.
        requirement: Requirement,
    },
}
