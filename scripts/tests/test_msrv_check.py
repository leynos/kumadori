"""Tests for the fresh-resolution check, and the contract that CI runs it.

The check resolves a lockfile without the committed one and builds against it
with the declared ``rust-version`` or, when none is declared, the channel in
``rust-toolchain.toml``. These tests hold the order of its steps, that the
committed lockfile is restored after every run, that the chosen compiler is
reported, and that ``make msrv`` and the ``msrv`` CI job keep running it. Unit
tests with injected seams; ``test_msrv_process.py`` runs the script as a process.
"""

from __future__ import annotations

import importlib.util
import io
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
        self.lockfile_present: list[bool] = []
        self.fail_on = fail_on

    def __call__(self, command: list[str], repo: Path) -> None:
        """Record the command, rewrite the lockfile as Cargo would, maybe fail."""
        self.commands.append(command)
        self.lockfile_present.append((repo / "Cargo.lock").exists())
        if "generate-lockfile" in command:
            (repo / "Cargo.lock").write_text("resolved\n")
        if self.fail_on and self.fail_on in command:
            raise subprocess.CalledProcessError(1, command)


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


def test_the_fallback_is_reported_as_not_a_declared_minimum(tmp_path: Path) -> None:
    """The report says when the channel was used instead of a declared MSRV."""
    out = io.StringIO()
    status = msrv_check.run_check(
        make_repo(tmp_path), msrv_check.Collaborators(runner=Recorder()), (out, io.StringIO())
    )

    assert status == 0, "a fallback run must succeed"
    report = out.getvalue()
    assert "no package.rust-version is declared" in report, "the report must say no version is declared"
    assert "not a declared minimum supported Rust version" in report, "the report must disclaim an MSRV"


def test_the_declared_compiler_is_reported_as_declared(tmp_path: Path) -> None:
    """A declared rust-version is reported as declared."""
    out = io.StringIO()
    status = msrv_check.run_check(
        make_repo(tmp_path, rust_version="1.92"),
        msrv_check.Collaborators(runner=Recorder()),
        (out, io.StringIO()),
    )

    assert status == 0, "a declared run must succeed"
    report = out.getvalue()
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


def test_the_committed_lockfile_is_absent_while_cargo_resolves(tmp_path: Path) -> None:
    """Cargo resolves a lockfile that is not present, so the old one cannot be reused."""
    recorder = Recorder()

    msrv_check.check_fresh_resolution(make_repo(tmp_path), recorder)

    assert recorder.lockfile_present[:2] == [False, False], (
        "the toolchain install and lockfile resolution must see no committed lockfile"
    )
    assert (tmp_path / "Cargo.lock").read_text() == "committed\n", "the lockfile must be restored"


@pytest.mark.parametrize("failing", [None, "check", "generate-lockfile"])
def test_the_committed_lockfile_comes_back(tmp_path: Path, failing: str | None) -> None:
    """A passing build, a failing build, or a failed resolver leaves the lock as committed."""
    repo = make_repo(tmp_path)
    recorder = Recorder(fail_on=failing)

    if failing:
        with pytest.raises(subprocess.CalledProcessError):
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
    environment = msrv_check.subprocess_environment({})

    assert msrv_check.RESOLVER_VARIABLE == "CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS", (
        "the resolver variable name must be stable"
    )
    assert environment[msrv_check.RESOLVER_VARIABLE] == "fallback", (
        "the environment must tell the resolver to fall back"
    )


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
    assert environment["RUSTFLAGS"] == "", "inherited RUSTFLAGS must be emptied"
    assert "CARGO_ENCODED_RUSTFLAGS" not in environment, "encoded flags must be dropped"
    assert environment["HOME"] == "/home/x", "unrelated variables must be kept"
    assert environment[msrv_check.RESOLVER_VARIABLE] == "fallback", "the resolver must be set"


@pytest.mark.parametrize("value", ["", "-D warnings"])
def test_rustflags_is_emptied_and_encoded_flags_are_dropped(value: str) -> None:
    """The repository's nightly-only flags cannot reach a stable compiler."""
    environment = msrv_check.subprocess_environment(
        {"RUSTFLAGS": value, "CARGO_ENCODED_RUSTFLAGS": value, "HOME": "/home/x"}
    )

    assert environment["RUSTFLAGS"] == "", "RUSTFLAGS must be emptied"
    assert "CARGO_ENCODED_RUSTFLAGS" not in environment, "encoded flags must be dropped"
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
    assert options["env"]["RUSTFLAGS"] == "", "inherited rustflags must be emptied"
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
    assert any("setup-rust" in use for use in uses), "the msrv job must install a toolchain"
    makefile = (REPO_ROOT / "Makefile").read_text()
    all_line = next(line for line in makefile.splitlines() if line.startswith("all:"))
    assert " msrv" not in all_line and not all_line.startswith("all: msrv"), "all must not run msrv"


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


