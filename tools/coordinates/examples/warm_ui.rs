//! Warm the offline target for tests/ui/units.rs before the timed suite.
fn main() { trybuild::TestCases::new().compile_fail("tests/ui/units.rs"); }
