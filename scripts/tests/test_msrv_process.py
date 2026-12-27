"""Process-level tests for the fresh-resolution check.

These run ``scripts/msrv_check.py`` as a subprocess against a temporary
repository with stub ``rustup`` and ``cargo`` executables first on ``PATH``.
They assert the exit codes a caller sees (0 success, 1 failed command, 2
manifest error, 3 restore failure, 4 lock contention) and that the committed
``Cargo.lock`` is restored byte for byte. The in-process tests in the sibling
module are unit tests with injected seams.
"""

from __future__ import annotations

import fcntl
import os
import subprocess
import sys
import typing as typ
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_PATH = REPO_ROOT / "scripts" / "msrv_check.py"
CHANNEL = "nightly-2026-12-10"
COMMITTED = "# committed lockfile bytes\nversion = 3\n"

CARGO_STUB = """#!/bin/sh
set -eu
subcommand="$2"
case "$subcommand" in
  generate-lockfile)
    printf 'resolved\\n' > Cargo.lock
    if [ "${STUB_BLOCK_LOCKFILE:-0}" = "1" ]; then
      rm -f Cargo.lock
      mkdir Cargo.lock
    fi
    exit 0
    ;;
  check)
    if [ "${STUB_CHECK_STATUS:-0}" != "0" ]; then
      echo "stub cargo check failed" >&2
    fi
    exit "${STUB_CHECK_STATUS:-0}"
    ;;
esac
exit 1
"""

RUSTUP_STUB = """#!/bin/sh
exit 0
"""


def make_repo(
    root: Path,
    rust_version: str | None = None,
    lockfile: str | None = COMMITTED,
) -> Path:
    """Write a minimal repository fixture with stub-command extras."""
    root.mkdir(parents=True, exist_ok=True)
    version = f'rust-version = "{rust_version}"\n' if rust_version else ""
    (root / "Cargo.toml").write_text(
        f'[package]\nname = "x"\nversion = "0.1.0"\n{version}'
    )
    (root / "rust-toolchain.toml").write_text(
        f'[toolchain]\nchannel = "{CHANNEL}"\n'
    )
    if lockfile is not None:
        (root / "Cargo.lock").write_text(lockfile)
    return root


def write_stub(directory: Path, name: str, body: str) -> Path:
    """Create an executable stub command in ``directory``."""
    path = directory / name
    path.write_text(body)
    path.chmod(0o755)
    return path


@pytest.fixture
def stub_bin(tmp_path: Path) -> typ.Iterator[Path]:
    """A directory of stub commands, kept out of the repository fixture."""
    directory = tmp_path / "bin"
    directory.mkdir()
    write_stub(directory, "cargo", CARGO_STUB)
    write_stub(directory, "rustup", RUSTUP_STUB)
    yield directory


def run_script(
    repo: Path, stub_bin: Path, tmp_dir: Path, **env_overrides: str
) -> subprocess.CompletedProcess[str]:
    """Run the check script as a process against ``repo``."""
    tmp_dir.mkdir(parents=True, exist_ok=True)
    env = {
        "PATH": f"{stub_bin}{os.pathsep}{os.environ.get('PATH', '')}",
        "TMPDIR": str(tmp_dir),
        "HOME": str(tmp_dir),
        **env_overrides,
    }
    return subprocess.run(
        [sys.executable, str(SCRIPT_PATH)],
        cwd=repo,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )


def test_a_successful_run_exits_zero_and_restores_the_lockfile(
    tmp_path: Path, stub_bin: Path
) -> None:
    """Success: exit 0, the pinned channel reported, committed bytes restored."""
    repo = make_repo(tmp_path / "repo")

    result = run_script(repo, stub_bin, tmp_path / "tmp")

    assert result.returncode == 0, f"expected success, stderr: {result.stderr!r}"
    assert f"using the pinned channel {CHANNEL}" in result.stdout, (
        "the report must name the pinned channel"
    )
    assert "not a declared minimum supported Rust version" in result.stdout, (
        "the report must disclaim an MSRV"
    )
    assert "Cargo.lock restored" in result.stdout, "the report must claim restoration"
    assert "Traceback" not in result.stderr, "the run must not trace back"
    assert (repo / "Cargo.lock").read_text() == COMMITTED, (
        "the committed lockfile must be restored byte for byte"
    )
    assert not list((tmp_path / "tmp").iterdir()), "no scratch backup may remain"


