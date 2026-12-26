//! Check the process contract consumed by measure.py on Linux.
#![cfg(target_os = "linux")]

use std::process::Command;

#[test]
fn validation_row() -> Result<(), Box<dyn std::error::Error>> {
    let output = Command::new(env!("CARGO_BIN_EXE_coordinate-spike"))
        .args(["short", "validate", "std", "sparse"])
        .output()?;
    assert!(output.status.success(), "validation failed: {output:?}");
    let row = std::str::from_utf8(&output.stdout)?;
    let fields = row.trim().split(',').collect::<Vec<_>>();
    assert_eq!(fields.len(), 4, "expected one measurement row: {row}");
    assert_eq!(
        fields[0].parse::<usize>()?,
        include_bytes!("../diapason-r1-redirection.txt").len(),
        "first column must give fixture bytes"
    );
    for field in &fields[1..] {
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
