"""Restoration and backup-record failure tests for the lockfile backup.

When copying the committed ``Cargo.lock`` back fails, or its ``backup.txt``
record cannot be written, the backup survives and the error names it; a
generated or partial lockfile can remain. With none committed, an unremovable
generated lockfile is named and no backup is claimed. These are unit tests with
injected seams; ``test_msrv_process.py`` runs the script as a process.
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


def resolving_recorder(command: list[str], repo: Path) -> None:
    """Write the resolved lockfile when Cargo resolves."""
    if "generate-lockfile" in command:
        (repo / "Cargo.lock").write_text("resolved\n")


def directory_blocker(command: list[str], repo: Path) -> None:
    """Replace the lockfile path with an empty directory after resolving."""
    if "generate-lockfile" in command:
        target = repo / "Cargo.lock"
        if target.is_file():
            target.unlink()
        target.mkdir()


def failing_copy(backup: Path, destination: Path) -> None:
    """Raise the failure a full or read-only filesystem would give."""
    raise OSError(f"simulated copy failure from {backup} to {destination}")


def interrupted_copy(backup: Path, destination: Path) -> None:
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


def failing_clock() -> datetime.datetime:
    """Raise the failure of an unusable system clock."""
    raise OSError("simulated clock failure")


def interrupted_runner(command: list[str], repo: Path) -> None:
    """Resolve the lockfile, then raise the interruption on the check."""
    resolving_recorder(command, repo)
    if "check" in command:
        raise KeyboardInterrupt


def failing_check(command: list[str], repo: Path) -> None:
    """Resolve the lockfile, then fail the check."""
    resolving_recorder(command, repo)
    if "check" in command:
        raise msrv_check.subprocess.CalledProcessError(1, command)


class WhileResolving:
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
        resolving_recorder(command, repo)


@dataclasses.dataclass(frozen=True)
class RecoveryCase:
    """One recovery failure: whether a lockfile existed and what it reports."""

    committed: bool
    runner: object
    copy: object
    expected: str
    clock: object = msrv_check.utc_now


def backup_named_in(message: str) -> Path:
    """The backup path the error message names after ``original kept at``."""
    return Path(message.split("original kept at ", 1)[1].split(": ", 1)[0])


def test_a_directory_destination_keeps_the_backup_and_names_it(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """When the destination is a directory, the committed lockfile survives."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, directory_blocker, options=options)

    message = str(caught.value)
    assert "destination is a directory" in message, "the error must name the directory destination"
    assert (tmp_path / "Cargo.lock").is_dir(), "the destination must stay as it was found"
    assert backup_named_in(message).read_text() == "committed\n", "the backup must hold the bytes"


def test_an_interrupted_runner_restores_and_removes_the_backup(
    tmp_path: Path, scratch_parent: Path
) -> None:
    """A KeyboardInterrupt during the build restores the file and keeps nothing."""
    repo = make_repo(tmp_path / "repo")
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent)

    with pytest.raises(KeyboardInterrupt):
        msrv_check.check_fresh_resolution(repo, interrupted_runner, options=options)

    assert (repo / "Cargo.lock").read_text() == "committed\n", (
        "a runner interruption must still restore the committed lockfile"
    )
    assert not list(scratch_parent.iterdir()), "no scratch backup may remain"


CREATED = datetime.datetime(2026, 12, 26, 1, 30, 0, tzinfo=datetime.UTC)