def test_a_failed_command_exits_one_and_restores_the_lockfile(
    tmp_path: Path, stub_bin: Path
) -> None:
    """A failed cargo check exits 1 and still restores the committed lockfile."""
    repo = make_repo(tmp_path / "repo")

    result = run_script(
        repo, stub_bin, tmp_path / "tmp", STUB_CHECK_STATUS="1"
    )

    assert result.returncode == 1, f"a failed command must exit 1: {result!r}"
    assert "check" in result.stderr and "failed with 1" in result.stderr, (
        "the diagnostic must name the failed command and status"
    )
    assert "Traceback" not in result.stderr, "the run must not trace back"
    assert (repo / "Cargo.lock").read_text() == COMMITTED, (
        "the committed lockfile must be restored after a failed command"
    )
    assert not list((tmp_path / "tmp").iterdir()), "no scratch backup may remain"


def test_a_manifest_error_exits_two_and_leaves_the_lockfile(
    tmp_path: Path, stub_bin: Path
) -> None:
    """A malformed manifest exits 2 before any command or lockfile change."""
    repo = make_repo(tmp_path / "repo")
    (repo / "Cargo.toml").write_text("[package\n")

    result = run_script(repo, stub_bin, tmp_path / "tmp")

    assert result.returncode == 2, f"a manifest error must exit 2: {result!r}"
    assert "not valid TOML" in result.stderr, "the error must name the manifest problem"
    assert "Traceback" not in result.stderr, "the run must not trace back"
    assert (repo / "Cargo.lock").read_text() == COMMITTED, (
        "the committed lockfile must be untouched on a manifest error"
    )


def test_a_restore_failure_exits_three_and_keeps_the_backup(
    tmp_path: Path, stub_bin: Path
) -> None:
    """A restore failure exits 3, names the retained backup, and keeps its bytes."""
    repo = make_repo(tmp_path / "repo")
    tmp_dir = tmp_path / "tmp"

    result = run_script(
        repo, stub_bin, tmp_dir, STUB_BLOCK_LOCKFILE="1"
    )

    assert result.returncode == 3, f"a restore failure must exit 3: {result!r}"
    assert "destination is a directory" in result.stderr, (
        "the error must name the blocking destination"
    )
    assert "original kept at" in result.stderr, "the error must name the retained backup"
    assert "Traceback" not in result.stderr, "the run must not trace back"
    backup_text = result.stderr.split("original kept at ", 1)[1].splitlines()[0].strip()
    backup = Path(backup_text)
    assert backup.is_file(), "the named backup must exist"
    assert backup.read_text() == COMMITTED, "the retained backup must hold the committed bytes"


def test_lock_contention_exits_four_and_leaves_the_lockfile(
    tmp_path: Path, stub_bin: Path
) -> None:
    """A concurrently held repository lock refuses the run with exit 4."""
    repo = make_repo(tmp_path / "repo")
    fd = os.open(repo, os.O_RDONLY)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        result = run_script(repo, stub_bin, tmp_path / "tmp")
    finally:
        os.close(fd)

    assert result.returncode == 4, f"lock contention must exit 4: {result!r}"
    assert "locked by another run" in result.stderr, "the refusal must name the lock"
    assert "Traceback" not in result.stderr, "the run must not trace back"
    assert (repo / "Cargo.lock").read_text() == COMMITTED, (
        "the committed lockfile must be untouched while another run holds the lock"
    )


def test_the_makefile_registers_this_suite() -> None:
    """``make test-scripts`` runs this file, so the process suite cannot be dropped."""
    makefile = (REPO_ROOT / "Makefile").read_text()
    assert "scripts/tests/test_msrv_process.py" in makefile, (
        "the process tests must be listed in SCRIPT_TESTS"
    )
    assert "scripts/tests/test_msrv_setup.py" in makefile, (
        "the setup unit tests must be listed in SCRIPT_TESTS"
    )