def test_the_repository_declares_the_rust_version_the_check_uses() -> None:
    """Kumadori declares its supported Rust version; the check chooses it."""
    text = (REPO_ROOT / "Cargo.toml").read_text()
    declared = msrv_check.parse_rust_version(text, "Cargo.toml")
    assert declared is not None, "Kumadori must declare its supported rust-version"

    compiler = msrv_check.resolve_compiler(REPO_ROOT)

    assert compiler.version == declared, "the declared rust-version must be chosen"
    assert compiler.declared is True, "a declared rust-version must be marked declared"


def run_check(repo: Path, fail_on: str | None = None) -> tuple[int, str, str, Recorder]:
    """Run the script's command-line entry point in-process with an injected runner."""
    out = io.StringIO()
    err = io.StringIO()
    recorder = Recorder(fail_on=fail_on)
    status = msrv_check.run_check(repo, msrv_check.Collaborators(runner=recorder), (out, err))
    return status, out.getvalue(), err.getvalue(), recorder


def test_the_command_line_runs_the_steps_in_the_repository(tmp_path: Path) -> None:
    """End to end through the entry point: exit 0, the pinned channel, the order."""
    repo = make_repo(tmp_path)

    status, out, err, recorder = run_check(repo)

    assert status == 0, err
    assert f"using the pinned channel {CHANNEL} from rust-toolchain.toml" in out, (
        "the run must report the pinned channel"
    )
    assert "not a declared minimum supported Rust version" in out, (
        "the run must disclaim an MSRV"
    )
    assert recorder.commands == [
        ["rustup", "toolchain", "install", CHANNEL, "--profile", "minimal"],
        ["cargo", f"+{CHANNEL}", "generate-lockfile"],
        ["cargo", f"+{CHANNEL}", "check", "--locked", "--all-targets", "--all-features"],
    ], "the commands must run in order at the pinned channel"
    assert recorder.lockfile_present[:2] == [False, False], (
        "the toolchain install and lockfile resolution must see no committed lockfile"
    )
    assert (repo / "Cargo.lock").read_text() == "committed\n", "the lockfile must be restored"


def test_a_failing_build_fails_the_command_and_restores_the_lockfile(tmp_path: Path) -> None:
    """A failed cargo check exits 1, names the command, and leaves the lock as committed."""
    repo = make_repo(tmp_path)

    status, _out, err, _recorder = run_check(repo, fail_on="check")

    assert status == 1, "a failed build must exit 1"
    assert "check" in err, "the failure must name the command"
    assert (repo / "Cargo.lock").read_text() == "committed\n", "the lockfile must be restored"


def test_a_missing_command_exits_one_and_restores_the_lockfile(tmp_path: Path) -> None:
    """A command that cannot start names the executable, exits 1, and restores the lockfile."""

    def missing(_command: list[str], **_options: typ.Any) -> None:
        raise FileNotFoundError("no such file or directory")

    repo = make_repo(tmp_path)
    out, err = io.StringIO(), io.StringIO()
    runner = msrv_check.make_runner({}, execute=missing)
    collaborators = msrv_check.Collaborators(runner=runner, temp_dir=tmp_path)
    status = msrv_check.run_check(repo, collaborators, (out, err))

    assert status == 1, "a command that cannot start must exit 1"
    assert "cannot start rustup" in err.getvalue(), "the error must name the missing executable"
    assert "check the installation" in err.getvalue(), "the error must say how to remedy it"
    assert (repo / "Cargo.lock").read_text() == "committed\n", "the lockfile must be restored"


def test_a_channel_less_toolchain_exits_with_two(tmp_path: Path) -> None:
    """The entry point reports the named toolchain error and runs nothing."""
    repo = make_repo(tmp_path)
    (repo / "rust-toolchain.toml").write_text("[toolchain]\ncomponents = []\n")

    status, _out, err, recorder = run_check(repo)

    assert status == 2, "a toolchain problem must exit 2"
    assert "toolchain.channel" in err, "the error must name the missing channel"
    assert recorder.commands == [], "no command may run on a toolchain error"
