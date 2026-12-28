//! Input file integrity (`INV-5`): every case input exists, is referenced once,
//! has the declared length, decodes, and matches its declared shape.
//!
//! `check_input_integrity` reports missing, duplicated, and orphan files, a
//! length mismatch, encoding faults, and invalid UTF-8; `parse_invocation`
//! decodes a structured invocation into its argument vectors and reports each
//! argument fault. `validate` in `validate.rs` composes this check under
//! `CheckKind::InputIntegrity`.

use std::collections::BTreeMap;

use crate::{
    faults::Fault,
    records::{CaseRecord, InputListing, InputSpec, Manifest},
};

/// `INV-5`: inputs exist, are referenced once, have the declared length,
/// decode, and match their declared shape.
pub(crate) fn check_input_integrity(manifest: &Manifest, inputs: &InputListing) -> Vec<Fault> {
    let references = count_references(manifest);
    let mut faults = Vec::new();
    for case in &manifest.cases {
        faults.extend(case_input_faults(case, inputs, &references));
    }
    faults.extend(orphan_faults(inputs, &references));
    faults
}

/// The input faults for one case's declaration against the listing.
fn case_input_faults(
    case: &CaseRecord,
    inputs: &InputListing,
    references: &BTreeMap<&str, usize>,
) -> Vec<Fault> {
    let file = case.input.file.as_str();
    let mut faults = Vec::new();
    match inputs.get(file) {
        None => faults.push(Fault::MissingInputFile {
            case_id: case.id.clone(),
            file: file.to_owned(),
        }),
        Some(bytes) => faults.extend(check_input_bytes(case, bytes)),
    }
    if references.get(file).copied().unwrap_or(0) > 1 {
        faults.push(Fault::DuplicateInputReference {
            case_id: case.id.clone(),
            file: file.to_owned(),
        });
    }
    faults
}

/// The listing entries no case references.
fn orphan_faults(inputs: &InputListing, references: &BTreeMap<&str, usize>) -> Vec<Fault> {
    inputs
        .keys()
        .filter(|file| !references.contains_key(file.as_str()))
        .map(|file| Fault::OrphanInputFile { file: file.clone() })
        .collect()
}

/// Count how many cases reference each input file. Counting first makes the
/// duplicate-reference fault independent of case order.
fn count_references(manifest: &Manifest) -> BTreeMap<&str, usize> {
    let mut references: BTreeMap<&str, usize> = BTreeMap::new();
    for case in &manifest.cases {
        *references.entry(case.input.file.as_str()).or_default() += 1;
    }
    references
}

/// One input file's length, encoding, and shape against its case.
fn check_input_bytes(case: &CaseRecord, bytes: &[u8]) -> Vec<Fault> {
    let spec = &case.input;
    let file = spec.file.clone();
    let mut faults = Vec::new();
    if bytes.len() != spec.length {
        faults.push(Fault::InputLengthMismatch {
            case_id: case.id.clone(),
            file: file.clone(),
        });
    }
    match spec.kind {
        crate::model::InputKind::ShellSource => {
            faults.extend(check_shell_source(case, spec, bytes));
        }
        crate::model::InputKind::StructuredInvocation => {
            faults.extend(check_structured_invocation(case, spec, bytes));
        }
    }
    faults
}

/// A shell-source input declares UTF-8 and decodes as UTF-8.
fn check_shell_source(case: &CaseRecord, spec: &InputSpec, bytes: &[u8]) -> Vec<Fault> {
    let file = spec.file.clone();
    let mut faults = Vec::new();
    match spec.encoding.as_deref() {
        None => faults.push(Fault::MissingInputEncoding {
            case_id: case.id.clone(),
            file: file.clone(),
        }),
        Some(encoding) if encoding != "utf-8" => faults.push(Fault::UnsupportedInputEncoding {
            case_id: case.id.clone(),
            file: file.clone(),
        }),
        Some(_) => {}
    }
    if std::str::from_utf8(bytes).is_err() {
        faults.push(Fault::InvalidUtf8Input {
            case_id: case.id.clone(),
            file,
        });
    }
    faults
}

