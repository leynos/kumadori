//! Mutation helpers and their predicted fault sets for the L-1 lemma.
//!
//! Each mutation changes one site of an admissible manifest and returns the
//! exact fault set the model predicts for it. The oracle is computed from the
//! model without calling `validate`, so a validator that reports every fault
//! or none is rejected.

use crate::{
    faults::{CaseField, Fault},
    model::{CitationClass, Consumer, EvidenceState, Relation, Requirement},
    records::CaseRecord,
    support::{code_citation, finish_case, standard_parts},
    support_manifest::Built,
};

/// A single-site mutation class the L-1 lemma covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mutation {
    DropSoleCover,
    DropRedundant,
    BlankId,
    BlankStatement,
    BlankCaseOwner,
    BlankBehaviourOwner,
    MissingBaseline,
    OtherConsumerBaseline,
    OtherKindBaseline,
    FlipState,
    DuplicateId,
    ConflictingWaiver,
    UnpermittedRequirement,
    BlankGap,
    ExtraGap,
    PermuteCases,
    MissingContractCitation,
    ContractCitationNotDocument,
    UnlistedPairing,
    DuplicateWaiver,
    InputIntegrityFault,
    InvalidPin,
}

/// Apply `mutation` to `built` and return the exact predicted fault set.
pub(crate) fn apply(built: &mut Built, mutation: Mutation) -> Vec<Fault> {
    match mutation {
        Mutation::DropSoleCover => drop_sole_cover(built),
        Mutation::DropRedundant => {
            let id = add_redundant_case(built);
            drop_case_by_id(built, &id);
            Vec::new()
        }
        Mutation::BlankId => blank_field(built, 0, CaseField::Id),
        Mutation::BlankStatement => blank_field(built, 0, CaseField::Statement),
        Mutation::BlankCaseOwner => blank_field(built, 0, CaseField::CaseOwner),
        Mutation::BlankBehaviourOwner => blank_field(built, 0, CaseField::BehaviourOwner),
        Mutation::MissingBaseline => retarget_missing(built),
        Mutation::OtherConsumerBaseline => retarget_other_consumer(built),
        Mutation::OtherKindBaseline => retarget_other_kind(built),
        Mutation::FlipState => flip_state(built),
        Mutation::DuplicateId => duplicate_id(built),
        Mutation::ConflictingWaiver => conflicting_waiver(built),
        Mutation::UnpermittedRequirement => unpermitted_requirement(built),
        Mutation::BlankGap => blank_gap(built),
        Mutation::ExtraGap => extra_gap(built),
        Mutation::PermuteCases => {
            built.manifest.cases.reverse();
            Vec::new()
        }
        Mutation::MissingContractCitation => missing_contract_citation(built),
        Mutation::ContractCitationNotDocument => contract_citation_not_document(built),
        Mutation::UnlistedPairing => unlisted_pairing(built),
        Mutation::DuplicateWaiver => duplicate_waiver(built),
        Mutation::InputIntegrityFault => input_integrity_fault(built),
        Mutation::InvalidPin => invalid_pin(built),
    }
}

/// Remove a case that is the only counting cover for its pair, and its input
/// file. The chosen case is the first whose pair no other counting case also
/// covers, so the mutation always leaves exactly one uncovered requirement.
fn drop_sole_cover(built: &mut Built) -> Vec<Fault> {
    let Some(position) = sole_cover_position(&built.manifest) else {
        return Vec::new();
    };
    let Some(case) = built.manifest.cases.get(position) else {
        return Vec::new();
    };
    let consumer = case.consumer;
    let Some(requirement) = case.requirements.first().copied() else {
        return Vec::new();
    };
    let file = case.input.file.clone();
    built.manifest.cases.remove(position);
    built.inputs.remove(&file);
    vec![Fault::UncoveredRequirement {
        consumer,
        requirement,
    }]
}

