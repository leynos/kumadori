//! Populate the offline trybuild target before timing the coordinate tests.
fn main() { trybuild::TestCases::new().compile_fail("tests/ui/units.rs"); }
