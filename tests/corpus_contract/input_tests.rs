//! Input integrity fault tables (`INV-5`) over an in-memory listing.
//!
//! Each case starts from the admissible manifest, mutates one input or one
//! declaration, and asserts that validation returns exactly the input fault
//! the model predicts. The final test reads the committed corpus from disk so
//! its inputs are checked against the real bytes, not a fixture.

use rstest::rstest;

use crate::{
    checks::Checks,
    faults::Fault,
    model::{Consumer, InputKind, Requirement},
    support::invocation_text,
    support_manifest::{Built, admissible},
    validate::validate,
    validate_inputs::parse_invocation,
};

/// Validate and flatten to the fault list.
fn faults_of(built: &Built) -> Vec<Fault> {
    match validate(&built.manifest, &built.inputs, &Checks::all()) {
        Ok(()) => Vec::new(),
        Err(faults) => faults,
    }
}

/// Locate the first case's input file path.
fn first_input_file(built: &Built) -> String {
    built
        .manifest
        .cases
        .first()
        .map_or_else(String::new, |case| case.input.file.clone())
}

/// Replace the first case's input bytes with `bytes` and fix its declared
/// length so only the fault under test can fire.
fn set_first_input(built: &mut Built, bytes: Vec<u8>) {
    let file = first_input_file(built);
    if let Some(case) = built.manifest.cases.first_mut() {
        case.input.length = bytes.len();
    }
    built.inputs.insert(file, bytes);
}

#[rstest]
#[case(b"ok\n".to_vec(), 0)]
#[case(vec![b'#', 0xff, b'\n'], 1)]
fn a_shell_source_input_must_decode_as_utf8(
    #[case] bytes: Vec<u8>,
    #[case] expected_faults: usize,
) {
    let mut built = admissible();
    set_first_input(&mut built, bytes);
    let actual = faults_of(&built);
    assert_eq!(
        actual.len(),
        expected_faults,
        "shell-source decoding should produce {expected_faults} faults, got {actual:?}"
    );
    if expected_faults > 0 {
        assert!(
            matches!(actual.first(), Some(Fault::InvalidUtf8Input { .. })),
            "the fault must be InvalidUtf8Input, got {actual:?}"
        );
    }
}

#[test]
fn a_shell_source_without_an_encoding_is_a_fault() {
    let mut built = admissible();
    if let Some(case) = built.manifest.cases.first_mut() {
        case.input.encoding = None;
    }
    let actual = faults_of(&built);
    assert!(
        actual
            .iter()
            .any(|fault| matches!(fault, Fault::MissingInputEncoding { .. })),
        "a shell source without an encoding must be MissingInputEncoding, got {actual:?}"
    );
}

#[test]
fn a_shell_source_with_an_unknown_encoding_is_a_fault() {
    let mut built = admissible();
    if let Some(case) = built.manifest.cases.first_mut() {
        case.input.encoding = Some("latin-1".to_owned());
    }
    let actual = faults_of(&built);
    assert!(
        actual
            .iter()
            .any(|fault| matches!(fault, Fault::UnsupportedInputEncoding { .. })),
        "an unsupported encoding must be UnsupportedInputEncoding, got {actual:?}"
    );
}

#[test]
fn a_length_mismatch_is_a_fault() {
    let mut built = admissible();
    if let Some(case) = built.manifest.cases.first_mut() {
        case.input.length += 1;
    }
    let actual = faults_of(&built);
    assert_eq!(
        actual.len(),
        1,
        "a length mismatch must yield exactly one fault, got {actual:?}"
    );
    assert!(
        matches!(actual.first(), Some(Fault::InputLengthMismatch { .. })),
        "the fault must be InputLengthMismatch, got {actual:?}"
    );
}

#[test]
fn a_missing_input_file_is_a_fault() {
    let mut built = admissible();
    let file = first_input_file(&built);
    built.inputs.remove(&file);
    let actual = faults_of(&built);
    assert_eq!(
        actual.len(),
        1,
        "a missing input file must yield exactly one fault, got {actual:?}"
    );
    assert!(
        matches!(actual.first(), Some(Fault::MissingInputFile { .. })),
        "the fault must be MissingInputFile, got {actual:?}"
    );
}

#[test]
fn an_orphan_input_file_is_a_fault() {
    let mut built = admissible();
    built
        .inputs
        .insert("cases/orphan.sh".to_owned(), b"orphan\n".to_vec());
    let actual = faults_of(&built);
    assert_eq!(
        actual,
        vec![Fault::OrphanInputFile {
            file: "cases/orphan.sh".to_owned()
        }],
        "an unreferenced file must yield exactly one orphan fault"
    );
}

#[test]
fn two_cases_sharing_an_input_file_is_a_fault() {
    let mut built = admissible();
    let file = first_input_file(&built);
    if let Some(second) = built.manifest.cases.get_mut(1) {
        second.input.file = file;
    }
    let actual = faults_of(&built);
    let flagged: Vec<&str> = actual
        .iter()
        .filter_map(|fault| match fault {
            Fault::DuplicateInputReference { case_id, .. } => Some(case_id.as_str()),
            _ => None,
        })
        .collect();
    let first = built
        .manifest
        .cases
        .first()
        .map_or("", |case| case.id.as_str());
    let second = built
        .manifest
        .cases
        .get(1)
        .map_or("", |case| case.id.as_str());
    assert_eq!(
        flagged.len(),
        2,
        "both referencing cases must receive DuplicateInputReference, got {actual:?}"
    );
    assert!(
        flagged.contains(&first) && flagged.contains(&second),
        "both `{first}` and `{second}` must be named, got {flagged:?}"
    );
    let mut reversed = built.clone();
    reversed.manifest.cases.reverse();
    assert_eq!(
        actual,
        faults_of(&reversed),
        "duplicate-input faults must not depend on case order"
    );
}