/// The position of a counting case whose first requirement no other counting
/// case covers.
fn sole_cover_position(manifest: &crate::records::Manifest) -> Option<usize> {
    manifest.cases.iter().enumerate().find_map(|(index, case)| {
        let requirement = case.requirements.first().copied()?;
        let cover_count = manifest
            .cases
            .iter()
            .filter(|other| {
                other.consumer == case.consumer
                    && other.requirements.contains(&requirement)
                    && other.dialect.is_initial_profile()
                    && other.relation != Relation::ConsumerOwnedSurface
            })
            .count();
        (cover_count == 1).then_some(index)
    })
}

/// Add a redundant counting case for netsuke R1 and return its identifier.
fn add_redundant_case(built: &mut Built) -> String {
    let id = "netsuke-R1-redundant".to_owned();
    let case = standard_case_for(&mut built.inputs, &id);
    built.manifest.cases.push(case);
    id
}

/// A standard netsuke R1 case with `id` and its input file.
fn standard_case_for(inputs: &mut crate::records::InputListing, id: &str) -> CaseRecord {
    let parts = crate::support::CaseParts {
        id: id.to_owned(),
        ..standard_parts(Consumer::Netsuke, Requirement::R1)
    };
    finish_case(parts, inputs)
}

/// Remove the case with `id` and its input file.
fn drop_case_by_id(built: &mut Built, id: &str) {
    if let Some(position) = built.manifest.cases.iter().position(|c| c.id == id) {
        let file = built.manifest.cases.remove(position).input.file;
        built.inputs.remove(&file);
    }
}

/// Blank one required field of the case at `index`.
fn blank_field(built: &mut Built, index: usize, field: CaseField) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.get_mut(index) else {
        return Vec::new();
    };
    match field {
        CaseField::Id => case.id.clear(),
        CaseField::Statement => case.observation.statement.clear(),
        CaseField::CaseOwner => case.case_owner.clear(),
        CaseField::BehaviourOwner => case.behaviour_owner.clear(),
    }
    vec![Fault::BlankCaseField {
        case_id: if field == CaseField::Id {
            String::new()
        } else {
            case.id.clone()
        },
        field,
    }]
}

/// Retarget the first case to a baseline that does not exist.
fn retarget_missing(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.first_mut() else {
        return Vec::new();
    };
    case.baseline = "no-such-baseline".to_owned();
    vec![Fault::UnknownBaseline {
        case_id: case.id.clone(),
        baseline: case.baseline.clone(),
    }]
}

/// Retarget the first case to the other consumer's default-branch baseline of
/// the same kind, so only the consumer check fires.
fn retarget_other_consumer(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.first_mut() else {
        return Vec::new();
    };
    case.baseline = format!("{}-main", Consumer::Diapason.as_str());
    vec![Fault::BaselineConsumerMismatch {
        case_id: case.id.clone(),
        baseline: case.baseline.clone(),
    }]
}

/// Retarget a netsuke R6 case (document citation) to the tracker baseline,
/// where a document citation is an unlisted pairing.
fn retarget_other_kind(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.iter_mut().find(|case| {
        case.consumer == Consumer::Netsuke && case.requirements.contains(&Requirement::R6)
    }) else {
        return Vec::new();
    };
    if case.citation.class != CitationClass::Document {
        return Vec::new();
    }
    case.baseline = "netsuke-tracker-1104".to_owned();
    // The tracker baseline matches the consumer, so only the pairing fires.
    vec![Fault::UnlistedCitationPairing {
        case_id: case.id.clone(),
    }]
}

/// Flip the first case's declared state to a different valid state.
fn flip_state(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.first_mut() else {
        return Vec::new();
    };
    let derived = case.evidence_state;
    let declared = match derived {
        EvidenceState::Implemented => EvidenceState::Proposed,
        EvidenceState::Proposed | EvidenceState::DraftStack => EvidenceState::Implemented,
    };
    case.evidence_state = declared;
    vec![Fault::StateMismatch {
        case_id: case.id.clone(),
        declared,
        derived,
    }]
}

/// Give the second case the first case's identifier.
fn duplicate_id(built: &mut Built) -> Vec<Fault> {
    let Some(first) = built.manifest.cases.first().map(|case| case.id.clone()) else {
        return Vec::new();
    };
    let Some(second) = built.manifest.cases.get_mut(1) else {
        return Vec::new();
    };
    second.id = first.clone();
    vec![Fault::DuplicateCaseId { case_id: first }]
}

