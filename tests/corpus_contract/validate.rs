//! Validation of a loaded manifest against the model's invariants.
//!
//! `validate` is a total function from a manifest and the in-memory input
//! listing to either `Ok(())` or a non-empty list of typed faults sorted by
//! case identifier and then fault class. Each invariant has its own module
//! and small function, composed here, so a fault names the invariant that
//! produced it and the ablation table can disable one check at a time.

use crate::{
    checks::{CheckKind, Checks},
    faults::Fault,
    records::{InputListing, Manifest},
    validate_baseline::check_baseline_resolution,
    validate_completeness::check_case_completeness,
    validate_coverage::check_coverage,
    validate_inputs::check_input_integrity,
    validate_register::check_register_wellformedness,
    validate_state::check_state_rule,
};

/// Validate `manifest` against `inputs`, running only the checks `checks`
/// selects.
pub(crate) fn validate(
    manifest: &Manifest,
    inputs: &InputListing,
    checks: &Checks,
) -> Result<(), Vec<Fault>> {
    let mut faults = Vec::new();
    if checks.is_enabled(CheckKind::Completeness) {
        faults.extend(check_case_completeness(manifest));
    }
    if checks.is_enabled(CheckKind::BaselineResolution) {
        faults.extend(check_baseline_resolution(manifest));
    }
    if checks.is_enabled(CheckKind::StateRule) {
        faults.extend(check_state_rule(manifest));
    }
    if checks.is_enabled(CheckKind::Coverage) {
        faults.extend(check_coverage(manifest));
    }
    if checks.is_enabled(CheckKind::RegisterWellformedness) {
        faults.extend(check_register_wellformedness(manifest));
    }
    if checks.is_enabled(CheckKind::InputIntegrity) {
        faults.extend(check_input_integrity(manifest, inputs));
    }
    sort_faults(&mut faults);
    if faults.is_empty() {
        Ok(())
    } else {
        Err(faults)
    }
}

/// Sort faults by content only, so permutation cannot change the result.
pub(crate) fn sort_faults(faults: &mut [Fault]) { faults.sort_by_key(Fault::sort_key); }

/// A required string is present and not only whitespace.
pub(crate) fn is_present(value: &str) -> bool { !value.trim().is_empty() }
