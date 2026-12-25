"""Tests for the fresh-resolution check, and the contract that CI runs it.

The check resolves a lockfile without the committed one and builds against it
with the declared ``rust-version`` or, when none is declared, the channel in
``rust-toolchain.toml``. These tests hold the order of its steps, that the
committed lockfile survives every exit path, that the chosen compiler is
reported, and that ``make msrv`` and the ``msrv`` CI job keep running it.
"""

from __future__ import annotations

import importlib.util
import os
import subprocess
import sys
import typing as typ
from pathlib import Path

import pytest
import yaml

REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_PATH = REPO_ROOT / "scripts" / "msrv_check.py"
SPEC = importlib.util.spec_from_file_location("msrv_check", SCRIPT_PATH)
assert SPEC is not None, f"cannot build an import spec for {SCRIPT_PATH}"
msrv_check = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None, f"import spec for {SCRIPT_PATH} has no loader"
sys.modules[SPEC.name] = msrv_check
SPEC.loader.exec_module(msrv_check)

CHANNEL = "nightly-2026-12-10"


def make_repo(
    root: Path,
    rust_version: str | None = None,
    channel: str = CHANNEL,
    lockfile: str | None = "committed\n",
) -> Path:
    """Write a manifest, toolchain file and optional lockfile into ``root``."""
    line = f'rust-version = "{rust_version}"\n' if rust_version else ""
    (root / "Cargo.toml").write_text(f'[package]\nname = "x"\nversion = "0.1.0"\n{line}')
    (root / "rust-toolchain.toml").write_text(f'[toolchain]\nchannel = "{channel}"\n')
    if lockfile is not None:
        (root / "Cargo.lock").write_text(lockfile)
    return root


class Recorder:
    """A runner that records commands and can fail on one of them."""

    def __init__(self, fail_on: str | None = None) -> None:
        """Remember which subcommand, if any, should fail."""
        self.commands: list[list[str]] = []
        self.fail_on = fail_on

    def __call__(self, command: list[str], repo: Path) -> None:
        """Record the command, rewrite the lockfile as Cargo would, maybe fail."""
        self.commands.append(command)
        if "generate-lockfile" in command:
            (repo / "Cargo.lock").write_text("resolved\n")
        if self.fail_on and self.fail_on in command:
            message = f"{self.fail_on} failed"
            raise RuntimeError(message)


def test_a_declared_rust_version_names_the_compiler(tmp_path: Path) -> None:
    """The manifest's rust-version wins over the pinned channel when present."""
    compiler = msrv_check.resolve_compiler(make_repo(tmp_path, rust_version="1.92"))

    assert compiler.version == "1.92", "the declared rust-version must be chosen"
    assert compiler.declared is True, "a declared rust-version must be marked declared"


def test_the_pinned_channel_is_the_fallback(tmp_path: Path) -> None:
    """With no rust-version the channel in rust-toolchain.toml is used."""
    compiler = msrv_check.resolve_compiler(make_repo(tmp_path))

    assert compiler.version == CHANNEL, "the pinned channel must be used"
    assert compiler.declared is False, "the fallback must not be marked declared"


def test_the_fallback_is_reported_as_not_a_declared_minimum() -> None:
    """The report says when the channel was used instead of a declared MSRV."""
    report = msrv_check.Compiler(CHANNEL, declared=False).report()

    assert "no package.rust-version is declared" in report, "the report must say no version is declared"
    assert "not a declared minimum supported Rust version" in report, "the report must disclaim an MSRV"


def test_the_declared_compiler_is_reported_as_declared() -> None:
    """A declared rust-version is reported as declared."""
    report = msrv_check.Compiler("1.92", declared=True).report()

    assert "declared package.rust-version 1.92" in report, "the report must name the declared version"


def test_the_steps_install_resolve_then_check_at_the_chosen_compiler(tmp_path: Path) -> None:
    """Toolchain first, then the resolved lock, then a locked build of every target."""
    recorder = Recorder()

    compiler = msrv_check.check_fresh_resolution(make_repo(tmp_path), recorder)

    assert compiler.version == CHANNEL, "the pinned channel must be used"
    assert recorder.commands == [
        ["rustup", "toolchain", "install", CHANNEL, "--profile", "minimal"],
        ["cargo", f"+{CHANNEL}", "generate-lockfile"],
        ["cargo", f"+{CHANNEL}", "check", "--locked", "--all-targets", "--all-features"],
    ], "the commands must install, resolve, then check at the chosen compiler"


