//! Redaction of load errors for unknown fields and enumeration values.
//!
//! `serde` names an unknown field's key and an unknown enumeration value in
//! its message. Either may hold a protected value, so the rendered `LoadError`
//! must withhold both. An unknown value names the closed vocabulary that
//! rejected it, which carries no document text; every vocabulary is exercised
//! against the real deserializer so a new variant cannot be misclassified.

use camino::Utf8Path;
use rstest::rstest;

use crate::{
    load::{LoadError, parse_manifest},
    load_tests::manifest_with_observation,
    load_vocabulary::Vocabulary,
};

/// A benign canary that must never appear in a rendered load error.
const CANARY: &str = "SYNTHETIC-CANARY-redaction-9c4e";

/// The manifest field whose value, or the observation kind, is set to `value`.
fn manifest_with(field: &str, value: &str) -> String {
    if field == "observation" {
        return manifest_with_observation(value);
    }
    let base = manifest_with_observation("source-bytes-preserved");
    let (from, to) = match field {
        "relation" => ("relation = \"mirrors\"", format!("relation = \"{value}\"")),
        "dialect" => ("dialect = \"posix\"", format!("dialect = \"{value}\"")),
        "evidence_state" => (
            "evidence_state = \"implemented\"",
            format!("evidence_state = \"{value}\""),
        ),
        "class" => ("class = \"code\"", format!("class = \"{value}\"")),
        "baseline_kind" => ("kind = \"default-branch\"", format!("kind = \"{value}\"")),
        "input_kind" => ("kind = \"shell-source\"", format!("kind = \"{value}\"")),
        "owner_side" => ("side = \"kumadori\"", format!("side = \"{value}\"")),
        "requirement" => (
            "requirements = [\"R1\"]",
            format!("requirements = [\"{value}\"]"),
        ),
        "consumer" => ("consumer = \"netsuke\"", format!("consumer = \"{value}\"")),
        other => panic!("unhandled manifest field {other}"),
    };
    base.replacen(from, &to, 1)
}

/// The manifest field name for each vocabulary.
const FIELD_FOR: &[(Vocabulary, &str)] = &[
    (Vocabulary::ObservationKind, "observation"),
    (Vocabulary::Relation, "relation"),
    (Vocabulary::Dialect, "dialect"),
    (Vocabulary::EvidenceState, "evidence_state"),
    (Vocabulary::CitationClass, "class"),
    (Vocabulary::BaselineKind, "baseline_kind"),
    (Vocabulary::InputKind, "input_kind"),
    (Vocabulary::OwnerSide, "owner_side"),
    (Vocabulary::Requirement, "requirement"),
    (Vocabulary::Consumer, "consumer"),
];

/// The manifest field name for `vocabulary`.
fn field_for(vocabulary: Vocabulary) -> &'static str {
    FIELD_FOR
        .iter()
        .find_map(|(candidate, field)| (*candidate == vocabulary).then_some(*field))
        .unwrap_or("observation")
}

#[rstest]
#[case(Vocabulary::ObservationKind, "allow")]
#[case(Vocabulary::ObservationKind, "deny")]
#[case(Vocabulary::ObservationKind, "expected `posix`")]
#[case(Vocabulary::Relation, "preserve")]
#[case(Vocabulary::Dialect, "zsh")]
#[case(Vocabulary::EvidenceState, "accepted")]
#[case(Vocabulary::CitationClass, "quote")]
#[case(Vocabulary::BaselineKind, "main")]
#[case(Vocabulary::InputKind, "inline")]
#[case(Vocabulary::OwnerSide, "host")]
#[case(Vocabulary::Requirement, "R9")]
#[case(Vocabulary::Consumer, "tri")]
fn an_unknown_value_classifies_without_echoing_it(
    #[case] expected: Vocabulary,
    #[case] value: &str,
) {
    let error = parse_manifest(
        &manifest_with(field_for(expected), value),
        Utf8Path::new("manifest.toml"),
    )
    .expect_err("the unlisted value must be rejected at load time");
    assert!(
        matches!(error, LoadError::UnknownValue { vocabulary, .. } if vocabulary == expected),
        "the error for `{value}` in `{}` must name the {expected} vocabulary, got {error:?}",
        field_for(expected)
    );
    let rendered = error.to_string();
    assert!(
        rendered.contains(expected.as_str()),
        "the rendered error must name the `{expected}` vocabulary: {rendered}"
    );
    assert!(
        !rendered.contains(value),
        "the rendered error must not echo the rejected value `{value}`: {rendered}"
    );
}

