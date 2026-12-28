"""Unit tests for setup and record failures in the fresh-resolution check.

These are unit tests with injected seams: they call ``run_check`` in-process
with a failing clock, move, directory opener, or scratch parent to prove the
setup contract. Process-level coverage of the exit codes lives in
``test_msrv_process.py``.
"""

from __future__ import annotations

import dataclasses
import datetime
import importlib.util
import io
import shutil
import sys
import typing as typ
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_PATH = REPO_ROOT / "scripts" / "msrv_check.py"
SPEC = importlib.util.spec_from_file_location("msrv_check", SCRIPT_PATH)
assert SPEC is not None, f"cannot build an import spec for {SCRIPT_PATH}"
msrv_check = importlib.util.module_from_spec(SPEC)
assert SPEC.loader is not None, f"import spec for {SCRIPT_PATH} has no loader"
sys.modules[SPEC.name] = msrv_check
SPEC.loader.exec_module(msrv_check)

CHANNEL = "nightly-2026-12-10"
COMMITTED = "committed\n"


def make_repo(root: Path, committed: bool = True) -> Path:
    """Write a manifest, toolchain file, and optional committed lockfile."""
    root.mkdir(parents=True, exist_ok=True)
    (root / "Cargo.toml").write_text('[package]\nname = "x"\nversion = "0.1.0"\n')
    (root / "rust-toolchain.toml").write_text(f'[toolchain]\nchannel = "{CHANNEL}"\n')
    if committed:
        (root / "Cargo.lock").write_text(COMMITTED)
    return root


@pytest.fixture
def scratch_parent(tmp_path: Path) -> typ.Iterator[Path]:
    """A test-owned scratch parent, removed after the test even on failure."""
    parent = tmp_path / "scratch"
    parent.mkdir()
    yield parent
    shutil.rmtree(parent, ignore_errors=True)


def resolving_recorder(command: list[str], repo: Path) -> None:
    """Write the resolved lockfile when Cargo resolves."""
    if "generate-lockfile" in command:
        (repo / "Cargo.lock").write_text("resolved\n")


def failing_move(source: Path, destination: Path) -> None:
    """Raise the failure a filesystem error on the initial move would give."""
    raise OSError(f"simulated move failure from {source} to {destination}")


def failing_open(_path: Path, _flags: int) -> int:
    """Raise the failure an unreadable repository directory would give."""
    raise PermissionError("simulated open failure")


def succeeding_open(path: Path, flags: int) -> int:
    """Open the repository as the real opener does."""
    return msrv_check.os.open(path, flags)


def succeeding_move(source: Path, destination: Path) -> None:
    """Move the lockfile as the real move does."""
    msrv_check.shutil.move(source, destination)


class FailOnceClock:
    """A clock that raises once and then returns a fixed time."""

    def __init__(self) -> None:
        """Record that no call has failed yet."""
        self.calls = 0

    def __call__(self) -> datetime.datetime:
        """Fail the first call; succeed on the retry."""
        self.calls += 1
        if self.calls == 1:
            raise OSError("simulated clock failure")
        return datetime.datetime(2026, 12, 27, 1, 30, 0, tzinfo=datetime.UTC)


def run_check(
    repo: Path, collaborators: msrv_check.Collaborators
) -> tuple[int, str, str]:
    """Run the command-line entry point in-process with injected collaborators."""
    out, err = io.StringIO(), io.StringIO()
    status = msrv_check.run_check(repo, collaborators, (out, err))
    return status, out.getvalue(), err.getvalue()


def test_a_missing_scratch_parent_exits_five_and_keeps_the_lockfile(
    tmp_path: Path,
) -> None:
    """A scratch directory that cannot be created reports setup, not a traceback."""
    repo = make_repo(tmp_path / "repo")
    missing = tmp_path / "missing"
    collaborators = msrv_check.Collaborators(
        runner=resolving_recorder, temp_dir=missing
    )

    status, _out, err = run_check(repo, collaborators)

    assert status == 5, "a scratch creation failure must exit 5"
    assert "cannot create a backup directory" in err, "the error must name the operation"
    assert str(missing) in err, "the error must name the scratch parent"
    assert "Traceback" not in err, "the boundary must report, not trace back"
    assert (repo / "Cargo.lock").read_text() == COMMITTED, (
        "the committed lockfile must be untouched when scratch cannot be created"
    )


