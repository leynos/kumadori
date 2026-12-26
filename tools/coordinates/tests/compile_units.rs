//! Pin the coordinate field and lookup types against accidental interchange.
#[test]
fn rejects_mixed_units() { trybuild::TestCases::new().compile_fail("tests/ui/units.rs"); }