#[test]
fn an_unknown_value_with_a_canary_withholds_it() {
    let error = parse_manifest(
        &manifest_with("observation", CANARY),
        Utf8Path::new("manifest.toml"),
    )
    .expect_err("the canary value must be rejected at load time");
    let rendered = error.to_string();
    let debug = format!("{error:?}");
    assert!(
        matches!(
            error,
            LoadError::UnknownValue {
                vocabulary: Vocabulary::ObservationKind,
                ..
            }
        ),
        concat!(
            "the canary in an observation kind must classify as an unknown observation kind, ",
            "got {:?}"
        ),
        error
    );
    assert!(
        !rendered.contains(CANARY),
        "the rendered load error must withhold the canary: {rendered}"
    );
    assert!(
        !debug.contains(CANARY),
        "the debug form must withhold the canary: {debug}"
    );
}

#[test]
fn an_unknown_field_with_a_canary_withholds_it() {
    let text = manifest_with_observation("source-bytes-preserved").replacen(
        "dialect = \"posix\"",
        &format!("dialect = \"posix\"\n\"{CANARY}\" = true"),
        1,
    );
    let error = parse_manifest(&text, Utf8Path::new("manifest.toml"))
        .expect_err("the canary-named key must be rejected at load time");
    let rendered = error.to_string();
    let debug = format!("{error:?}");
    assert!(
        matches!(error, LoadError::UnknownField { .. }),
        "the canary-named key must be rejected as an unknown field, got {error:?}"
    );
    assert!(
        !rendered.contains(CANARY),
        "the rendered load error must withhold the canary key: {rendered}"
    );
    assert!(
        !debug.contains(CANARY),
        "the debug form must withhold the canary key: {debug}"
    );
}

#[test]
fn the_raw_toml_errors_do_contain_the_canary() {
    let value_text = manifest_with("observation", CANARY);
    let value_raw = toml::from_str::<crate::records::Manifest>(&value_text)
        .expect_err("the raw deserializer must reject the canary value");
    assert!(
        value_raw.message().contains(CANARY),
        concat!(
            "the negative control must show the raw error names the canary value; otherwise ",
            "the redaction test is vacuous"
        )
    );
    let field_text = manifest_with_observation("source-bytes-preserved").replacen(
        "dialect = \"posix\"",
        &format!("dialect = \"posix\"\n\"{CANARY}\" = true"),
        1,
    );
    let field_raw = toml::from_str::<crate::records::Manifest>(&field_text)
        .expect_err("the raw deserializer must reject the canary key");
    assert!(
        field_raw.message().contains(CANARY),
        concat!(
            "the negative control must show the raw error names the canary key; otherwise ",
            "the redaction test is vacuous"
        )
    );
}

#[test]
fn the_vocabulary_classifier_rejects_other_messages() {
    assert!(
        crate::load_vocabulary::classify("unknown field `x`, expected `a`").is_none(),
        "a field message is not a vocabulary rejection"
    );
    assert!(
        crate::load_vocabulary::classify("unknown variant `x`, expected one of `unlisted`")
            .is_none(),
        "a message listing no known vocabulary must not be classified"
    );
}

#[rstest]
#[case("owner = [{ id = \"é\", side = \"invalid\" }]\n")]
#[case("owner = [{ id = \"e\", side = \"invalid\" }]\n")]
fn an_unknown_value_location_counts_characters(#[case] text: &str) {
    let error = parse_manifest(text, Utf8Path::new("manifest.toml"))
        .expect_err("the unknown owner side must be rejected");
    assert!(
        matches!(
            error,
            LoadError::UnknownValue {
                line: 1,
                column: 29,
                ..
            }
        ),
        "the error must report line 1, column 29, got {error:?}"
    );
}