@pytest.mark.parametrize("failing", [None, "check", "generate-lockfile"])
def test_the_committed_lockfile_comes_back(tmp_path: Path, failing: str | None) -> None:
    """A passing build, a failing build, or a failed resolver leaves the lock as committed."""
    repo = make_repo(tmp_path)
    recorder = Recorder(fail_on=failing)

    if failing:
        with pytest.raises(RuntimeError):
            msrv_check.check_fresh_resolution(repo, recorder)
    else:
        msrv_check.check_fresh_resolution(repo, recorder)

    assert (repo / "Cargo.lock").read_text() == "committed\n", "the committed lockfile must be restored"


def test_an_absent_lockfile_stays_absent(tmp_path: Path) -> None:
    """When no lockfile was committed, none is left behind."""
    repo = make_repo(tmp_path, lockfile=None)
    recorder = Recorder()

    msrv_check.check_fresh_resolution(repo, recorder)

    assert not (repo / "Cargo.lock").exists(), "no lockfile may be left behind"


def test_a_manifest_without_rust_version_uses_the_channel(tmp_path: Path) -> None:
    """A manifest with no rust-version is not refused; the channel is used."""
    repo = make_repo(tmp_path)

    compiler = msrv_check.check_fresh_resolution(repo, Recorder())

    assert compiler.version == CHANNEL, "the pinned channel must be used"
    assert compiler.declared is False, "the fallback must not be marked declared"


def test_a_toolchain_file_without_a_channel_is_refused(tmp_path: Path) -> None:
    """A channel-less toolchain file is a named error, not a silent default."""
    repo = make_repo(tmp_path)
    (repo / "rust-toolchain.toml").write_text("[toolchain]\ncomponents = []\n")

    with pytest.raises(msrv_check.ManifestError, match="toolchain.channel"):
        msrv_check.resolve_compiler(repo)


def test_a_manifest_that_is_not_toml_is_named_as_such() -> None:
    """Parsing reports a malformed manifest as a ManifestError, not a traceback."""
    with pytest.raises(msrv_check.ManifestError, match="not valid TOML"):
        msrv_check.parse_rust_version("[package\n", "Cargo.toml")


def test_a_missing_manifest_is_a_manifest_error(tmp_path: Path) -> None:
    """Reading reports an unreadable file through the same named error."""
    with pytest.raises(msrv_check.ManifestError, match="cannot read"):
        msrv_check.read_text(tmp_path / "Cargo.toml", "manifest")


def test_the_reader_is_injected() -> None:
    """The declared version comes from whatever the reader returns."""
    text = '[package]\nrust-version = "1.99"\n'
    version = msrv_check.resolve_compiler(
        Path("repo"), reader=lambda _path, _kind: text
    )

    assert version.version == "1.99", "the injected reader's version must be used"
    assert version.declared is True, "the injected version is declared"


def test_the_resolver_prefers_releases_the_version_can_build() -> None:
    """The subprocess environment asks Cargo's resolver to fall back."""
    expected = "CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS"
    assert msrv_check.RESOLVER_VARIABLE == expected, "the resolver variable name must be stable"


@pytest.mark.parametrize("override", msrv_check.COMPILER_OVERRIDES)
def test_an_inherited_compiler_cannot_replace_the_chosen_one(override: str) -> None:
    """Cargo honours RUSTC over +<version>, so the check must not inherit it."""
    inherited = {
        override: "/opt/newer/rustc",
        "HOME": "/home/x",
        "RUSTFLAGS": "-D warnings",
        "CARGO_ENCODED_RUSTFLAGS": "-D warnings",
    }

    environment = msrv_check.subprocess_environment(inherited)

    assert override not in environment, f"the inherited {override} must be dropped"
    assert "RUSTFLAGS" not in environment, "an inherited RUSTFLAGS must be dropped"
    assert "CARGO_ENCODED_RUSTFLAGS" not in environment, "encoded flags must be dropped"
    assert environment["HOME"] == "/home/x", "unrelated variables must be kept"
    assert environment[msrv_check.RESOLVER_VARIABLE] == "fallback", "the resolver must be set"


@pytest.mark.parametrize("variable", msrv_check.INHERITED_FLAG_VARIABLES)
@pytest.mark.parametrize("value", ["", "-D warnings"])
def test_either_rust_flags_variable_is_dropped(variable: str, value: str) -> None:
    """Both RUSTFLAGS forms are dropped, including an empty encoded value."""
    environment = msrv_check.subprocess_environment({variable: value, "HOME": "/home/x"})

    assert variable not in environment, f"an inherited {variable} must be dropped"
    assert environment["HOME"] == "/home/x", "unrelated variables must be kept"


