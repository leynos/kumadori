"""Restoration-failure tests for the fresh-resolution check's lockfile backup.

The check moves the committed ``Cargo.lock`` out of the repository before
Cargo resolves a fresh one. If copying it back fails or is interrupted, the
backup must still exist and be named, and a generated or partial lockfile can
remain at the repository path. If no lockfile was committed and the generated
one cannot be removed, the error names the file left behind and claims no
backup.
"""

from __future__ import annotations

import dataclasses
import datetime
import hashlib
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


def make_repo(root: Path, committed: bool = True) -> Path:
    """Write a manifest, toolchain file and optional committed lockfile."""
    root.mkdir(parents=True, exist_ok=True)
    (root / "Cargo.toml").write_text('[package]\nname = "x"\nversion = "0.1.0"\n')
    (root / "rust-toolchain.toml").write_text(f'[toolchain]\nchannel = "{CHANNEL}"\n')
    if committed:
        (root / "Cargo.lock").write_text("committed\n")
    return root


@pytest.fixture
def scratch_parent(tmp_path: Path) -> typ.Iterator[Path]:
    """A test-owned scratch parent, removed after the test even on failure."""
    parent = tmp_path / "scratch"
    parent.mkdir()
    yield parent
    shutil.rmtree(parent, ignore_errors=True)


class ResolvingRecorder:
    """A runner that writes a resolved lockfile on ``generate-lockfile``."""

    def __call__(self, command: list[str], repo: Path) -> None:
        """Write the resolved lockfile when Cargo resolves."""
        if "generate-lockfile" in command:
            (repo / "Cargo.lock").write_text("resolved\n")


class DirectoryBlocker(ResolvingRecorder):
    """A runner that replaces the lockfile path with an empty directory."""

    def __call__(self, command: list[str], repo: Path) -> None:
        """Write a resolved lockfile, then make the path a directory instead."""
        target = repo / "Cargo.lock"
        if "generate-lockfile" in command:
            if target.is_file():
                target.unlink()
            target.mkdir()


class FailingCopy:
    """A copy stand-in that fails as a read-only filesystem would."""

    def __call__(self, backup: Path, destination: Path) -> None:
        """Raise the failure a full or read-only filesystem would give."""
        raise OSError(f"simulated copy failure from {backup} to {destination}")


class InterruptedCopy:
    """A copy stand-in interrupted part-way through, as by Ctrl-C."""

    def __call__(self, backup: Path, destination: Path) -> None:
        """Leave a partial destination and raise the interruption."""
        destination.write_text("partial")
        raise KeyboardInterrupt


def interrupted_move(source: Path, destination: Path) -> None:
    """Move the lockfile, then interrupt before the backup is recorded."""
    msrv_check.shutil.move(source, destination)
    raise KeyboardInterrupt


def partial_move(source: Path, destination: Path) -> None:
    """Write a partial backup, then fail while the original remains in place."""
    Path(destination).write_bytes(source.read_bytes()[:1])
    raise OSError("simulated move failure")


class InterruptedRunner(ResolvingRecorder):
    """A runner interrupted during the build, after resolving a lockfile."""

    def __call__(self, command: list[str], repo: Path) -> None:
        """Resolve the lockfile, then raise the interruption on the check."""
        super().__call__(command, repo)
        if "check" in command:
            raise KeyboardInterrupt


class FailingCheck(ResolvingRecorder):
    """A runner whose locked check fails, as a failing build would."""

    def __call__(self, command: list[str], repo: Path) -> None:
        """Resolve the lockfile, then fail the check."""
        super().__call__(command, repo)
        if "check" in command:
            raise msrv_check.subprocess.CalledProcessError(1, command)


class WhileResolving(ResolvingRecorder):
    """A runner that acts while Cargo.lock is moved aside and the lock is held."""

    def __init__(self, during: typ.Callable[[Path], None]) -> None:
        """Remember the action to run once, on ``generate-lockfile``."""
        self.during = during
        self.lockfile_seen: list[bool] = []
        self.ran = False

    def __call__(self, command: list[str], repo: Path) -> None:
        """Act between the move and the resolve, then let the resolve happen."""
        if "generate-lockfile" in command and not self.ran:
            self.ran = True
            self.lockfile_seen.append((repo / "Cargo.lock").exists())
            self.during(repo)
            self.lockfile_seen.append((repo / "Cargo.lock").exists())
        super().__call__(command, repo)


@dataclasses.dataclass(frozen=True)
class CopyCase:
    """A failing or interrupted copy and the destination state it leaves."""

    copy: object
    expected: str
    destination_after: str


@dataclasses.dataclass(frozen=True)
class RecoveryCase:
    """One recovery failure: whether a lockfile existed and what it reports."""

    committed: bool
    runner: object
    copy: object
    expected: str


