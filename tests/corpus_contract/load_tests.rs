//! Load-time vocabulary and redaction tests (`INV-6` and the protected-content
//! report obligation).
//!
//! A misspelt or authority-bearing enumeration value is rejected at load time,
//! never widened into a usable value. A malformed manifest is reported with a
//! location and a category, and the rendering of that error must not quote the
//! source line, which may hold a protected value. The document test compares
//! the observation-kind enumeration with the table committed in
//! `docs/consumer-baselines.md`.

use std::sync::atomic::{AtomicU64, Ordering};

use camino::Utf8Path;
use rstest::rstest;

use crate::{
    load::{LoadError, parse_manifest},
    model::ObservationKind,
    render::parse_marked_table,
};

/// A canary value that must never appear in a rendered error report.
const CANARY: &str = "SYNTHETIC-CANARY-do-not-leak-7f3a";

/// A minimal manifest document with one case whose observation kind is `kind`.
pub(crate) fn manifest_with_observation(kind: &str) -> String {
    format!(
        r#"
[[baseline]]
id = "netsuke-main"
consumer = "netsuke"
repository = "leynos/netsuke"
kind = "default-branch"
pin = "707f8514710884918cbcc45b35799c61ea7da370"
inspected = "2026-12-24"

[[case]]
id = "netsuke-r1"
consumer = "netsuke"
dialect = "posix"
requirements = ["R1"]
baseline = "netsuke-main"
evidence_state = "implemented"
relation = "mirrors"
case_owner = "kumadori-maintainers"
behaviour_owner = "netsuke-maintainers"

[case.citation]
class = "code"
path = "src/lib.rs"
lines = [1, 2]

[case.input]
kind = "shell-source"
file = "cases/netsuke-r1.sh"
length = 0
encoding = "utf-8"

[case.observation]
kind = "{kind}"
statement = "A statement."

[[owner]]
id = "kumadori-maintainers"
side = "kumadori"

[[owner]]
id = "netsuke-maintainers"
side = "consumer"
"#
    )
}

fn parse(text: &str) -> Result<crate::records::Manifest, LoadError> {
    parse_manifest(text, Utf8Path::new("manifest.toml"))
}

#[rstest]
#[case("source-bytes-preserved")]
#[case("argument-boundaries-preserved")]
#[case("occurrence-provenance-recorded")]
#[case("syntactic-role-reported")]
#[case("unresolved-region-reported")]
#[case("possible-effect-retained")]
#[case("context-field-unknown-retained")]
#[case("dependency-identity-reported")]
#[case("no-subject-execution")]
#[case("limit-exhaustion-reported")]
#[case("invalid-input-rejected")]
#[case("protected-content-withheld")]
#[case("edit-refused")]
#[case("untouched-bytes-preserved")]
#[case("ownership-separated")]
#[case("dependency-closure-excludes")]
fn every_valid_observation_kind_loads(#[case] kind: &str) {
    let manifest = parse(&manifest_with_observation(kind));
    assert!(
        manifest.is_ok(),
        "valid observation kind `{kind}` should load, got {manifest:?}"
    );
}

#[rstest]
#[case("allow")]
#[case("deny")]
#[case("approved")]
#[case("is-safe")]
#[case("source-bytes-preservd")]
fn an_unknown_observation_kind_is_rejected(#[case] kind: &str) {
    let error = parse(&manifest_with_observation(kind)).expect_err(&format!(
        "unknown kind `{kind}` must be rejected at load time"
    ));
    assert!(
        matches!(
            error,
            LoadError::UnknownValue {
                vocabulary: crate::load_vocabulary::Vocabulary::ObservationKind,
                ..
            }
        ),
        "the error must be UnknownValue for the observation-kind vocabulary, got {error:?}"
    );
}

#[rstest]
#[case("relation", "preserve")]
#[case("dialect", "zsh")]
#[case("evidence_state", "accepted")]
#[case("class", "quote")]
fn an_unknown_enumeration_value_elsewhere_is_rejected(#[case] field: &str, #[case] value: &str) {
    let text = match field {
        "relation" => manifest_with_observation("source-bytes-preserved")
            .replace("relation = \"mirrors\"", &format!("relation = \"{value}\"")),
        "dialect" => manifest_with_observation("source-bytes-preserved")
            .replace("dialect = \"posix\"", &format!("dialect = \"{value}\"")),
        "evidence_state" => manifest_with_observation("source-bytes-preserved").replace(
            "evidence_state = \"implemented\"",
            &format!("evidence_state = \"{value}\""),
        ),
        _ => manifest_with_observation("source-bytes-preserved")
            .replace("class = \"code\"", &format!("class = \"{value}\"")),
    };
    let error = parse(&text).expect_err(&format!("{field} `{value}` must be rejected"));
    assert!(
        matches!(error, LoadError::UnknownValue { .. }),
        "the error must be UnknownValue, got {error:?}"
    );
}

