//! Stable class names and sort keys for validation faults.
//!
//! The sort key depends only on content, never on manifest order, so
//! permuting the cases of a manifest cannot change the rendered fault list.

use std::cmp::Ordering;

use crate::faults::{CitationSite, Fault};

impl Fault {
    /// Stable name of the fault class, used for sorting and snapshot names.
    pub(crate) const fn kind(&self) -> &'static str {
        match self {
            Self::UncoveredRequirement { .. } => "uncovered-requirement",
            Self::DuplicateWaiver { .. } => "duplicate-waiver",
            Self::CaseAndWaiver { .. } => "case-and-waiver",
            Self::BlankCaseField { .. } => "blank-case-field",
            Self::UnknownOwner { .. } => "unknown-owner",
            Self::DuplicateCaseId { .. } => "duplicate-case-id",
            Self::EmptyRequirements { .. } => "empty-requirements",
            Self::RequirementNotPermitted { .. } => "requirement-not-permitted",
            Self::UnknownBaseline { .. } => "unknown-baseline",
            Self::BaselineConsumerMismatch { .. } => "baseline-consumer-mismatch",
            Self::UnlistedCitationPairing { .. } => "unlisted-citation-pairing",
            Self::StateMismatch { .. } => "state-mismatch",
            Self::MissingContractCitation { .. } => "missing-contract-citation",
            Self::ContractCitationNotDocument { .. } => "contract-citation-not-document",
            Self::MissingGap { .. } => "missing-gap",
            Self::UnexpectedGap { .. } => "unexpected-gap",
            Self::MissingInputFile { .. } => "missing-input-file",
            Self::OrphanInputFile { .. } => "orphan-input-file",
            Self::DuplicateInputReference { .. } => "duplicate-input-reference",
            Self::InputLengthMismatch { .. } => "input-length-mismatch",
            Self::InvalidUtf8Input { .. } => "invalid-utf8-input",
            Self::UnsupportedInputEncoding { .. } => "unsupported-input-encoding",
            Self::MissingInputEncoding { .. } => "missing-input-encoding",
            Self::ArgumentCountMismatch { .. } => "argument-count-mismatch",
            Self::MalformedInvocation { .. } => "malformed-invocation",
            Self::MissingArgumentEncoding { .. } => "missing-argument-encoding",
            Self::UnsupportedArgumentEncoding { .. } => "unsupported-argument-encoding",
            Self::UndecodableHexArgument { .. } => "undecodable-hex-argument",
            Self::DuplicateBaseline { .. } => "duplicate-baseline",
            Self::InvalidBaselinePin { .. } => "invalid-baseline-pin",
            Self::MissingBaselinePin { .. } => "missing-baseline-pin",
            Self::UnexpectedBaselinePin { .. } => "unexpected-baseline-pin",
            Self::MissingBaselineIssue { .. } => "missing-baseline-issue",
            Self::MissingBaselineRetrieved { .. } => "missing-baseline-retrieved",
            Self::InvalidInspectedDate { .. } => "invalid-inspected-date",
            Self::CitationMissingPath { .. } => "citation-missing-path",
            Self::CitationMissingLines { .. } => "citation-missing-lines",
            Self::CitationInvalidLineRange { .. } => "citation-invalid-line-range",
            Self::CitationMissingDocumentStatus { .. } => "citation-missing-document-status",
            Self::CitationMissingReference { .. } => "citation-missing-reference",
            Self::WaiverBlankReason { .. } => "waiver-blank-reason",
            Self::OwnerBlankId => "owner-blank-id",
            Self::DuplicateOwner { .. } => "duplicate-owner",
            Self::OwnerBlankTracker { .. } => "owner-blank-tracker",
            Self::OwnerSideMismatch { .. } => "owner-side-mismatch",
        }
    }

    /// Compare two faults by content only: site and class first, then the
    /// remaining payload fields. Distinct faults that share a site and class
    /// still have a deterministic order under case permutation.
    pub(crate) fn sort_cmp(left: &Self, right: &Self) -> Ordering {
        left.sort_key()
            .cmp(&right.sort_key())
            .then_with(|| left.cmp(right))
    }

    /// Sorting key: case faults first by case identifier, then waiver and
    /// coverage faults, then orphan input files, then register faults. The
    /// key depends on content only, never on manifest order; `sort_cmp` adds
    /// the payload tie-breaker.
    pub(crate) fn sort_key(&self) -> (u8, String, &'static str) {
        let (bucket, key) = self.sort_site();
        (bucket, key, self.kind())
    }

    /// The bucket and key a fault sorts under, derived from its content
    /// alone.
    fn sort_site(&self) -> (u8, String) {
        if let Some(case_id) = self.case_id() {
            return (0, case_id.to_owned());
        }
        if let Some((consumer, requirement)) = self.pair() {
            return (1, format!("{}/{}", consumer.as_str(), requirement.as_str()));
        }
        if let Some(site) = self.citation_site() {
            return match site {
                CitationSite::Case(id) => (0, id.clone()),
                CitationSite::Waiver {
                    consumer,
                    requirement,
                } => (1, format!("{}/{}", consumer.as_str(), requirement.as_str())),
            };
        }
        if let Self::OrphanInputFile { file } = self {
            return (2, file.clone());
        }
        (3, self.register_key())
    }

    /// The case identifier a case fault names, if it is one.
    fn case_id(&self) -> Option<&str> {
        match self {
            Self::BlankCaseField { case_id, .. }
            | Self::UnknownOwner { case_id, .. }
            | Self::DuplicateCaseId { case_id }
            | Self::EmptyRequirements { case_id }
            | Self::RequirementNotPermitted { case_id, .. }
            | Self::UnknownBaseline { case_id, .. }
            | Self::BaselineConsumerMismatch { case_id, .. }
            | Self::UnlistedCitationPairing { case_id }
            | Self::StateMismatch { case_id, .. }
            | Self::MissingContractCitation { case_id }
            | Self::ContractCitationNotDocument { case_id }
            | Self::MissingGap { case_id }
            | Self::UnexpectedGap { case_id }
            | Self::OwnerSideMismatch { case_id, .. }
            | Self::MissingInputFile { case_id, .. }
            | Self::DuplicateInputReference { case_id, .. }
            | Self::InputLengthMismatch { case_id, .. }
            | Self::InvalidUtf8Input { case_id, .. }
            | Self::UnsupportedInputEncoding { case_id, .. }
            | Self::MissingInputEncoding { case_id, .. }
            | Self::ArgumentCountMismatch { case_id, .. }
            | Self::MalformedInvocation { case_id, .. }
            | Self::MissingArgumentEncoding { case_id, .. }
            | Self::UnsupportedArgumentEncoding { case_id, .. }
            | Self::UndecodableHexArgument { case_id, .. } => Some(case_id.as_str()),
            _ => None,
        }
    }

    /// The consumer and requirement a coverage or waiver fault names.
    fn pair(&self) -> Option<(crate::model::Consumer, crate::model::Requirement)> {
        match self {
            Self::UncoveredRequirement {
                consumer,
                requirement,
            }
            | Self::DuplicateWaiver {
                consumer,
                requirement,
            }
            | Self::CaseAndWaiver {
                consumer,
                requirement,
            }
            | Self::WaiverBlankReason {
                consumer,
                requirement,
            } => Some((*consumer, *requirement)),
            _ => None,
        }
    }

    /// The citation site of a citation-shape fault.
    fn citation_site(&self) -> Option<&CitationSite> {
        match self {
            Self::CitationMissingPath { site }
            | Self::CitationMissingLines { site }
            | Self::CitationInvalidLineRange { site }
            | Self::CitationMissingDocumentStatus { site }
            | Self::CitationMissingReference { site } => Some(site),
            _ => None,
        }
    }

    /// The key a register fault sorts under.
    fn register_key(&self) -> String {
        match self {
            Self::DuplicateOwner { owner } | Self::OwnerBlankTracker { owner } => owner.clone(),
            Self::DuplicateBaseline { baseline }
            | Self::InvalidBaselinePin { baseline }
            | Self::MissingBaselinePin { baseline }
            | Self::UnexpectedBaselinePin { baseline }
            | Self::MissingBaselineIssue { baseline }
            | Self::MissingBaselineRetrieved { baseline }
            | Self::InvalidInspectedDate { baseline } => baseline.clone(),
            _ => String::new(),
        }
    }
}
