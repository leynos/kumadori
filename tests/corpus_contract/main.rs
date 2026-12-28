//! The conformance corpus contract integration test target.
//!
//! This target owns the validator for `tests/corpus/`, the shared conformance
//! corpus for Kumadori's two first consumers. It is test-support code, not
//! library API: the modules are private to this target, and a second target
//! that needs the loader triggers promotion under the `AGENTS.md` abstraction
//! policy instead of a copy.

mod behaviour;
mod checks;
mod corpus_preconditions;
mod corpus_tests;
mod document_tests;
mod fault_class;
mod faults;
mod input_tests;
mod load;
mod load_redaction_tests;
mod load_tests;
mod load_vocabulary;
mod model;
mod mutation_property;
mod range_property;
mod records;
mod render;
mod support;
mod support_case_change;
mod support_input;
mod support_manifest;
mod support_mutation;
mod support_scenarios;
mod support_shape;
mod test_paths;
mod validate;
mod validate_baseline;
mod validate_completeness;
mod validate_coverage;
mod validate_inputs;
mod validate_register;
mod validate_state;
mod validate_tests;