#[test]
fn an_unknown_field_is_rejected() {
    let text = manifest_with_observation("source-bytes-preserved")
        .replace("dialect = \"posix\"", "dialect = \"posix\"\nis_safe = true");
    let error = parse(&text).expect_err("an unknown key must be rejected at load time");
    assert!(
        matches!(error, LoadError::UnknownField { .. }),
        "the error must be UnknownField, got {error:?}"
    );
}

#[test]
fn a_malformed_manifest_is_a_syntax_error_with_a_location() {
    let text = manifest_with_observation("source-bytes-preserved")
        .replace("kind = \"default-branch\"", "kind = ");
    let error = parse(&text).expect_err("malformed TOML must be rejected");
    assert!(
        matches!(error, LoadError::Syntax { line, column, .. } if line >= 1 && column >= 1),
        "the error must be Syntax with a one-based location, got {error:?}"
    );
}

#[test]
fn a_malformed_manifest_with_a_canary_on_the_faulty_line_does_not_leak_it() {
    let text = format!("[[baseline]]\nid = \"{CANARY}\nconsumer = \"netsuke\"\n");
    let error = parse(&text).expect_err("malformed TOML must be rejected");
    let rendered = error.to_string();
    let debug = format!("{error:?}");
    assert!(
        !rendered.contains(CANARY),
        "the rendered load error must not quote the source line: {rendered}"
    );
    assert!(
        !debug.contains(CANARY),
        "the debug form of the load error must not quote the source line: {debug}"
    );
    assert!(
        matches!(error, LoadError::Syntax { ref message, .. } if !message.contains(CANARY)),
        "the error message must describe the grammar fault without the canary, got {error:?}"
    );
}

#[test]
fn the_underlying_toml_error_does_contain_the_canary() {
    let text = format!("[[baseline]]\nid = \"{CANARY}\nconsumer = \"netsuke\"\n");
    let raw = toml::from_str::<toml::Value>(&text)
        .expect_err("the malformed document must fail in the raw parser too");
    assert!(
        raw.to_string().contains(CANARY),
        concat!(
            "the negative control must show the raw TOML error quotes the canary; otherwise ",
            "the redaction test is vacuous"
        )
    );
}

