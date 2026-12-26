//! `INV-7` list equality and wiring checks for the dependency-boundary gate.
//!
//! `deny.toml` and ADR 0001 each carry the ban list; this target asserts the
//! two lists are equal, that the controls reach the local `regorus` package
//! through the dependency kinds the gate expects, and that the gate is wired
//! into `make all` and the CI workflow for every pull request. Every file is
//! read through `cap_std`, and no test spawns a process.

use camino::{Utf8Path, Utf8PathBuf};
use cap_std::{ambient_authority, fs_utf8::Dir};
use pretty_assertions::assert_eq as pretty_assert_eq;

/// The opening marker of the normative ban list in ADR 0001.
const START_MARKER: &str = "<!-- boundary-deny-list: start -->";

/// The closing marker of the normative ban list in ADR 0001.
const END_MARKER: &str = "<!-- boundary-deny-list: end -->";

/// The repository root, fixed at compile time from the manifest directory.
fn repository_root() -> Utf8PathBuf { Utf8PathBuf::from(env!("CARGO_MANIFEST_DIR")) }

/// Read a repository-relative file through a capability directory.
fn read_file(relative: &str) -> Result<String, String> {
    let dir = Dir::open_ambient_dir(repository_root(), ambient_authority())
        .map_err(|err| format!("cannot open the repository root: {err}"))?;
    dir.read_to_string(Utf8Path::new(relative))
        .map_err(|err| format!("cannot read {relative}: {err}"))
}

/// Parse a manifest's text as TOML, naming the file on failure.
fn parse_toml(text: &str, file: &str) -> Result<toml::Value, String> {
    toml::from_str::<toml::Value>(text)
        .map_err(|err| format!("{file} is not valid TOML: {}", err.message()))
}

/// The crate names in `deny.toml`'s `[bans] deny` list, in file order.
fn deny_list(text: &str) -> Result<Vec<String>, String> {
    let document = parse_toml(text, "deny.toml")?;
    let entries = document
        .get("bans")
        .and_then(|bans| bans.get("deny"))
        .and_then(toml::Value::as_array)
        .ok_or_else(|| "deny.toml has no [bans] deny array".to_owned())?;
    entries
        .iter()
        .map(|entry| {
            entry
                .get("crate")
                .and_then(toml::Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| "a [bans] deny entry has no crate name".to_owned())
        })
        .collect()
}

/// The crate names between the markers in `document`, in order.
fn adr_list(document: &str) -> Vec<String> {
    let body = document
        .split_once(START_MARKER)
        .and_then(|(_, rest)| rest.split_once(END_MARKER))
        .map_or("", |(body, _)| body);
    body.lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("- `")
                .and_then(|item| item.strip_suffix('`'))
                .map(str::to_owned)
        })
        .collect()
}

/// Whether `table` of a parsed manifest names `dependency`.
fn has_dependency(manifest: &toml::Value, table: &str, dependency: &str) -> bool {
    manifest
        .get(table)
        .and_then(toml::Value::as_table)
        .is_some_and(|deps| deps.contains_key(dependency))
}

#[test]
fn the_deny_list_equals_the_adr_ban_list() {
    let deny = read_file("deny.toml").expect("deny.toml must be readable");
    let adr = read_file("docs/adrs/adr-0001-analysis-policy-boundary.md")
        .expect("ADR 0001 must be readable");
    let configured = deny_list(&deny).expect("deny.toml must carry a [bans] deny list");
    let recorded = adr_list(&adr);
    assert!(
        configured.len() >= 8,
        "the ban list must name at least the eight recorded packages, got {configured:?}"
    );
    pretty_assert_eq!(
        configured,
        recorded,
        "the [bans] deny list in deny.toml must equal the list between the markers in ADR 0001"
    );
    for package in [
        "regorus",
        "brush-core",
        "brush-shell",
        "brush-interactive",
        "netsuke",
        "diapason-core",
        "diapason-policy",
        "vtcode-core",
    ] {
        assert!(
            configured.iter().any(|name| name == package),
            "the ban list must name `{package}`, got {configured:?}"
        );
    }
}

#[test]
fn the_deny_policy_checks_only_the_normal_closure() {
    let deny = read_file("deny.toml").expect("deny.toml must be readable");
    let document = parse_toml(&deny, "deny.toml").expect("deny.toml must parse");
    let exclude_dev = document
        .get("graph")
        .and_then(|graph| graph.get("exclude-dev"))
        .and_then(toml::Value::as_bool);
    pretty_assert_eq!(
        exclude_dev,
        Some(true),
        "[graph] exclude-dev must be true so development dependencies are excluded"
    );
    let all_features = document
        .get("graph")
        .and_then(|graph| graph.get("all-features"))
        .and_then(toml::Value::as_bool);
    pretty_assert_eq!(
        all_features,
        Some(true),
        "[graph] all-features must be true so optional dependencies are checked"
    );
    let multiple_versions = document
        .get("bans")
        .and_then(|bans| bans.get("multiple-versions"))
        .and_then(toml::Value::as_str);
    pretty_assert_eq!(
        multiple_versions,
        Some("allow"),
        "[bans] multiple-versions must be allow"
    );
}

/// Read and parse the manifest of the control in `tests/boundary-controls/<name>`.
fn control_manifest(name: &str) -> Result<toml::Value, String> {
    let file = format!("tests/boundary-controls/{name}/Cargo.toml");
    let text = read_file(&file)?;
    parse_toml(&text, &file)
}

