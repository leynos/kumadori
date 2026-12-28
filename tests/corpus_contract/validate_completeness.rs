//! Case completeness and requirement permission checks (`INV-2`).
//!
//! A case is complete when its identifier, observation statement, case owner,
//! and behaviour owner are non-blank, both owners are registered on the side
//! their role implies, the identifier is unique, and every requirement is
//! permitted for the observation kind by Table 4.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    faults::{CaseField, Fault},
    model::{OwnerRole, OwnerSide},
    records::{CaseRecord, Manifest},
    validate::is_present,
    validate_register::expected_side,
};

/// `INV-2`: required fields are non-empty, owners are registered, identifiers
/// are unique, and requirements are permitted for the observation kind.
pub(crate) fn check_case_completeness(manifest: &Manifest) -> Vec<Fault> {
    let owners: BTreeMap<&str, OwnerSide> = manifest
        .owners
        .iter()
        .map(|owner| (owner.id.as_str(), owner.side))
        .collect();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut faults = Vec::new();
    for case in &manifest.cases {
        faults.extend(check_required_fields(case));
        if !seen.insert(case.id.as_str()) {
            faults.push(Fault::DuplicateCaseId {
                case_id: case.id.clone(),
            });
        }
        faults.extend(check_case_owners(case, &owners));
        faults.extend(check_requirements(case));
    }
    faults
}

/// Blank required fields of a case.
fn check_required_fields(case: &CaseRecord) -> Vec<Fault> {
    let fields = [
        (CaseField::Id, &case.id),
        (CaseField::Statement, &case.observation.statement),
        (CaseField::CaseOwner, &case.case_owner),
        (CaseField::BehaviourOwner, &case.behaviour_owner),
    ];
    fields
        .into_iter()
        .filter(|(_, value)| !is_present(value))
        .map(|(field, _)| Fault::BlankCaseField {
            case_id: case.id.clone(),
            field,
        })
        .collect()
}

/// Both owners are registered and on the side their role implies.
fn check_case_owners(case: &CaseRecord, owners: &BTreeMap<&str, OwnerSide>) -> Vec<Fault> {
    let pairs = [
        (OwnerRole::Case, case.case_owner.as_str()),
        (OwnerRole::Behaviour, case.behaviour_owner.as_str()),
    ];
    let mut faults = Vec::new();
    for (role, owner) in pairs {
        if !is_present(owner) {
            continue;
        }
        match owners.get(owner) {
            None => faults.push(Fault::UnknownOwner {
                case_id: case.id.clone(),
                role,
                owner: owner.to_owned(),
            }),
            Some(side) if *side != expected_side(role) => {
                faults.push(Fault::OwnerSideMismatch {
                    case_id: case.id.clone(),
                    role,
                    owner: owner.to_owned(),
                });
            }
            Some(_) => {}
        }
    }
    faults
}

/// A case lists at least one requirement, each permitted by its observation.
fn check_requirements(case: &CaseRecord) -> Vec<Fault> {
    if case.requirements.is_empty() {
        return vec![Fault::EmptyRequirements {
            case_id: case.id.clone(),
        }];
    }
    let permitted = case.observation.kind.permitted_requirements();
    case.requirements
        .iter()
        .filter(|req| !permitted.contains(req))
        .map(|req| Fault::RequirementNotPermitted {
            case_id: case.id.clone(),
            requirement: *req,
            kind: case.observation.kind,
        })
        .collect()
}