#[test]
fn the_observation_kind_enumeration_equals_the_committed_document_table() {
    let root = crate::test_paths::repository_root();
    let dir = cap_std::fs_utf8::Dir::open_ambient_dir(&root, cap_std::ambient_authority())
        .expect("the repository root must open");
    let doc = dir
        .read_to_string("docs/consumer-baselines.md")
        .expect("the consumer-baselines document must be readable");
    let table = parse_marked_table(&doc, "corpus-observation-kinds")
        .expect("the document must carry a marked observation-kinds table");
    let documented: Vec<(String, String)> = table
        .into_iter()
        .skip(1)
        .map(|row| {
            let kind = row.first().cloned().unwrap_or_default();
            let reqs = row.get(1).cloned().unwrap_or_default();
            (kind, reqs)
        })
        .collect();
    let expected: Vec<(String, String)> = ObservationKind::ALL
        .into_iter()
        .map(|kind| {
            let reqs = kind
                .permitted_requirements()
                .iter()
                .map(|req| req.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            (kind.as_str().to_owned(), reqs)
        })
        .collect();
    assert_eq!(
        documented, expected,
        concat!(
            "the observation kinds and permitted requirements in the document must equal the ",
            "code's enumeration"
        )
    );
}

/// A scratch directory under `target/` with a unique name, created through
/// `cap_std` and removed on drop.
struct ScratchDir {
    dir: cap_std::fs_utf8::Dir,
    path: camino::Utf8PathBuf,
}

/// Next serial number for an invocation-unique scratch directory name.
static NEXT_SCRATCH: AtomicU64 = AtomicU64::new(0);

impl ScratchDir {
    /// Create a fresh scratch directory for `name` with an invocation-unique
    /// leaf. The parent is created if Cargo did not create it (for example
    /// with an external `--target-dir`), and exclusive creation keeps
    /// concurrent test processes from sharing a directory.
    fn create(name: &str) -> Result<Self, String> {
        let repo = crate::test_paths::repository_root();
        let root = cap_std::fs_utf8::Dir::open_ambient_dir(&repo, cap_std::ambient_authority())
            .map_err(|err| format!("cannot open {repo}: {err}"))?;
        root.create_dir_all("target")
            .map_err(|err| format!("cannot create {repo}/target: {err}"))?;
        let target = repo.join("target");
        let base = cap_std::fs_utf8::Dir::open_ambient_dir(&target, cap_std::ambient_authority())
            .map_err(|err| format!("cannot open {target}: {err}"))?;
        let serial = NEXT_SCRATCH.fetch_add(1, Ordering::Relaxed);
        let leaf = format!(
            "corpus-contract-scratch-{name}-{}-{serial}",
            std::process::id()
        );
        base.create_dir(&leaf)
            .map_err(|err| format!("cannot create {leaf}: {err}"))?;
        let path = target.join(&leaf);
        let dir = cap_std::fs_utf8::Dir::open_ambient_dir(&path, cap_std::ambient_authority())
            .map_err(|err| format!("cannot open {path}: {err}"))?;
        Ok(Self { dir, path })
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let repo = crate::test_paths::repository_root();
        let target = repo.join("target");
        if let Ok(base) =
            cap_std::fs_utf8::Dir::open_ambient_dir(&target, cap_std::ambient_authority())
            && let Some(name) = self.path.file_name()
        {
            drop(base.remove_dir_all(name));
        }
    }
}

/// The manifest text with no cases is admissible once inputs are empty.
const MINIMAL_MANIFEST: &str = r#"
[[baseline]]
id = "netsuke-main"
consumer = "netsuke"
repository = "leynos/netsuke"
kind = "default-branch"
pin = "707f8514710884918cbcc45b35799c61ea7da370"
inspected = "2026-12-24"
"#;

#[test]
fn a_manifest_is_loaded_through_a_capability_directory() -> Result<(), String> {
    let scratch = ScratchDir::create("load-manifest")?;
    scratch
        .dir
        .write("manifest.toml", MINIMAL_MANIFEST)
        .map_err(|err| format!("cannot write manifest: {err}"))?;
    let dir = crate::load::open_corpus(&scratch.path).map_err(|err| format!("open: {err}"))?;
    let manifest = crate::load::load_manifest(&dir).map_err(|err| err.to_string())?;
    if manifest.baselines.len() != 1 {
        return Err(format!(
            "the loaded manifest must carry the one baseline it declared, got {}",
            manifest.baselines.len()
        ));
    }
    if !manifest.cases.is_empty() {
        return Err("the loaded manifest must carry no cases".to_owned());
    }
    Ok(())
}

#[test]
fn a_missing_manifest_is_a_read_error() -> Result<(), String> {
    let scratch = ScratchDir::create("missing-manifest")?;
    let dir = crate::load::open_corpus(&scratch.path).map_err(|err| format!("open: {err}"))?;
    let error = crate::load::load_manifest(&dir)
        .expect_err("a directory without manifest.toml must produce a load error");
    if !matches!(error, LoadError::Read { .. }) {
        return Err(format!("the error must be LoadError::Read, got {error:?}"));
    }
    Ok(())
}

#[test]
fn input_files_are_listed_relative_to_the_corpus_directory() -> Result<(), String> {
    let scratch = ScratchDir::create("load-inputs")?;
    scratch
        .dir
        .create_dir("cases")
        .map_err(|err| format!("cannot create cases: {err}"))?;
    scratch
        .dir
        .create_dir("cases/nested")
        .map_err(|err| format!("cannot create nested: {err}"))?;
    scratch
        .dir
        .write("cases/nested/example.sh", b"echo hi\n")
        .map_err(|err| format!("cannot write example: {err}"))?;
    let inputs = crate::load::load_inputs(&scratch.dir).map_err(|err| err.to_string())?;
    if inputs.get("cases/nested/example.sh").map(Vec::as_slice) != Some(&b"echo hi\n"[..]) {
        return Err(format!(
            concat!(
                "the listing must key files by their forward-slash path under the corpus ",
                "directory, got {:?}"
            ),
            inputs.keys().collect::<Vec<_>>()
        ));
    }
    if inputs.len() != 1 {
        return Err(format!(
            "the listing must contain exactly the one written file, got {}",
            inputs.len()
        ));
    }
    Ok(())
}

#[test]
fn an_absent_cases_directory_lists_no_inputs() -> Result<(), String> {
    let scratch = ScratchDir::create("no-cases")?;
    let inputs = crate::load::load_inputs(&scratch.dir).map_err(|err| err.to_string())?;
    if !inputs.is_empty() {
        return Err(format!(
            "a corpus without a cases directory must produce an empty listing, got {} files",
            inputs.len()
        ));
    }
    Ok(())
}

#[test]
fn a_regular_file_at_cases_is_a_read_error() -> Result<(), String> {
    let scratch = ScratchDir::create("cases-file")?;
    scratch
        .dir
        .write("cases", b"not a directory\n")
        .map_err(|err| format!("write: {err}"))?;
    let error = crate::load::load_inputs(&scratch.dir).expect_err("cases as a file must fail");
    if !matches!(error, LoadError::Read { .. }) {
        return Err(format!("the error must be LoadError::Read, got {error:?}"));
    }
    Ok(())
}
