//! Baseline resolution (`INV-3`): every case names a registered baseline of its
//! own consumer.
//!
//! `check_baseline_resolution` looks each case's `baseline` up in the register
//! and reports an unknown identifier (`UnknownBaseline`) or a baseline that
//! belongs to the other consumer (`BaselineConsumerMismatch`). `validate` in
//! `validate.rs` composes this check under `CheckKind::BaselineResolution`; the
//! identifier format and the register's own shape belong to `validate_register`.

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