def backup_named_in(message: str) -> Path:
    """The backup path the error message names after ``original kept at``."""
    return Path(message.split("original kept at ", 1)[1].split(": ", 1)[0])


def test_a_directory_destination_keeps_the_backup_and_names_it(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """When the destination is a directory, the committed lockfile survives."""
    repo = make_repo(tmp_path)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(
            repo, DirectoryBlocker(), options=msrv_check.RestoreOptions(temp_dir=scratch_parent)
        )

    message = str(caught.value)
    assert "destination is a directory" in message, "the error must name the directory destination"
    backup = backup_named_in(message)
    assert backup.is_file(), "the backup must survive a failed restoration"
    assert backup.read_text() == "committed\n", "the backup must hold the committed bytes"
    assert (tmp_path / "Cargo.lock").is_dir(), "the destination must stay as it was found"


def test_an_interrupted_runner_restores_and_removes_the_backup(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """A KeyboardInterrupt during the build restores the file and keeps nothing."""
    repo = make_repo(tmp_path / "repo")

    with pytest.raises(KeyboardInterrupt):
        msrv_check.check_fresh_resolution(
            repo, InterruptedRunner(), options=msrv_check.RestoreOptions(temp_dir=scratch_parent)
        )

    assert (repo / "Cargo.lock").read_text() == "committed\n", (
        "a runner interruption must still restore the committed lockfile"
    )
    assert not list(scratch_parent.iterdir()), "no scratch backup may remain"


CREATED = datetime.datetime(2026, 12, 26, 1, 30, 0, tzinfo=datetime.UTC)


def test_a_complete_backup_records_repository_and_digest(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """A backup left by a terminating signal can be verified from backup.txt."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent, clock=lambda: CREATED)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, DirectoryBlocker(), options=options)

    backup = backup_named_in(str(caught.value))
    record = (backup.parent / "backup.txt").read_text(encoding="utf-8")
    expected = hashlib.sha256(b"committed\n").hexdigest()
    assert f"repository: {tmp_path.resolve()}\n" in record, "the record must name the repository"
    assert f"run: {backup.parent.name}\n" in record, "the record must carry the run directory name"
    assert f"created: {CREATED.isoformat(timespec='microseconds')}\n" in record, "exact created time"
    assert f"digest: {expected}\n" in record, "the record must carry the backup digest"
    assert hashlib.sha256(backup.read_bytes()).hexdigest() == expected, "the digest must match"


@pytest.mark.parametrize(
    "case",
    [
        CopyCase(FailingCopy(), "simulated copy failure", "resolved\n"),
        CopyCase(InterruptedCopy(), "interrupted (KeyboardInterrupt)", "partial"),
    ],
    ids=["copy-failure", "interrupted-copy"],
)
def test_a_failed_or_interrupted_copy_keeps_the_backup_and_names_it(
    tmp_path: Path, scratch_parent: Path, case: CopyCase
) -> None:
    """A copy that raises or is interrupted leaves the backup and the destination."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(copy=case.copy, temp_dir=scratch_parent)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, ResolvingRecorder(), options=options)

    message = str(caught.value)
    assert case.expected in message, "the error must name the failure or interruption"
    backup = backup_named_in(message)
    assert backup.is_file(), "the backup must survive a failed or interrupted copy"
    assert backup.read_text() == "committed\n", "the backup must hold the committed bytes"
    assert (tmp_path / "Cargo.lock").read_text() == case.destination_after, "the destination must match"


@pytest.mark.parametrize(
    "case",
    [
        RecoveryCase(True, DirectoryBlocker(), msrv_check.shutil.copy2, "destination is a directory"),
        RecoveryCase(True, ResolvingRecorder(), FailingCopy(), "simulated copy failure"),
        RecoveryCase(True, ResolvingRecorder(), InterruptedCopy(), "interrupted"),
        RecoveryCase(False, DirectoryBlocker(), msrv_check.shutil.copy2, "cannot remove generated"),
    ],
    ids=["directory-destination", "copy-failure", "interrupted-copy", "removal-failure"],
)
def test_a_recovery_failure_exits_with_three(
    tmp_path: Path, scratch_parent: Path, case: RecoveryCase
) -> None:
    """Every recovery failure exits 3 with its cause; only a backup names one."""
    repo = make_repo(tmp_path, committed=case.committed)
    out, err = io.StringIO(), io.StringIO()
    collaborators = msrv_check.Collaborators(runner=case.runner, copy=case.copy, temp_dir=scratch_parent)

    status = msrv_check.run_check(repo, collaborators, (out, err))

    assert status == 3, "a recovery failure must exit 3"
    assert case.expected in err.getvalue(), "the error must name the failure"
    assert ("original kept at" in err.getvalue()) is case.committed, "only a backup is named"


def test_a_concurrent_run_is_refused_before_it_changes_the_lockfile(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """A second run for the same repository exits 4 and leaves Cargo.lock alone."""
    repo = make_repo(tmp_path)
    out, err = io.StringIO(), io.StringIO()
    statuses: list[int] = []

    def fail_if_run(_command: list[str], _repo: Path) -> None:
        raise AssertionError("a refused run must not run any command")

    def run_a_second_check(same_repo: Path) -> None:
        collaborators = msrv_check.Collaborators(runner=fail_if_run, temp_dir=scratch_parent)
        statuses.append(msrv_check.run_check(same_repo, collaborators, (out, err)))

    runner = WhileResolving(run_a_second_check)
    first = msrv_check.Collaborators(runner=runner, temp_dir=scratch_parent)
    status = msrv_check.run_check(repo, first, (io.StringIO(), io.StringIO()))

    assert status == 0, "the first run must succeed"
    assert statuses == [4], "the concurrent run must be refused with exit 4"
    assert "locked by another run" in err.getvalue(), "the refusal must name the lock"
    assert runner.lockfile_seen == [False, False], "the refused run must not touch Cargo.lock"
    assert (repo / "Cargo.lock").read_text() == "committed\n", "the first run must restore it"
    assert not list(scratch_parent.iterdir()), "no scratch backup may remain"


def test_a_failed_run_releases_the_repository_lock(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """After the lock holder exits, the next run can take the lock and work."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent)

    with pytest.raises(msrv_check.subprocess.CalledProcessError):
        msrv_check.check_fresh_resolution(repo, FailingCheck(), options=options)

    runner = ResolvingRecorder()
    msrv_check.check_fresh_resolution(repo, runner, options=options)

    assert (repo / "Cargo.lock").read_text() == "committed\n", "the next run must restore it"
    assert not list(scratch_parent.iterdir()), "no scratch backup may remain"


def test_moved_lockfile_restores_the_committed_lockfile(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """The context manager moves the lockfile aside and restores it on exit."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent)

    with msrv_check.moved_lockfile(repo, options) as (scratch, had_lockfile):
        assert had_lockfile, "the committed lockfile must be reported"
        assert not (repo / "Cargo.lock").exists(), "the committed lockfile must be moved aside"
        assert (scratch / "Cargo.lock").read_text() == "committed\n", (
            "the backup must hold the committed bytes"
        )
        (repo / "Cargo.lock").write_text("resolved\n")

    assert (repo / "Cargo.lock").read_text() == "committed\n", "the committed lockfile must return"
    assert not scratch.exists(), "the scratch backup must be removed after restoration"


@pytest.mark.parametrize(
    ("move", "error"),
    [(interrupted_move, KeyboardInterrupt), (partial_move, OSError)],
    ids=["interrupted-after-move", "failed-with-partial-backup"],
)
def test_a_move_that_does_not_complete_keeps_the_original_lockfile(
    tmp_path: Path, scratch_parent: Path, move: object, error: type[BaseException]
) -> None:
    """An interrupted or failed move leaves the original and removes scratch."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent, move=move)

    with pytest.raises(error):
        msrv_check.check_fresh_resolution(repo, options=options)

    assert (repo / "Cargo.lock").read_text() == "committed\n", "the original must remain intact"
    assert not list(scratch_parent.iterdir()), "no scratch backup may remain"


def test_an_interrupted_move_whose_restore_fails_keeps_a_recorded_backup(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """A failed restore after an interrupted move keeps the backup and its record."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(
        copy=FailingCopy(), temp_dir=scratch_parent, move=interrupted_move
    )

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, options=options)

    backup = backup_named_in(str(caught.value))
    assert backup.read_text() == "committed\n", "the moved backup must survive the failed restore"
    assert (backup.parent / "backup.txt").is_file(), "the interrupted move must still be recorded"


def test_moved_lockfile_removes_a_generated_lockfile(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """With no committed lockfile, the generated one is removed on exit."""
    repo = make_repo(tmp_path, committed=False)
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent)

    with msrv_check.moved_lockfile(repo, options) as (scratch, had_lockfile):
        assert not had_lockfile, "no committed lockfile must be reported"
        (repo / "Cargo.lock").write_text("resolved\n")

    assert not (repo / "Cargo.lock").exists(), "the generated lockfile must be removed"
    assert not scratch.exists(), "the empty scratch directory must be removed"


def test_hold_repository_lock_refuses_a_second_holder(tmp_path: Path) -> None:
    """A second holder of the repository lock is refused with RepoBusyError."""
    with msrv_check.hold_repository_lock(tmp_path):
        with pytest.raises(msrv_check.RepoBusyError, match="locked by another run"):
            with msrv_check.hold_repository_lock(tmp_path):
                pass