/// Add a waiver for a pair that already has a counting case.
fn conflicting_waiver(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.first() else {
        return Vec::new();
    };
    let consumer = case.consumer;
    let Some(requirement) = case.requirements.first().copied() else {
        return Vec::new();
    };
    built
        .manifest
        .waivers
        .push(crate::support::waiver(consumer, requirement));
    vec![Fault::CaseAndWaiver {
        consumer,
        requirement,
    }]
}

/// Add a requirement the case's observation kind does not permit.
fn unpermitted_requirement(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.first_mut() else {
        return Vec::new();
    };
    let kind = case.observation.kind;
    let permitted = kind.permitted_requirements();
    let Some(requirement) = Requirement::ALL
        .into_iter()
        .find(|req| !permitted.contains(req))
    else {
        return Vec::new();
    };
    case.requirements.push(requirement);
    vec![Fault::RequirementNotPermitted {
        case_id: case.id.clone(),
        requirement,
        kind,
    }]
}

/// Blank the gap statement of the first gap case.
fn blank_gap(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built
        .manifest
        .cases
        .iter_mut()
        .find(|case| case.relation == Relation::GapAddressedByKumadori)
    else {
        return Vec::new();
    };
    case.gap = Some(String::new());
    vec![Fault::MissingGap {
        case_id: case.id.clone(),
    }]
}

/// Add a gap statement to a case that is not a gap case.
fn extra_gap(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built
        .manifest
        .cases
        .iter_mut()
        .find(|case| case.relation != Relation::GapAddressedByKumadori)
    else {
        return Vec::new();
    };
    case.gap = Some("This case is not a gap case.".to_owned());
    vec![Fault::UnexpectedGap {
        case_id: case.id.clone(),
    }]
}

/// Turn the netsuke R1 case into a divergence with no second citation.
fn missing_contract_citation(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.first_mut() else {
        return Vec::new();
    };
    case.relation = Relation::DivergesFromCitedContract;
    case.contract_citation = None;
    vec![Fault::MissingContractCitation {
        case_id: case.id.clone(),
    }]
}

/// Turn the netsuke R1 case into a divergence with a code second citation.
fn contract_citation_not_document(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.first_mut() else {
        return Vec::new();
    };
    case.relation = Relation::DivergesFromCitedContract;
    case.contract_citation = Some(code_citation("src/lib.rs", 1, 2));
    vec![Fault::ContractCitationNotDocument {
        case_id: case.id.clone(),
    }]
}

/// Give a tracker baseline a code citation: tracker plus code is unlisted.
fn unlisted_pairing(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built
        .manifest
        .cases
        .iter_mut()
        .find(|case| case.baseline == "netsuke-tracker-1104")
    else {
        return Vec::new();
    };
    case.citation = code_citation("src/lib.rs", 1, 2);
    vec![Fault::UnlistedCitationPairing {
        case_id: case.id.clone(),
    }]
}

/// Add a second copy of the first waiver (the manifest needs a waiver first).
fn duplicate_waiver(built: &mut Built) -> Vec<Fault> {
    let Some(existing) = built.manifest.waivers.first().cloned() else {
        return Vec::new();
    };
    let consumer = existing.consumer;
    let requirement = existing.requirement;
    built.manifest.waivers.push(existing);
    vec![Fault::DuplicateWaiver {
        consumer,
        requirement,
    }]
}

/// Declare the first case's input one byte longer than the file.
fn input_integrity_fault(built: &mut Built) -> Vec<Fault> {
    let Some(case) = built.manifest.cases.first_mut() else {
        return Vec::new();
    };
    case.input.length += 1;
    vec![Fault::InputLengthMismatch {
        case_id: case.id.clone(),
        file: case.input.file.clone(),
    }]
}

/// Replace the first baseline's pin with a short value.
fn invalid_pin(built: &mut Built) -> Vec<Fault> {
    let Some(baseline) = built.manifest.baselines.first_mut() else {
        return Vec::new();
    };
    baseline.pin = Some("short".to_owned());
    vec![Fault::InvalidBaselinePin {
        baseline: baseline.id.clone(),
    }]
}