#[test]
fn the_controls_reach_regorus_through_the_expected_dependency_kinds() {
    let direct = control_manifest("direct").expect("the direct control manifest must load");
    assert!(
        has_dependency(&direct, "dependencies", "regorus"),
        "the direct control must depend on regorus in [dependencies]"
    );
    let transitive =
        control_manifest("transitive").expect("the transitive control manifest must load");
    assert!(
        has_dependency(&transitive, "dependencies", "boundary-control-mid"),
        "the transitive control must depend on the middle control in [dependencies]"
    );
    assert!(
        !has_dependency(&transitive, "dependencies", "regorus"),
        "the transitive control must reach regorus only through the middle control"
    );
    let middle = control_manifest("middle").expect("the middle control manifest must load");
    assert!(
        has_dependency(&middle, "dependencies", "regorus"),
        "the middle control must depend on regorus in [dependencies]"
    );
    let dev_only = control_manifest("dev-only").expect("the dev-only control manifest must load");
    assert!(
        has_dependency(&dev_only, "dev-dependencies", "regorus"),
        "the dev-only control must depend on regorus in [dev-dependencies]"
    );
    assert!(
        !has_dependency(&dev_only, "dependencies", "regorus"),
        "the dev-only control must not depend on regorus in [dependencies]"
    );
    let optional = control_manifest("optional").expect("the optional control manifest must load");
    assert!(
        has_dependency(&optional, "dependencies", "regorus"),
        "the optional control must depend on regorus in [dependencies]"
    );
    let is_optional = optional
        .get("dependencies")
        .and_then(|deps| deps.get("regorus"))
        .and_then(|regorus| regorus.get("optional"))
        .and_then(toml::Value::as_bool);
    pretty_assert_eq!(
        is_optional,
        Some(true),
        "the optional control's regorus dependency must be optional"
    );
    let enables_regorus = optional
        .get("features")
        .and_then(|features| features.get("opt"))
        .and_then(toml::Value::as_array)
        .is_some_and(|items| {
            items
                .iter()
                .any(|item| item.as_str() == Some("dep:regorus"))
        });
    assert!(
        enables_regorus,
        "the optional control's `opt` feature must enable `dep:regorus`"
    );
    let regorus = control_manifest("regorus").expect("the regorus control manifest must load");
    let name = regorus
        .get("package")
        .and_then(|package| package.get("name"))
        .and_then(toml::Value::as_str);
    pretty_assert_eq!(
        name,
        Some("regorus"),
        "the local control package must be named regorus"
    );
}

/// The text of the named step in a workflow file, up to the next step.
fn workflow_step<'a>(workflow: &'a str, name: &str) -> &'a str {
    let marker = format!("- name: {name}");
    workflow
        .split_once(&marker)
        .map_or("", |(_, step)| step)
        .split("\n      - ")
        .next()
        .unwrap_or_default()
}

#[test]
fn the_gate_is_wired_into_make_all_and_ci() {
    let makefile = read_file("Makefile").expect("the Makefile must be readable");
    let all_line = makefile
        .lines()
        .find(|line| line.starts_with("all:"))
        .unwrap_or_default();
    assert!(
        all_line
            .split_whitespace()
            .any(|word| word == "check-boundary"),
        "`make all` must include check-boundary, got `{all_line}`"
    );
    let recipe = makefile
        .split_once("\ncheck-boundary:")
        .map_or("", |(_, recipe)| recipe)
        .split("\n\n")
        .next()
        .unwrap_or_default();
    assert!(
        recipe.contains("scripts/check-boundary.sh"),
        "the check-boundary recipe must run scripts/check-boundary.sh, got `{recipe}`"
    );
    let workflow = read_file(".github/workflows/ci.yml").expect("ci.yml must be readable");
    let boundary = workflow_step(&workflow, "Check the dependency boundary");
    assert!(
        boundary.contains("run: make check-boundary"),
        "the CI workflow must run make check-boundary"
    );
    assert!(
        !boundary.contains("if:"),
        "the check-boundary step must run for Dependabot pull requests too, got `{boundary}`"
    );
    // `cargo deny --offline` runs `cargo metadata`, which needs every crate in
    // Cargo.lock already in the cache; a fresh runner has fetched nothing yet,
    // so an unfetched tree failed the gate in CI at 903d3e7.
    let fetch = workflow_step(&workflow, "Fetch locked dependencies");
    assert!(
        fetch.contains("run: cargo fetch --locked"),
        concat!(
            "the CI workflow must fetch the locked dependencies for the offline boundary check, ",
            "got `{fetch}`"
        ),
        fetch = fetch
    );
    assert!(
        !fetch.contains("if:"),
        "the locked fetch must run for Dependabot pull requests too, got `{fetch}`"
    );
    let fetch_at = workflow.find("Fetch locked dependencies");
    let boundary_at = workflow.find("Check the dependency boundary");
    assert!(
        matches!((fetch_at, boundary_at), (Some(fetch_pos), Some(boundary_pos)) if fetch_pos < boundary_pos),
        "the locked fetch must precede the boundary check in the CI workflow"
    );
    let ignore = read_file(".gitignore").expect(".gitignore must be readable");
    assert!(
        ignore.contains("tests/boundary-controls/**/Cargo.lock"),
        ".gitignore must ignore the control lockfiles"
    );
}
