"""Process-level tests for the dependency-boundary gate.

These run ``scripts/check-boundary.sh`` as a process with a stub ``CARGO_DENY``
executable supplied through its ``CARGO_DENY`` environment variable. They
assert the gate's exit-code contract: the accepted controls pass, the rejected
controls fail with status 2 and an ``error[banned]`` diagnostic naming the
banned package, a missing tool exits 1, and any unexpected status fails the
gate.
"""

from __future__ import annotations

import os
import subprocess
import typing as typ
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parents[2]
SCRIPT_PATH = REPO_ROOT / "scripts" / "check-boundary.sh"
DENIED_PACKAGE = "regorus"


def write_stub(directory: Path, name: str, body: str) -> Path:
    """Create an executable stub command in ``directory``."""
    path = directory / name
    path.write_text(body)
    path.chmod(0o755)
    return path


STUB_BODY = """#!/bin/sh
set -eu
manifest=""
for arg in "$@"; do
  if [ "${previous:-}" = "--manifest-path" ]; then
    manifest="$arg"
  fi
  previous="$arg"
done
case "$manifest" in
  *tests/boundary-controls/direct/*|*tests/boundary-controls/transitive/*|*tests/boundary-controls/optional/*)
    case "${STUB_REJECT_STATUS:-2}" in
      2)
        echo "error[banned]: direct dependency 'regorus' is banned" >&2
        exit 2
        ;;
      *)
        echo "unexpected stub rejection status" >&2
        exit "${STUB_REJECT_STATUS}"
        ;;
    esac
    ;;
esac
if [ "${STUB_ACCEPT_STATUS:-0}" != "0" ]; then
  echo "unexpected stub acceptance failure" >&2
  exit "${STUB_ACCEPT_STATUS}"
fi
echo "ok"
exit 0
"""


@pytest.fixture
def stub_bin(tmp_path: Path) -> typ.Iterator[Path]:
    """A directory holding the stub ``cargo-deny`` executable."""
    directory = tmp_path / "bin"
    directory.mkdir()
    write_stub(directory, "cargo-deny-stub", STUB_BODY)
    yield directory


def run_gate(
    stub_bin: Path, **env_overrides: str
) -> subprocess.CompletedProcess[str]:
    """Run the boundary gate with the stub on ``CARGO_DENY``."""
    env = {
        **os.environ,
        "CARGO_DENY": str(stub_bin / "cargo-deny-stub"),
        **env_overrides,
    }
    return subprocess.run(
        ["bash", str(SCRIPT_PATH)],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )


def test_the_stub_accepts_and_rejects_the_expected_controls(
    stub_bin: Path,
) -> None:
    """Accept and reject: exit 0 with each expected outcome reported."""
    result = run_gate(stub_bin)

    assert result.returncode == 0, f"the gate must pass: {result.stderr!r}"
    for name in ("repository", "direct", "transitive", "optional", "dev-only"):
        assert f"ok   {name} " in result.stdout, (
            f"the gate must report the {name} control as expected"
        )
    assert "ok   direct rejected" in result.stdout, "the direct control must be rejected"
    assert "ok   repository accepted" in result.stdout, (
        "the repository manifest must be accepted"
    )
    assert "boundary check ok" in result.stdout, "the gate must report its outcome"


def test_a_rejection_without_the_banned_diagnostic_fails(
    stub_bin: Path,
) -> None:
    """A rejected control needs status 2 and ``error[banned]``; a different status fails."""
    result = run_gate(stub_bin, STUB_REJECT_STATUS="1")

    assert result.returncode == 1, f"an unexpected rejection status must fail: {result!r}"
    assert "FAIL direct" in result.stderr, "the gate must name the failing control"
    assert "boundary check FAILED" in result.stderr, "the gate must report failure"


def test_an_unexpected_acceptance_failure_fails_the_gate(
    stub_bin: Path,
) -> None:
    """An accepted control that exits non-zero fails the gate."""
    result = run_gate(stub_bin, STUB_ACCEPT_STATUS="1")

    assert result.returncode == 1, f"an acceptance failure must fail the gate: {result!r}"
    assert "FAIL repository" in result.stderr, "the gate must name the failing control"
    assert "boundary check FAILED" in result.stderr, "the gate must report failure"


def test_a_missing_tool_exits_one(tmp_path: Path) -> None:
    """A missing ``cargo-deny`` exits 1 with an install message."""
    missing = tmp_path / "no-such-cargo-deny"
    env = {**os.environ, "CARGO_DENY": str(missing)}

    result = subprocess.run(
        ["bash", str(SCRIPT_PATH)],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )

    assert result.returncode == 1, f"a missing tool must exit 1: {result!r}"
    assert "cargo-deny is required" in result.stderr, (
        "the diagnostic must name the missing tool"
    )
    assert "Traceback" not in result.stderr, "the gate must not trace back"


def test_the_makefile_registers_this_suite() -> None:
    """``make test-scripts`` runs this file, so the boundary suite cannot be dropped."""
    makefile = (REPO_ROOT / "Makefile").read_text()
    assert "scripts/tests/test_check_boundary.py" in makefile, (
        "the boundary process tests must be listed in SCRIPT_TESTS"
    )