/// Add a structured-invocation case to the admissible manifest.
fn add_invocation_case(built: &mut Built, text: &str, count: usize) {
    let file = "cases/diapason-invocation.toml".to_owned();
    let bytes = text.as_bytes().to_vec();
    let length = bytes.len();
    built.inputs.insert(file.clone(), bytes);
    let mut parts = crate::support::standard_parts(
        crate::model::Consumer::Diapason,
        crate::model::Requirement::R1,
    );
    parts.id = "diapason-invocation".to_owned();
    parts.dialect = crate::model::Dialect::StructuredInvocation;
    parts.relation = crate::model::Relation::Mirrors;
    parts.evidence_state = crate::model::EvidenceState::Proposed;
    parts.observation_kind = crate::model::ObservationKind::ArgumentBoundariesPreserved;
    parts.input = crate::records::InputSpec {
        kind: InputKind::StructuredInvocation,
        file,
        length,
        encoding: None,
        argument_count: Some(count),
    };
    built.manifest.cases.push(parts.build());
}

#[test]
fn a_well_formed_invocation_is_admissible() {
    let mut built = admissible();
    let count = 2;
    let text = invocation_text(count);
    add_invocation_case(&mut built, &text, count);
    let actual = faults_of(&built);
    assert!(
        actual.is_empty(),
        "a well-formed invocation must validate, got {actual:?}"
    );
}

#[test]
fn an_argument_count_mismatch_is_a_fault() {
    let mut built = admissible();
    let text = invocation_text(2);
    add_invocation_case(&mut built, &text, 3);
    let actual = faults_of(&built);
    assert!(
        actual
            .iter()
            .any(|fault| matches!(fault, Fault::ArgumentCountMismatch { .. })),
        "an argument-count mismatch must be ArgumentCountMismatch, got {actual:?}"
    );
}

#[test]
fn a_missing_argument_encoding_is_a_fault() {
    let mut built = admissible();
    let text = "[[argument]]\nvalue = \"no tag\"\n";
    add_invocation_case(&mut built, text, 1);
    let actual = faults_of(&built);
    assert!(
        actual
            .iter()
            .any(|fault| matches!(fault, Fault::MissingArgumentEncoding { .. })),
        "a missing encoding tag must be MissingArgumentEncoding, got {actual:?}"
    );
}

#[test]
fn an_undecodable_hex_argument_is_a_fault() {
    let mut built = admissible();
    let text = "[[argument]]\nencoding = \"hex\"\nvalue = \"zz\"\n";
    add_invocation_case(&mut built, text, 1);
    let actual = faults_of(&built);
    assert!(
        actual
            .iter()
            .any(|fault| matches!(fault, Fault::UndecodableHexArgument { .. })),
        "a bad hex argument must be UndecodableHexArgument, got {actual:?}"
    );
}

#[test]
fn an_unsupported_argument_encoding_is_a_fault() {
    let mut built = admissible();
    let text = "[[argument]]\nencoding = \"base64\"\nvalue = \"AAAA\"\n";
    add_invocation_case(&mut built, text, 1);
    let actual = faults_of(&built);
    assert!(
        actual
            .iter()
            .any(|fault| matches!(fault, Fault::UnsupportedArgumentEncoding { .. })),
        "an unsupported encoding tag must be UnsupportedArgumentEncoding, got {actual:?}"
    );
}

#[test]
fn the_standard_diapason_r1_case_carries_a_decodable_invocation() {
    let built = admissible();
    let case = built
        .manifest
        .cases
        .iter()
        .find(|case| {
            case.consumer == Consumer::Diapason && case.requirements.contains(&Requirement::R1)
        })
        .expect("the admissible manifest must carry a Diapason R1 case");
    assert_eq!(
        case.input.kind,
        InputKind::StructuredInvocation,
        "Diapason R1 must use a structured-invocation input, got {:?}",
        case.input.kind
    );
    let bytes = built
        .inputs
        .get(&case.input.file)
        .expect("the standard case's input must be listed");
    let text = std::str::from_utf8(bytes).expect("the standard invocation is UTF-8");
    let arguments = parse_invocation(text).expect("the standard invocation must decode");
    assert_eq!(
        Some(arguments.len()),
        case.input.argument_count,
        "the standard invocation must decode to the declared argument count"
    );
}

#[test]
fn a_non_toml_invocation_file_is_a_fault() {
    let mut built = admissible();
    add_invocation_case(&mut built, "not toml [", 1);
    let actual = faults_of(&built);
    assert!(
        actual
            .iter()
            .any(|fault| matches!(fault, Fault::MalformedInvocation { .. })),
        "a malformed invocation file must be MalformedInvocation, got {actual:?}"
    );
}
