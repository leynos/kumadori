//! Single-case mutation table for the L-1 lemma.
//!
//! Nine mutation classes each find one case, change one site of it, and
//! predict the single fault the model should report. Grouping them by the
//! changed field keeps the table readable and gives `support_mutation` one
//! entry point for every single-case mutation.

use crate::{
    faults::Fault,
    model::{CitationClass, Consumer, Relation, Requirement},
    records::CaseRecord,
    support::code_citation,
    support_manifest::Built,
    support_mutation::Mutation,
};

/// Which case a single-site mutation finds before changing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CaseTarget {
    /// The first case in the manifest.
    First,
    /// The first gap case.
    Gap,
    /// The first case that is not a gap case.
    NonGap,
    /// The first netsuke R6 case whose citation is a document.
    NetsukeR6Document,
    /// The case pinned to the netsuke tracker baseline.
    TrackerBaseline,
}

impl CaseTarget {
    /// Whether `case` is the kind of case this target selects.
    fn matches(self, case: &CaseRecord) -> bool {
        match self {
            Self::First => true,
            Self::Gap => case.relation == Relation::GapAddressedByKumadori,
            Self::NonGap => case.relation != Relation::GapAddressedByKumadori,
            Self::NetsukeR6Document => {
                case.consumer == Consumer::Netsuke
                    && case.requirements.contains(&Requirement::R6)
                    && case.citation.class == CitationClass::Document
            }
            Self::TrackerBaseline => case.baseline == "netsuke-tracker-1104",
        }
    }
}

/// A single-site mutation of one case: how to find it, how to change it, and
/// the fault the change predicts.
struct CaseChange {
    /// The case to change.
    target: CaseTarget,
    /// The change applied to that case.
    mutate: fn(&mut CaseRecord),
    /// The single fault the changed case must produce.
    fault: fn(&CaseRecord) -> Fault,
}

/// Apply `mutation`'s single-case change and return the fault it predicts, or
/// an empty list when no case matches the mutation's target.
pub(crate) fn apply_case_change(built: &mut Built, mutation: Mutation) -> Vec<Fault> {
    let Some(change) = case_change(mutation) else {
        return Vec::new();
    };
    let Some(case) = built
        .manifest
        .cases
        .iter_mut()
        .find(|case| change.target.matches(case))
    else {
        return Vec::new();
    };
    (change.mutate)(case);
    vec![(change.fault)(case)]
}

/// The case change `mutation` performs, or `None` when it is not a
/// single-case change.
fn case_change(mutation: Mutation) -> Option<CaseChange> {
    baseline_change(mutation)
        .or_else(|| gap_change(mutation))
        .or_else(|| citation_change(mutation))
}

/// A change to the first case's baseline.
fn baseline_change(mutation: Mutation) -> Option<CaseChange> {
    let change = match mutation {
        Mutation::MissingBaseline => CaseChange {
            target: CaseTarget::First,
            mutate: |case| case.baseline = "no-such-baseline".to_owned(),
            fault: |case| Fault::UnknownBaseline {
                case_id: case.id.clone(),
                baseline: case.baseline.clone(),
            },
        },
        Mutation::OtherConsumerBaseline => CaseChange {
            target: CaseTarget::First,
            mutate: |case| case.baseline = format!("{}-main", Consumer::Diapason.as_str()),
            fault: |case| Fault::BaselineConsumerMismatch {
                case_id: case.id.clone(),
                baseline: case.baseline.clone(),
            },
        },
        Mutation::OtherKindBaseline => CaseChange {
            target: CaseTarget::NetsukeR6Document,
            mutate: |case| case.baseline = "netsuke-tracker-1104".to_owned(),
            fault: |case| Fault::UnlistedCitationPairing {
                case_id: case.id.clone(),
            },
        },
        _ => return None,
    };
    Some(change)
}

/// A change to a case's gap statement.
fn gap_change(mutation: Mutation) -> Option<CaseChange> {
    let change = match mutation {
        Mutation::BlankGap => CaseChange {
            target: CaseTarget::Gap,
            mutate: |case| case.gap = Some(String::new()),
            fault: |case| Fault::MissingGap {
                case_id: case.id.clone(),
            },
        },
        Mutation::ExtraGap => CaseChange {
            target: CaseTarget::NonGap,
            mutate: |case| case.gap = Some("This case is not a gap case.".to_owned()),
            fault: |case| Fault::UnexpectedGap {
                case_id: case.id.clone(),
            },
        },
        _ => return None,
    };
    Some(change)
}

/// A change to a case's contract citation or citation pairing.
fn citation_change(mutation: Mutation) -> Option<CaseChange> {
    let change = match mutation {
        Mutation::MissingContractCitation => CaseChange {
            target: CaseTarget::First,
            mutate: |case| {
                case.relation = Relation::DivergesFromCitedContract;
                case.contract_citation = None;
            },
            fault: |case| Fault::MissingContractCitation {
                case_id: case.id.clone(),
            },
        },
        Mutation::ContractCitationNotDocument => CaseChange {
            target: CaseTarget::First,
            mutate: |case| {
                case.relation = Relation::DivergesFromCitedContract;
                case.contract_citation = Some(code_citation("src/lib.rs", 1, 2));
            },
            fault: |case| Fault::ContractCitationNotDocument {
                case_id: case.id.clone(),
            },
        },
        Mutation::UnlistedPairing => CaseChange {
            target: CaseTarget::TrackerBaseline,
            mutate: |case| case.citation = code_citation("src/lib.rs", 1, 2),
            fault: |case| Fault::UnlistedCitationPairing {
                case_id: case.id.clone(),
            },
        },
        _ => return None,
    };
    Some(change)
}
