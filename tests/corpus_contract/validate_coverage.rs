//! Coverage of every consumer and requirement by a counting case or one waiver (`INV-1`).

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    faults::Fault,
    model::{Consumer, Relation, Requirement},
    records::{CaseRecord, Manifest},
};

/// `INV-1`: every consumer and requirement has either a counting case or
/// exactly one waiver, never both.
pub(crate) fn check_coverage(manifest: &Manifest) -> Vec<Fault> {
    let mut counts: BTreeMap<(Consumer, Requirement), usize> = BTreeMap::new();
    let mut covered: BTreeSet<(Consumer, Requirement)> = BTreeSet::new();
    for case in &manifest.cases {
        if is_counting_case(case) {
            for req in &case.requirements {
                covered.insert((case.consumer, *req));
            }
        }
    }
    for waiver in &manifest.waivers {
        *counts
            .entry((waiver.consumer, waiver.requirement))
            .or_default() += 1;
    }
    let mut faults = Vec::new();
    for consumer in Consumer::ALL {
        for requirement in Requirement::ALL {
            let key = (consumer, requirement);
            let waivers = counts.get(&key).copied().unwrap_or(0);
            faults.extend(coverage_faults(
                consumer,
                requirement,
                covered.contains(&key),
                waivers,
            ));
        }
    }
    faults
}

/// A case counts towards coverage when its dialect is in the initial profile
/// and its relation is not a consumer-owned surface.
fn is_counting_case(case: &CaseRecord) -> bool {
    case.dialect.is_initial_profile() && case.relation != Relation::ConsumerOwnedSurface
}

/// Classify one consumer-requirement pair from its case coverage and waiver
/// count.
fn coverage_faults(
    consumer: Consumer,
    requirement: Requirement,
    is_covered: bool,
    waivers: usize,
) -> Vec<Fault> {
    match (is_covered, waivers) {
        (false, 0) => vec![Fault::UncoveredRequirement {
            consumer,
            requirement,
        }],
        (true, 0) | (false, 1) => Vec::new(),
        (true, _) => vec![Fault::CaseAndWaiver {
            consumer,
            requirement,
        }],
        (false, _) => vec![Fault::DuplicateWaiver {
            consumer,
            requirement,
        }],
    }
}
