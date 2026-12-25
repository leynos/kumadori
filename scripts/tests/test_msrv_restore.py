"""Restoration-failure tests for the fresh-resolution check's lockfile backup.

The check moves the committed ``Cargo.lock`` out of the repository before
Cargo resolves a fresh one. If copying it back fails, the backup must still
exist and be named, so a local lockfile change is never lost to temporary
directory cleanup.
"""

from __future__ import annotations

import importlib.util
import io
import sys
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


def make_repo(root: Path) -> Path:
    """Write a manifest, toolchain file and committed lockfile into ``root``."""
    (root / "Cargo.toml").write_text('[package]\nname = "x"\nversion = "0.1.0"\n')
    (root / "rust-toolchain.toml").write_text(f'[toolchain]\nchannel = "{CHANNEL}"\n')
    (root / "Cargo.lock").write_text("committed\n")
    return root


class DirectoryBlocker:
    """A runner that replaces the lockfile path with an empty directory."""

    def __call__(self, command: list[str], repo: Path) -> None:
        """Record the command, write a resolved lockfile, then make it a directory."""
        target = repo / "Cargo.lock"
        if "generate-lockfile" in command:
            if target.is_file():
                target.unlink()
            target.mkdir()


def test_a_failed_restore_keeps_the_backup_and_names_it(tmp_path: Path) -> None:
    """When the copy back fails, the only copy of the committed lockfile survives."""
    repo = make_repo(tmp_path)

    with pytest.raises(msrv_check.RestoreError) as caught:
        msrv_check.check_fresh_resolution(repo, DirectoryBlocker())

    message = str(caught.value)
    assert "destination is a directory" in message, (
        "the error must name the directory destination"
    )
    backup = Path(message.split("original kept at ", 1)[1].split(": ", 1)[0])
    assert backup.is_file(), "the backup must survive a failed restoration"
    assert backup.read_text() == "committed\n", "the backup must hold the committed bytes"
    assert (tmp_path / "Cargo.lock").is_dir(), "the destination must stay as it was found"


def test_a_failed_restore_exits_with_three_and_names_the_backup(tmp_path: Path) -> None:
    """The entry point reports a restoration failure distinctly from a build failure."""
    repo = make_repo(tmp_path)
    out = io.StringIO()
    err = io.StringIO()

    status = msrv_check.run_check(repo, DirectoryBlocker(), msrv_check.read_text, (out, err))

    assert status == 3, "a failed restoration must exit 3"
    assert "original kept at" in err.getvalue(), "the error must name the retained backup"
