"""Restoration-failure tests for the fresh-resolution check's lockfile backup.

The check moves the committed ``Cargo.lock`` out of the repository before
Cargo resolves a fresh one. If copying it back fails or is interrupted, the
backup must still exist and be named, and a generated or partial lockfile can
remain at the repository path. If no lockfile was committed and the generated
one cannot be removed, the error names the file left behind and claims no
backup.
"""

from __future__ import annotations

import hashlib
import importlib.util
import io
import sys
import tempfile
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
    (root / "Cargo.toml").write_text('[package]\nname = "x"\nversion = "0.1.0"\n')
    (root / "rust-toolchain.toml").write_text(f'[toolchain]\nchannel = "{CHANNEL}"\n')
    if committed:
        (root / "Cargo.lock").write_text("committed\n")
    return root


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
        message = f"simulated copy failure from {backup} to {destination}"
        raise OSError(message)


class InterruptedCopy:
    """A copy stand-in interrupted part-way through, as by Ctrl-C."""

    def __call__(self, backup: Path, destination: Path) -> None:
        """Leave a partial destination and raise the interruption."""
        destination.write_text("partial")
        raise KeyboardInterrupt


class InterruptedRunner(ResolvingRecorder):
    """A runner interrupted during the build, after resolving a lockfile."""

    def __call__(self, command: list[str], repo: Path) -> None:
        """Resolve the lockfile, then raise the interruption on the check."""
        super().__call__(command, repo)
        if "check" in command:
            raise KeyboardInterrupt


def backup_named_in(message: str) -> Path:
    """The backup path the error message names after ``original kept at``."""
    return Path(message.split("original kept at ", 1)[1].split(": ", 1)[0])


def test_a_directory_destination_keeps_the_backup_and_names_it(tmp_path: Path) -> None:
    """When the destination is a directory, the committed lockfile survives."""
    repo = make_repo(tmp_path)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, DirectoryBlocker())

    message = str(caught.value)
    assert "destination is a directory" in message, (
        "the error must name the directory destination"
    )
    backup = backup_named_in(message)
    assert backup.is_file(), "the backup must survive a failed restoration"
    assert backup.read_text() == "committed\n", "the backup must hold the committed bytes"
    assert (tmp_path / "Cargo.lock").is_dir(), "the destination must stay as it was found"


def test_an_interrupted_runner_restores_and_removes_the_backup(
    tmp_path: Path,
) -> None:
    """A KeyboardInterrupt during the build restores the file and keeps nothing."""
    repo = make_repo(tmp_path)

    with pytest.raises(KeyboardInterrupt):
        msrv_check.check_fresh_resolution(repo, InterruptedRunner())

    assert (repo / "Cargo.lock").read_text() == "committed\n", (
        "a runner interruption must still restore the committed lockfile"
    )
    scratch = Path(tempfile.gettempdir()).glob("msrv-lockfile-*")
    leftovers = [
        path
        for path in scratch
        if (path / "backup.txt").exists()
        and str(tmp_path.resolve()) in (path / "backup.txt").read_text(encoding="utf-8")
    ]
    assert not leftovers, "no scratch backup for this repository may remain"


def test_a_complete_backup_records_repository_and_digest(tmp_path: Path) -> None:
    """A backup left by a terminating signal can be verified from backup.txt."""
    repo = make_repo(tmp_path)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, DirectoryBlocker())

    backup = backup_named_in(str(caught.value))
    record = (backup.parent / "backup.txt").read_text(encoding="utf-8")
    expected = hashlib.sha256(b"committed\n").hexdigest()
    assert f"repository: {tmp_path.resolve()}\n" in record, (
        "the record must name the repository the backup belongs to"
    )
    assert f"digest: {expected}\n" in record, "the record must carry the backup digest"
    assert hashlib.sha256(backup.read_bytes()).hexdigest() == expected, (
        "the recorded digest must match the backup bytes"
    )


@pytest.mark.parametrize(
    ("copy_stand_in", "expected", "destination_after"),
    [
        (FailingCopy(), "simulated copy failure", "resolved\n"),
        (InterruptedCopy(), "interrupted (KeyboardInterrupt)", "partial"),
    ],
    ids=["copy-failure", "interrupted-copy"],
)
def test_a_failed_or_interrupted_copy_keeps_the_backup_and_names_it(
    tmp_path: Path,
    copy_stand_in: object,
    expected: str,
    destination_after: str,
) -> None:
    """A copy that raises or is interrupted leaves the backup and the destination."""
    repo = make_repo(tmp_path)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(
            repo, ResolvingRecorder(), copy=copy_stand_in
        )

    message = str(caught.value)
    assert expected in message, "the error must name the failure or interruption"
    backup = backup_named_in(message)
    assert backup.is_file(), "the backup must survive a failed or interrupted copy"
    assert backup.read_text() == "committed\n", "the backup must hold the committed bytes"
    assert (tmp_path / "Cargo.lock").read_text() == destination_after, (
        "the destination must hold what the failed or interrupted copy left"
    )


@pytest.mark.parametrize(
    ("committed", "collaborators", "expected"),
    [
        (True, msrv_check.Collaborators(runner=DirectoryBlocker()), "destination is a directory"),
        (
            True,
            msrv_check.Collaborators(runner=ResolvingRecorder(), copy=FailingCopy()),
            "simulated copy failure",
        ),
        (
            True,
            msrv_check.Collaborators(runner=ResolvingRecorder(), copy=InterruptedCopy()),
            "interrupted",
        ),
        (False, msrv_check.Collaborators(runner=DirectoryBlocker()), "cannot remove generated"),
    ],
    ids=["directory-destination", "copy-failure", "interrupted-copy", "removal-failure"],
)
def test_a_recovery_failure_exits_with_three(
    tmp_path: Path,
    committed: bool,
    collaborators: msrv_check.Collaborators,
    expected: str,
) -> None:
    """Every recovery failure exits 3 with its cause; only a backup names one."""
    repo = make_repo(tmp_path, committed=committed)
    out = io.StringIO()
    err = io.StringIO()

    status = msrv_check.run_check(repo, collaborators, (out, err))

    assert status == 3, "a recovery failure must exit 3"
    assert expected in err.getvalue(), "the error must name the failure"
    has_backup = committed
    assert ("original kept at" in err.getvalue()) is has_backup, (
        "a backup is named only when a committed lockfile existed"
    )