/// A structured invocation decodes to exactly `argument_count` arguments,
/// each tagged with an encoding, with non-UTF-8 arguments stored as hex.
fn check_structured_invocation(case: &CaseRecord, spec: &InputSpec, bytes: &[u8]) -> Vec<Fault> {
    let file = spec.file.clone();
    let Some(text) = std::str::from_utf8(bytes).ok() else {
        return vec![Fault::InvalidUtf8Input {
            case_id: case.id.clone(),
            file,
        }];
    };
    let arguments = match parse_invocation(text) {
        Ok(arguments) => arguments,
        Err(InvocationFault::Malformed) => {
            return vec![Fault::MalformedInvocation {
                case_id: case.id.clone(),
                file,
            }];
        }
        Err(InvocationFault::MissingEncoding) => {
            return vec![Fault::MissingArgumentEncoding {
                case_id: case.id.clone(),
                file,
            }];
        }
        Err(InvocationFault::UnsupportedEncoding) => {
            return vec![Fault::UnsupportedArgumentEncoding {
                case_id: case.id.clone(),
                file,
            }];
        }
        Err(InvocationFault::UndecodableHex) => {
            return vec![Fault::UndecodableHexArgument {
                case_id: case.id.clone(),
                file,
            }];
        }
    };
    if spec.argument_count != Some(arguments.len()) {
        return vec![Fault::ArgumentCountMismatch {
            case_id: case.id.clone(),
            file,
        }];
    }
    Vec::new()
}

/// A fault while decoding the structured-invocation file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum InvocationFault {
    /// The file is not the expected TOML array of argument tables.
    Malformed,
    /// An argument has no encoding tag.
    MissingEncoding,
    /// An argument declares an encoding tag other than `utf-8` or `hex`.
    UnsupportedEncoding,
    /// A hexadecimal value does not decode or is not even-length hex.
    UndecodableHex,
}

/// Decode the argument-vector file into raw argument bytes.
pub(crate) fn parse_invocation(text: &str) -> Result<Vec<Vec<u8>>, InvocationFault> {
    let value: toml::Value = toml::from_str(text).map_err(|_| InvocationFault::Malformed)?;
    let array = value
        .get("argument")
        .and_then(toml::Value::as_array)
        .ok_or(InvocationFault::Malformed)?;
    array.iter().map(decode_argument).collect()
}

/// One argument table: `encoding` is `utf-8` or `hex`, `value` is a string.
fn decode_argument(value: &toml::Value) -> Result<Vec<u8>, InvocationFault> {
    let table = value.as_table().ok_or(InvocationFault::Malformed)?;
    let encoding = table
        .get("encoding")
        .and_then(toml::Value::as_str)
        .ok_or(InvocationFault::MissingEncoding)?;
    let raw = table
        .get("value")
        .and_then(toml::Value::as_str)
        .ok_or(InvocationFault::Malformed)?;
    match encoding {
        "utf-8" => Ok(raw.as_bytes().to_vec()),
        "hex" => decode_hex(raw),
        _ => Err(InvocationFault::UnsupportedEncoding),
    }
}

/// Decode an even-length lowercase or uppercase hexadecimal string.
fn decode_hex(value: &str) -> Result<Vec<u8>, InvocationFault> {
    if !value.len().is_multiple_of(2) {
        return Err(InvocationFault::UndecodableHex);
    }
    value
        .as_bytes()
        .chunks(2)
        .map(|pair| {
            let high = hex_digit(pair.first().copied())?;
            let low = hex_digit(pair.get(1).copied())?;
            Ok((high << 4) | low)
        })
        .collect()
}

/// A single hexadecimal digit value.
fn hex_digit(byte: Option<u8>) -> Result<u8, InvocationFault> {
    match byte {
        Some(b @ b'0'..=b'9') => Ok(b - b'0'),
        Some(b @ b'a'..=b'f') => Ok(b - b'a' + 10),
        Some(b @ b'A'..=b'F') => Ok(b - b'A' + 10),
        _ => Err(InvocationFault::UndecodableHex),
    }
}