def test_a_runner_passes_the_cleaned_environment(tmp_path: Path) -> None:
    """The injected runner runs in the repository with the cleaned environment."""
    calls: list[tuple[list[str], dict[str, typ.Any]]] = []

    def execute(command: list[str], **options: typ.Any) -> None:
        calls.append((command, options))

    runner = msrv_check.make_runner(
        {
            "RUSTC": "/opt/newer/rustc",
            "RUSTFLAGS": "-D warnings",
            "CARGO_ENCODED_RUSTFLAGS": "-D warnings",
            msrv_check.RESOLVER_VARIABLE: "error",
        },
        execute=execute,
    )
    runner(["cargo", "check"], tmp_path)

    [(command, options)] = calls
    assert command == ["cargo", "check"], "the command vector must be passed through"
    assert options["cwd"] == tmp_path, "the command must run in the repository"
    assert options["check"] is True, "a failed command must raise"
    assert "RUSTC" not in options["env"], "the inherited compiler must be dropped"
    assert "RUSTFLAGS" not in options["env"], "inherited rustflags must be dropped"
    assert "CARGO_ENCODED_RUSTFLAGS" not in options["env"], "encoded flags must be dropped"
    assert options["env"][msrv_check.RESOLVER_VARIABLE] == "fallback", "the resolver must be set"


def jobs_running(command: str) -> list[str]:
    """Return the names of ci.yml jobs with a step that runs ``command``."""
    document = yaml.safe_load((REPO_ROOT / ".github" / "workflows" / "ci.yml").read_text())
    return [
        name
        for name, job in document["jobs"].items()
        if any(step.get("run", "").strip() == command for step in job.get("steps", []))
    ]


def test_ci_runs_the_fresh_resolution_check() -> None:
    """A job runs ``make msrv``, so the check cannot be dropped in silence."""
    assert jobs_running("make msrv"), "no ci.yml job runs `make msrv`"


def test_the_msrv_job_installs_a_toolchain_and_is_not_a_gate() -> None:
    """The msrv job is separate: it installs its toolchain and the Makefile keeps it out of `all`."""
    document = yaml.safe_load((REPO_ROOT / ".github" / "workflows" / "ci.yml").read_text())
    job = document["jobs"]["msrv"]
    uses = [step.get("uses", "") for step in job.get("steps", [])]
    assert any("setup-rust" in use for use in uses), (
        "the msrv job must install the toolchain it builds with"
    )
    makefile = (REPO_ROOT / "Makefile").read_text()
    all_line = next(line for line in makefile.splitlines() if line.startswith("all:"))
    assert " msrv" not in all_line and not all_line.startswith("all: msrv"), (
        "`make all` must not run `make msrv`: it needs the registry"
    )


def test_the_make_target_runs_the_script() -> None:
    """``make msrv`` invokes ``scripts/msrv_check.py``, not a lookalike."""
    makefile = (REPO_ROOT / "Makefile").read_text()
    recipe = makefile.split("\nmsrv:", 1)[1].split("\n\n", 1)[0]
    assert "scripts/msrv_check.py" in recipe, "the msrv recipe must run the script"


def test_test_scripts_runs_this_suite() -> None:
    """``make test-scripts`` names this test file, and `all` includes it."""
    makefile = (REPO_ROOT / "Makefile").read_text()
    assert "scripts/tests/test_msrv_check.py" in makefile, "the suite must be listed in the Makefile"
    all_line = next(line for line in makefile.splitlines() if line.startswith("all: "))
    assert "test-scripts" in all_line, "`make all` must include test-scripts"


def test_the_repository_declares_no_rust_version_yet() -> None:
    """Kumadori has not promised an MSRV; the fallback exists for that reason."""
    text = (REPO_ROOT / "Cargo.toml").read_text()
    assert msrv_check.parse_rust_version(text, "Cargo.toml") is None, (
        "Kumadori must not declare a rust-version yet"
    )


FAKE_TOOL = """#!/bin/sh
# Records one line per call: tool, arguments, directory, and the variables the
# check must control. `cargo generate-lockfile` rewrites the lockfile, and a
# check fails when FAKE_FAIL names it.
printf '%s|%s|%s|flags=[%s]|encoded=[%s]|rustc=[%s]|resolver=[%s]\\n' \
  "$(basename "$0")" "$*" "$PWD" "${RUSTFLAGS-unset}" \
  "${CARGO_ENCODED_RUSTFLAGS-unset}" "${RUSTC-unset}" \
  "$CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS" >> "$FAKE_LOG"
case "$*" in
  *generate-lockfile*) echo resolved > Cargo.lock ;;
esac
case "$*" in
  *"$FAKE_FAIL"*) exit 1 ;;
esac
"""


