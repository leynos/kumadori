//! Check the process contract consumed by measure.py on Linux.
#![cfg(target_os = "linux")]

use std::process::Command;

#[rstest::rstest]
#[case("validate", "rogue", "Rogue")]
#[case("lookup", "std", "Standard")]
#[case("parse", "std", "Standard")]
#[case("build", "std", "Standard")]
#[case("total", "compat", "Compat")]
fn measurement_row(
    #[case] phase: &str,
    #[case] backend: &str,
    #[case] selected: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new(env!("CARGO_BIN_EXE_coordinate-spike"))
        .args(["short", phase, backend, "sparse"])
        .output()?;
    assert!(output.status.success(), "measurement failed: {output:?}");
    let row = std::str::from_utf8(&output.stdout)?;
    let fields = row.trim().split(',').collect::<Vec<_>>();
    let start = if phase == "lookup" { 5 } else { 4 };
    assert_eq!(
        fields.len(),
        start + 3,
        "expected one measurement row: {row}"
    );
    assert_eq!(
        fields[2].parse::<usize>()?,
        include_bytes!("../diapason-r1-redirection.txt").len(),
        "wrong fixture size"
    );
    assert_eq!(fields[0], selected, "wrong backend for {backend}");
    assert_eq!(fields[1], "Sparse", "expected sparse checkpoints");
    assert_eq!(fields[3], phase, "wrong operation for {phase}");
    if phase == "lookup" {
        // The short fixture has fewer than 64 scalars, hence one origin point.
        assert_eq!(
            fields[4].parse::<usize>()?,
            3 * size_of::<usize>(),
            "expected one retained triple"
        );
    }
    for field in &fields[start..] {
        let value = field.parse::<f64>()?;
        assert!(
            value.is_finite() && value >= 0.0,
            "invalid measurement {field}"
        );
    }
    Ok(())
}

#[test]
fn invalid_backend() -> std::io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_coordinate-spike"))
        .args(["short", "validate", "missing", "sparse"])
        .output()?;
    assert!(!output.status.success(), "accepted an unknown backend");
    assert!(
        output.stdout.is_empty(),
        "unexpected measurement: {output:?}"
    );
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("unknown backend"),
        "missing diagnostic: {output:?}"
    );
    Ok(())
}

#[test]
fn native_count() -> std::io::Result<()> {
    let output = Command::new(env!("CARGO_BIN_EXE_coordinate-spike"))
        .arg("native")
        .output()?;
    assert!(output.status.success(), "native probe failed: {output:?}");
    assert_eq!(output.stdout, b"4\n", "expected both native pairs");
    Ok(())
}
