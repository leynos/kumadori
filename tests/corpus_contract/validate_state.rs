//! The evidence-state rule, divergence citations, and gap statements (`INV-4`).
//!
//! `check_state_rule` derives the state Table 3 assigns to each case's baseline
//! kind and citation class, reporting an unlisted pairing
//! (`UnlistedCitationPairing`) or a declared state that differs
//! (`StateMismatch`); a divergence must carry a second document citation, and
//! only a gap case may carry a gap statement. `validate` in `validate.rs`
//! composes this check under `CheckKind::StateRule`; `is_present` is shared
//! from `validate.rs`.

use std::collections::BTreeMap;

use crate::{
    faults::Fault,
    model::{BaselineKind, CitationClass, EvidenceState, Relation},
    records::{CaseRecord, Manifest},
    validate::is_present,
};

/// `INV-4`: the declared state matches the rule, divergences carry a second
/// document citation, and only gap cases carry a gap statement.
pub(crate) fn check_state_rule(manifest: &Manifest) -> Vec<Fault> {
    let kinds: BTreeMap<&str, BaselineKind> = manifest
        .baselines
        .iter()
        .map(|baseline| (baseline.id.as_str(), baseline.kind))
        .collect();
    let mut faults = Vec::new();
    for case in &manifest.cases {
        faults.extend(check_state_derivation(case, &kinds));
        faults.extend(check_divergence_citation(case));
        faults.extend(check_gap_statement(case));
    }
    faults
}

/// The derived state must exist and equal the declared state.
fn check_state_derivation(case: &CaseRecord, kinds: &BTreeMap<&str, BaselineKind>) -> Vec<Fault> {
    let Some(kind) = kinds.get(case.baseline.as_str()) else {
        return Vec::new();
    };
    let class = case.citation.class;
    match EvidenceState::derive(*kind, class) {
        None => vec![Fault::UnlistedCitationPairing {
            case_id: case.id.clone(),
        }],
        Some(derived) if derived != case.evidence_state => vec![Fault::StateMismatch {
            case_id: case.id.clone(),
            declared: case.evidence_state,
            derived,
        }],
        Some(_) => Vec::new(),
    }
}

/// A divergence carries a second citation whose class is `document`.
fn check_divergence_citation(case: &CaseRecord) -> Vec<Fault> {
    if case.relation != Relation::DivergesFromCitedContract {
        return Vec::new();
    }
    match &case.contract_citation {
        None => vec![Fault::MissingContractCitation {
            case_id: case.id.clone(),
        }],
        Some(citation) if citation.class != CitationClass::Document => {
            vec![Fault::ContractCitationNotDocument {
                case_id: case.id.clone(),
            }]
        }
        Some(_) => Vec::new(),
    }
}

/// Only a gap-addressed case carries a non-empty gap statement.
fn check_gap_statement(case: &CaseRecord) -> Vec<Fault> {
    let is_gap = case.relation == Relation::GapAddressedByKumadori;
    let has_text = case.gap.as_deref().is_some_and(is_present);
    match (is_gap, case.gap.as_deref(), has_text) {
        (true, _, false) => vec![Fault::MissingGap {
            case_id: case.id.clone(),
        }],
        (false, Some(_), _) => vec![Fault::UnexpectedGap {
            case_id: case.id.clone(),
        }],
        _ => Vec::new(),
    }
}