def run_cli(
    repo: Path, bin_dir: Path, fail_on: str
) -> tuple[subprocess.CompletedProcess[str], list[str]]:
    """Run the script in ``repo`` with fake ``rustup`` and ``cargo`` first on PATH."""
    bin_dir.mkdir()
    for tool in ("rustup", "cargo"):
        path = bin_dir / tool
        path.write_text(FAKE_TOOL)
        path.chmod(0o755)
    log = repo / "calls.log"
    environment = {
        **os.environ,
        "PATH": f"{bin_dir}{os.pathsep}{os.environ['PATH']}",
        "FAKE_LOG": str(log),
        "FAKE_FAIL": fail_on,
        "RUSTC": "/opt/newer/rustc",
        "RUSTFLAGS": "-D warnings",
        "CARGO_ENCODED_RUSTFLAGS": "-D warnings",
    }
    result = subprocess.run(  # noqa: S603
        # The command is the test's own interpreter running the repository
        # script; PATH points at the fake tools this test wrote, so nothing
        # from the caller's PATH is executed.
        [sys.executable, str(SCRIPT_PATH)],
        cwd=repo,
        env=environment,
        capture_output=True,
        text=True,
        check=False,
    )
    lines = log.read_text().splitlines() if log.exists() else []
    return result, lines


def test_the_command_line_runs_the_steps_in_the_repository(tmp_path: Path) -> None:
    """End to end through main: exit 0, the pinned channel, the controlled environment."""
    (tmp_path / "repo").mkdir()
    repo = make_repo(tmp_path / "repo")

    result, calls = run_cli(repo, tmp_path / "bin", fail_on="never-matches")

    assert result.returncode == 0, result.stderr
    assert f"using the pinned channel {CHANNEL} from rust-toolchain.toml" in result.stdout, (
        "the run must report the pinned channel"
    )
    assert "not a declared minimum supported Rust version" in result.stdout, (
        "the run must disclaim an MSRV"
    )
    assert [call.split("|")[0:2] for call in calls] == [
        ["rustup", f"toolchain install {CHANNEL} --profile minimal"],
        ["cargo", f"+{CHANNEL} generate-lockfile"],
        ["cargo", f"+{CHANNEL} check --locked --all-targets --all-features"],
    ], "the commands must run in order at the pinned channel"
    for call in calls:
        _tool, _args, directory, flags, encoded, compiler, resolver = call.split("|")
        assert Path(directory).resolve() == repo.resolve(), "the command must run in the repository"
        assert flags == "flags=[unset]", "RUSTFLAGS must not be inherited"
        assert encoded == "encoded=[unset]", "CARGO_ENCODED_RUSTFLAGS must not be inherited"
        assert compiler == "rustc=[unset]", "RUSTC must not be inherited"
        assert resolver == "resolver=[fallback]", "the resolver variable must be set"
    assert (repo / "Cargo.lock").read_text() == "committed\n", "the lockfile must be restored"


def test_a_failing_build_fails_the_command_and_restores_the_lockfile(tmp_path: Path) -> None:
    """A failed cargo check exits 1, names the command, and leaves the lock as committed."""
    (tmp_path / "repo").mkdir()
    repo = make_repo(tmp_path / "repo")

    result, _calls = run_cli(repo, tmp_path / "bin", fail_on="check")

    assert result.returncode == 1, "a failed build must exit 1"
    assert "check" in result.stderr, "the failure must name the command"
    assert (repo / "Cargo.lock").read_text() == "committed\n", "the lockfile must be restored"


def test_a_channel_less_toolchain_exits_with_two(tmp_path: Path) -> None:
    """The command line reports the named toolchain error and runs nothing."""
    (tmp_path / "repo").mkdir()
    repo = make_repo(tmp_path / "repo")
    (repo / "rust-toolchain.toml").write_text("[toolchain]\ncomponents = []\n")

    result, calls = run_cli(repo, tmp_path / "bin", fail_on="never-matches")

    assert result.returncode == 2, "a toolchain problem must exit 2"
    assert "toolchain.channel" in result.stderr, "the error must name the missing channel"
    assert calls == [], "no command may run on a toolchain error"