@dataclasses.dataclass(frozen=True)
class SetupFailure:
    """One setup failure injected through a collaborator seam."""

    seam: str
    expected: str
    named: str


@pytest.mark.parametrize(
    "case",
    [
        SetupFailure("move", "cannot move", str(Path("Cargo.lock"))),
        SetupFailure("open_directory", "cannot open repository", "repo"),
    ],
    ids=["initial-move", "repository-open"],
)
def test_a_setup_operation_failure_exits_five_and_keeps_the_lockfile(
    tmp_path: Path, scratch_parent: Path, case: SetupFailure
) -> None:
    """A failed initial move or repository open exits 5 with the lockfile intact."""
    repo = make_repo(tmp_path / "repo")
    options: dict[str, typ.Any] = {
        "runner": resolving_recorder,
        "temp_dir": scratch_parent,
        "move": succeeding_move,
        "open_directory": succeeding_open,
    }
    options[case.seam] = failing_open if case.seam == "open_directory" else failing_move
    collaborators = msrv_check.Collaborators(**options)

    status, _out, err = run_check(repo, collaborators)

    assert status == 5, f"a failed {case.seam} must exit 5"
    assert case.expected in err, f"the error must name the {case.seam} operation"
    assert case.named in err, "the error must name the affected path or repository"
    assert "Traceback" not in err, "the boundary must report, not trace back"
    assert (repo / "Cargo.lock").read_text() == COMMITTED, (
        "the committed lockfile must stay intact after a setup failure"
    )
    assert not list(scratch_parent.iterdir()), "no scratch backup may remain"


def test_an_initial_record_failure_still_restores_and_exits_three(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """A record failure on the first attempt is retried, restored, and exits 3."""
    repo = make_repo(tmp_path / "repo")
    clock = FailOnceClock()
    collaborators = msrv_check.Collaborators(
        runner=resolving_recorder,
        temp_dir=scratch_parent,
        clock=clock,
        open_directory=succeeding_open,
    )

    status, _out, err = run_check(repo, collaborators)

    assert status == 3, "an initial record failure must still exit 3"
    assert "cannot write backup.txt" in err, "the error must name the record failure"
    assert clock.calls >= 2, "the record must be retried at cleanup"
    assert (repo / "Cargo.lock").read_text() == COMMITTED, (
        "the committed lockfile must be restored even when the first record failed"
    )
    backups = list(scratch_parent.iterdir())
    assert len(backups) == 1, "the backup directory must be retained and named"
    assert str(backups[0]) in err, "the diagnostic must name the retained backup"
    assert (backups[0] / "backup.txt").is_file(), (
        "the successful retry must leave a complete backup record"
    )
    assert (backups[0] / "Cargo.lock").read_text() == COMMITTED, (
        "the retained backup must hold the committed bytes"
    )


def test_a_restore_failure_takes_precedence_over_an_initial_record_failure(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """A failed restore after an initial record failure reports RestoreError first."""

    def blocked_copy(_backup: Path, destination: Path) -> None:
        raise OSError(f"simulated copy failure to {destination}")

    repo = make_repo(tmp_path / "repo")
    collaborators = msrv_check.Collaborators(
        runner=resolving_recorder,
        copy=blocked_copy,
        temp_dir=scratch_parent,
        clock=FailOnceClock(),
        open_directory=succeeding_open,
    )

    status, _out, err = run_check(repo, collaborators)

    assert status == 3, "a restore failure must exit 3"
    assert "cannot restore" in err, "the restore failure must be reported first"
    assert "simulated copy failure" in err, "the restore cause must be named"
    assert "cannot write backup.txt" not in err, (
        "the record failure must not hide the restore failure"
    )
    backups = list(scratch_parent.iterdir())
    assert len(backups) == 1, "the backup must be retained after a failed restore"
    assert str(backups[0]) in err, "the error must name the retained backup"
    assert (backups[0] / "Cargo.lock").read_text() == COMMITTED, (
        "the retained backup must keep the committed bytes"
    )
