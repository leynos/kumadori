//! Baseline resolution (`INV-3`).

use std::collections::BTreeMap;

use crate::{faults::Fault, records::Manifest};

/// `INV-3`: every case's baseline exists and belongs to the case's consumer.
pub(crate) fn check_baseline_resolution(manifest: &Manifest) -> Vec<Fault> {
    let baselines: BTreeMap<&str, &crate::records::Baseline> = manifest
        .baselines
        .iter()
        .map(|baseline| (baseline.id.as_str(), baseline))
        .collect();
    let mut faults = Vec::new();
    for case in &manifest.cases {
        match baselines.get(case.baseline.as_str()) {
            None => faults.push(Fault::UnknownBaseline {
                case_id: case.id.clone(),
                baseline: case.baseline.clone(),
            }),
            Some(baseline) if baseline.consumer != case.consumer => {
                faults.push(Fault::BaselineConsumerMismatch {
                    case_id: case.id.clone(),
                    baseline: case.baseline.clone(),
                });
            }
            Some(_) => {}
        }
    }
    faults
}