def test_a_complete_backup_records_repository_and_digest(tmp_path: Path, scratch_parent: Path) -> None:
    """A backup left by a terminating signal can be verified from backup.txt."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent, clock=lambda: CREATED)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, directory_blocker, options=options)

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
        (failing_copy, "simulated copy failure", "resolved\n"),
        (interrupted_copy, "interrupted (KeyboardInterrupt)", "partial"),
    ],
    ids=["copy-failure", "interrupted-copy"],
)
def test_a_failed_or_interrupted_copy_keeps_the_backup_and_names_it(
    tmp_path: Path, scratch_parent: Path, case: tuple[object, str, str]
) -> None:
    """A copy that raises or is interrupted leaves the backup and the destination."""
    copy, expected, destination_after = case
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(copy=copy, temp_dir=scratch_parent)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, resolving_recorder, options=options)

    message = str(caught.value)
    assert expected in message, "the error must name the failure or interruption"
    assert backup_named_in(message).read_text() == "committed\n", "the backup keeps the bytes"
    assert (tmp_path / "Cargo.lock").read_text() == destination_after, "the destination must match"


@pytest.mark.parametrize(
    "case",
    [
        RecoveryCase(True, directory_blocker, msrv_check.shutil.copy2, "destination is a directory"),
        RecoveryCase(True, resolving_recorder, failing_copy, "simulated copy failure"),
        RecoveryCase(True, resolving_recorder, interrupted_copy, "interrupted"),
        RecoveryCase(False, directory_blocker, msrv_check.shutil.copy2, "cannot remove generated"),
        RecoveryCase(
            True, resolving_recorder, msrv_check.shutil.copy2, "cannot write backup.txt", failing_clock
        ),
    ],
    ids=["directory-destination", "copy-failure", "interrupted-copy", "removal-failure", "record-failure"],
)
def test_a_recovery_failure_exits_with_three(
    tmp_path: Path, scratch_parent: Path, case: RecoveryCase
) -> None:
    """Every recovery failure exits 3 with its cause; only a backup names one."""
    repo = make_repo(tmp_path, committed=case.committed)
    out, err = io.StringIO(), io.StringIO()
    collaborators = msrv_check.Collaborators(
        runner=case.runner, copy=case.copy, temp_dir=scratch_parent, clock=case.clock
    )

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
        msrv_check.check_fresh_resolution(repo, failing_check, options=options)

    runner = resolving_recorder
    msrv_check.check_fresh_resolution(repo, runner, options=options)

    assert (repo / "Cargo.lock").read_text() == "committed\n", "the next run must restore it"
    assert not list(scratch_parent.iterdir()), "no scratch backup may remain"


def test_moved_lockfile_restores_the_committed_lockfile(tmp_path: Path, scratch_parent: Path) -> None:
    """The context manager moves the lockfile aside and restores it on exit."""
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(temp_dir=scratch_parent)

    with msrv_check.moved_lockfile(repo, options) as (scratch, had_lockfile):
        assert had_lockfile, "the committed lockfile must be reported"
        assert not (repo / "Cargo.lock").exists(), "the committed lockfile must be moved aside"
        (repo / "Cargo.lock").write_text("resolved\n")
        assert (scratch / "Cargo.lock").read_text() == "committed\n", (
            "the backup must hold the committed bytes"
        )

    assert (repo / "Cargo.lock").read_text() == "committed\n", "the committed lockfile must return"
    assert not scratch.exists(), "the scratch backup must be removed after restoration"


@pytest.mark.parametrize(
    ("move", "error"),
    [(interrupted_move, KeyboardInterrupt), (partial_move, msrv_check.SetupError)],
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
        copy=failing_copy, temp_dir=scratch_parent, move=interrupted_move
    )

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, options=options)

    backup = backup_named_in(str(caught.value))
    assert backup.read_text() == "committed\n", "the moved backup must survive the failed restore"
    assert (backup.parent / "backup.txt").is_file(), "the interrupted move must still be recorded"


@pytest.mark.parametrize(
    "case",
    [
        (msrv_check.shutil.copy2, msrv_check.RecordError, "cannot write backup.txt"),
        (failing_copy, msrv_check.RestoreError, "simulated copy failure"),
    ],
    ids=["record-failure", "restore-failure-precedence"],
)
def test_a_failed_backup_record_is_visible_and_restore_failure_takes_precedence(
    tmp_path: Path, scratch_parent: Path, case: tuple[object, type[Exception], str]
) -> None:
    """A record failure is typed; a failed restore still names the retained backup."""
    copy, raised, expected = case
    repo = make_repo(tmp_path)
    options = msrv_check.RestoreOptions(
        copy=copy, temp_dir=scratch_parent, clock=failing_clock
    )

    with pytest.raises(raised) as caught:
        msrv_check.check_fresh_resolution(repo, resolving_recorder, options=options)

    message = str(caught.value)
    assert expected in message, "the error must name the failure"
    backup = backup_named_in(message)
    assert backup.read_text() == "committed\n", "the backup must survive"
    assert not (backup.parent / "backup.txt").exists(), "no record may be claimed"
    restored = (repo / "Cargo.lock").exists()
    assert restored is (raised is msrv_check.RecordError), "only a successful restore returns it"


def test_moved_lockfile_removes_a_generated_lockfile(tmp_path: Path, scratch_parent: Path) -> None:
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
