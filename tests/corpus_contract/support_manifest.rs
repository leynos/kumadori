//! The admissible manifest builder: one manifest that validates by
//! construction, from which tests derive every faulty shape.
//!
//! `admissible` registers the standard baselines and owners, one counting
//! case for every consumer and requirement, and a matching input listing. It
//! is the L-1 non-vacuity witness: the preconditions are satisfiable.

use crate::{
    model::{Consumer, Requirement},
    records::{InputListing, Manifest},
    support::{standard_baselines, standard_case, standard_owners, waiver},
};

/// An admissible manifest together with its in-memory input listing.
#[derive(Clone)]
pub(crate) struct Built {
    /// The manifest.
    pub(crate) manifest: Manifest,
    /// The inputs its cases reference.
    pub(crate) inputs: InputListing,
}

/// Build the admissible manifest: one case per consumer and requirement, plus
/// the standard baselines and owners.
pub(crate) fn admissible() -> Built { build_excluding(&[]) }

/// Build an admissible manifest with no Diapason R6 case and a waiver for
/// Diapason R6 instead, so a waiver-covered requirement is exercised.
pub(crate) fn admissible_with_diapason_r6_waiver() -> Built {
    let mut built = build_excluding(&[(Consumer::Diapason, Requirement::R6)]);
    built
        .manifest
        .waivers
        .push(waiver(Consumer::Diapason, Requirement::R6));
    built
}

/// Build a manifest like `admissible`, omitting the listed consumer and
/// requirement pairs.
fn build_excluding(excluded: &[(Consumer, Requirement)]) -> Built {
    let mut inputs = InputListing::new();
    let mut cases = Vec::new();
    for consumer in Consumer::ALL {
        for requirement in Requirement::ALL {
            if excluded.contains(&(consumer, requirement)) {
                continue;
            }
            let id = format!("{}-{}", consumer.as_str(), requirement.as_str());
            cases.push(standard_case(&mut inputs, &id, consumer, requirement));
        }
    }
    let manifest = Manifest {
        baselines: standard_baselines(),
        owners: standard_owners(),
        cases,
        waivers: Vec::new(),
    };
    Built { manifest, inputs }
}
