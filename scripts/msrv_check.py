"""Check that the crate builds against a freshly resolved lockfile.

The committed ``Cargo.lock`` fixes the dependency resolution every local gate
and CI build uses. A downstream project ignores that lockfile and resolves its
own, so a new dependency release can break it without any check noticing.
This script moves the committed lockfile aside, resolves a new one with
Cargo's ``rust-version``-aware fallback resolver, builds every target and
feature with the chosen compiler, and attempts to restore the committed file
byte for byte after every run. If restoration fails or is interrupted, the
committed bytes stay in a retained backup directory named in the error, and a
generated or partial lockfile can remain at the repository path. If no lockfile
was committed and the generated one cannot be removed, the error names the file
left behind and no backup exists.

The compiler is the declared ``package.rust-version`` when the manifest
declares one; otherwise the script uses the channel pinned in
``rust-toolchain.toml`` and says so: the run is a fresh-resolution build on the
pinned channel, not a test of a declared minimum. ``RUSTFLAGS`` is emptied so
the repository's nightly-only Cargo flags cannot reach the chosen compiler.

A complete backup is accompanied by ``backup.txt``, naming its repository, run,
creation time, and digest, so a backup left by a terminating signal can be
found and verified. A run holds an exclusive advisory lock on the repository
directory, so a concurrent run for the same repository is refused with exit
``4`` before it changes the lockfile.

The check is adapted from ``leynos/pg-embed-setup-unpriv`` (ISC-licensed),
with the pinned-channel fallback and the compiler report added.

Examples
--------
>>> commands_for("nightly-2026-12-10")[1][:3]
['cargo', '+nightly-2026-12-10', 'generate-lockfile']
"""

from __future__ import annotations

import contextlib
import dataclasses
import datetime
import fcntl
import hashlib
import os
import shutil
import subprocess
import sys
import tempfile
import tomllib
import typing as typ
from pathlib import Path

#: Makes Cargo prefer dependency releases the declared version can build.
RESOLVER_VARIABLE: typ.Final = "CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS"

#: Signature of the function that runs one command in the repository.
Runner: typ.TypeAlias = typ.Callable[[list[str], Path], None]
#: Signature of the function that copies the backup over the lockfile path.
CopyFile: typ.TypeAlias = typ.Callable[[Path, Path], object]
#: Signature of the clock that stamps a backup's creation time.
Clock: typ.TypeAlias = typ.Callable[[], datetime.datetime]


class ManifestError(Exception):
    """Raised when a manifest or toolchain file cannot be read or understood."""


class RestoreError(Exception):
    """Raised when the committed lockfile cannot be restored; the backup stays."""


class RemovalError(Exception):
    """Raised when a generated lockfile cannot be removed; there is no backup."""


class RepoBusyError(Exception):
    """Raised when another run already holds the repository's lockfile lock."""


@dataclasses.dataclass(frozen=True)
class Compiler:
    """The compiler a run uses (``version``) and whether it was ``declared``."""

    version: str
    declared: bool


def read_text(path: Path, kind: str) -> str:
    """Return the UTF-8 text of ``path``, naming ``kind`` if it cannot be read."""
    try:
        return path.read_text(encoding="utf-8")
    except OSError as err:
        message = f"cannot read {kind} {path}: {err}"
        raise ManifestError(message) from err


def parse_toml(text: str, source: str) -> dict[str, typ.Any]:
    """Parse ``text`` as TOML, naming ``source`` on a grammar error."""
    try:
        return tomllib.loads(text)
    except tomllib.TOMLDecodeError as err:
        message = f"{source} is not valid TOML: {err}"
        raise ManifestError(message) from err


def parse_rust_version(text: str, source: str) -> str | None:
    """Return ``package.rust-version`` from manifest ``text``, or ``None``.

    Raises ``ManifestError`` when the manifest is not TOML or declares an
    unusable value.

    Examples
    --------
    >>> parse_rust_version('[package]\\nrust-version = "1.92"\\n', "Cargo.toml")
    '1.92'
    >>> parse_rust_version('[package]\\nname = "x"\\n', "Cargo.toml") is None
    True
    """
    package = parse_toml(text, source).get("package", {})
    version = package.get("rust-version")
    if version is None:
        return None
    if not isinstance(version, str) or not version:
        message = f"{source} declares an unusable package.rust-version"
        raise ManifestError(message)
    return version


def parse_channel(text: str, source: str) -> str:
    """Return the ``toolchain.channel`` pinned in ``source``, or raise."""
    toolchain = parse_toml(text, source).get("toolchain", {})
    channel = toolchain.get("channel")
    if not isinstance(channel, str) or not channel:
        message = f"{source} declares no toolchain.channel"
        raise ManifestError(message)
    return channel


def resolve_compiler(repo: Path, reader: typ.Callable[[Path, str], str] = read_text) -> Compiler:
    """Choose the declared ``rust-version``, else the pinned channel."""
    manifest_path = repo / "Cargo.toml"
    declared = parse_rust_version(reader(manifest_path, "manifest"), "Cargo.toml")
    if declared is not None:
        return Compiler(declared, declared=True)
    toolchain_path = repo / "rust-toolchain.toml"
    channel = parse_channel(reader(toolchain_path, "toolchain file"), str(toolchain_path))
    return Compiler(channel, declared=False)


def commands_for(version: str) -> list[list[str]]:
    """Return the install, lockfile-generation, and locked-check commands."""
    return [
        ["rustup", "toolchain", "install", version, "--profile", "minimal"],
        ["cargo", f"+{version}", "generate-lockfile"],
        ["cargo", f"+{version}", "check", "--locked", "--all-targets", "--all-features"],
    ]


#: Variables that select a compiler and would override `cargo +<version>`.
COMPILER_OVERRIDES: typ.Final = ("RUSTC", "CARGO_BUILD_RUSTC", "RUSTDOC", "CARGO_BUILD_RUSTDOC")
#: Encoded flags take precedence over ``RUSTFLAGS``, so they are dropped while
#: ``RUSTFLAGS`` is emptied to keep the repository's nightly-only flags away
#: from a declared stable compiler.
INHERITED_FLAG_VARIABLES: typ.Final = ("CARGO_ENCODED_RUSTFLAGS",)


def subprocess_environment(inherited: typ.Mapping[str, str]) -> dict[str, str]:
    """Return a copy of ``inherited`` with flags cleared, resolver set.

    ``RUSTFLAGS`` is emptied and ``CARGO_ENCODED_RUSTFLAGS`` dropped so an
    inherited value or the repository's own flags cannot reach the chosen
    compiler; compiler overrides are dropped because Cargo honours ``RUSTC``
    over ``+<version>``. :data:`RESOLVER_VARIABLE` is set for every command.
    """
    dropped = (*COMPILER_OVERRIDES, *INHERITED_FLAG_VARIABLES)
    kept = {key: value for key, value in inherited.items() if key not in dropped}
    return {**kept, RESOLVER_VARIABLE: "fallback", "RUSTFLAGS": ""}


def make_runner(
    inherited: typ.Mapping[str, str],
    execute: typ.Callable[..., object] = subprocess.run,
) -> Runner:
    """Return a :data:`Runner` running commands under the cleaned environment.

    ``execute`` has :func:`subprocess.run`'s shape; tests inject a recorder.
    """
    environment = subprocess_environment(inherited)

    def run(command: list[str], repo: Path) -> None:
        # The command is a fixed literal vector from `commands_for`; no
        # caller input reaches it and no shell is invoked.
        execute(command, cwd=repo, env=environment, check=True)  # noqa: S603

    return run


def run_in(command: list[str], repo: Path) -> None:
    """Run ``command`` in ``repo`` with the cleaned environment, failing loudly."""
    make_runner(os.environ)(command, repo)


def utc_now() -> datetime.datetime:
    """Return the current UTC time."""
    return datetime.datetime.now(datetime.UTC)


def record_backup(scratch: Path, repo: Path, backup: Path, clock: Clock = utc_now) -> None:
    """Record repository, run identity, creation time, and digest in ``backup.txt``."""
    digest = hashlib.sha256(backup.read_bytes()).hexdigest()
    created = clock().astimezone(datetime.UTC).isoformat(timespec="microseconds")
    record = (
        f"repository: {repo.resolve()}\n"
        f"run: {scratch.name}\n"
        f"created: {created}\n"
        f"digest: {digest}\n"
    )
    (scratch / "backup.txt").write_text(record, encoding="utf-8")


def remove_generated_lockfile(lockfile: Path) -> None:
    """Remove a generated lockfile when none was committed.

    Raises :class:`RemovalError` naming the file when it cannot be removed.
    """
    try:
        lockfile.unlink(missing_ok=True)
    except OSError as err:
        message = f"cannot remove generated {lockfile}: {err}"
        raise RemovalError(message) from err


def restore_committed_lockfile(lockfile: Path, backup: Path, copy: CopyFile) -> None:
    """Copy the backup over ``lockfile``, reporting failures and interruption.

    A directory at ``lockfile`` is refused before copying. A failed or
    interrupted copy can leave the destination missing, stale, or partial; the
    retained backup is the only complete copy, so the error names it.
    """
    if lockfile.is_dir():
        message = f"cannot restore {lockfile}: destination is a directory; original kept at {backup}"
        raise RestoreError(message)
    try:
        copy(backup, lockfile)
    except OSError as err:
        message = f"cannot restore {lockfile}; original kept at {backup}: {err}"
        raise RestoreError(message) from err
    except (KeyboardInterrupt, SystemExit) as err:
        message = (
            f"restoration of {lockfile} interrupted ({type(err).__name__}); "
            f"original kept at {backup}"
        )
        raise RestoreError(message) from err


@contextlib.contextmanager
def hold_repository_lock(repo: Path) -> typ.Iterator[None]:
    """Hold an exclusive advisory lock on ``repo``; the kernel drops it on exit.

    The real ``flock`` is deliberate: concurrency is exercised against a real
    temporary directory rather than a stand-in.
    """
    fd = os.open(repo, os.O_RDONLY)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as err:
            raise RepoBusyError(f"{repo} is locked by another run; lockfile not changed") from err
        yield
    finally:
        os.close(fd)


@dataclasses.dataclass(frozen=True)
class RestoreOptions:
    """How the backup is copied back, stamped, and where its scratch directory lives."""

    copy: CopyFile = shutil.copy2
    temp_dir: Path | None = None
    clock: Clock = utc_now


@contextlib.contextmanager
def moved_lockfile(repo: Path, options: RestoreOptions) -> typ.Iterator[tuple[Path, bool]]:
    """Move ``Cargo.lock`` into a scratch backup and restore or remove it later.

    Yields the scratch directory and whether a committed lockfile existed. A
    backup is kept and named only when restoring the committed file fails. The
    real repository path is used deliberately: only real directories exercise
    the move-and-restore ordering, while the copy and clock are injected.
    """
    lockfile = repo / "Cargo.lock"
    had_lockfile = lockfile.exists()
    scratch = Path(tempfile.mkdtemp(prefix="msrv-lockfile-", dir=options.temp_dir))
    backup = scratch / "Cargo.lock"
    if had_lockfile:
        shutil.move(lockfile, backup)
    try:
        yield scratch, had_lockfile
    finally:
        try:
            if had_lockfile:
                restore_committed_lockfile(lockfile, backup, options.copy)
            else:
                remove_generated_lockfile(lockfile)
        except BaseException:
            # A failed restore keeps its backup; a refused removal has none.
            if not had_lockfile:
                shutil.rmtree(scratch, ignore_errors=True)
            raise
        # Delete the backup only after restoration succeeds.
        shutil.rmtree(scratch, ignore_errors=True)


def check_fresh_resolution(
    repo: Path,
    runner: Runner = run_in,
    reader: typ.Callable[[Path, str], str] = read_text,
    options: RestoreOptions = RestoreOptions(),
) -> Compiler:
    """Build ``repo`` against a lockfile resolved without the committed one.

    The committed ``Cargo.lock`` is moved out before Cargo runs, so
    ``generate-lockfile`` cannot reuse its resolution; a complete backup is
    recorded in ``backup.txt``. Restoration is attempted after every run.
    """
    compiler = resolve_compiler(repo, reader)
    with hold_repository_lock(repo), moved_lockfile(repo, options) as (scratch, had_lockfile):
        if had_lockfile:
            record_backup(scratch, repo, scratch / "Cargo.lock", options.clock)
        for command in commands_for(compiler.version):
            runner(command, repo)
    return compiler


#: Streams that receive the success report and failure diagnostics.
Streams: typ.TypeAlias = tuple[typ.TextIO, typ.TextIO]


@dataclasses.dataclass(frozen=True)
class Collaborators:
    """The effects a check run depends on, each replaceable by a test."""

    runner: Runner = run_in
    reader: typ.Callable[[Path, str], str] = read_text
    copy: CopyFile = shutil.copy2
    temp_dir: Path | None = None
    clock: Clock = utc_now


def run_check(repo: Path, collaborators: Collaborators, streams: Streams) -> int:
    """Run the check for ``repo``, reporting to ``streams``'s out and err.

    Returns ``0`` on success, ``2`` for a manifest or toolchain problem, ``1``
    for a failed command, ``3`` when the lockfile cannot be restored or a
    generated lockfile cannot be removed, and ``4`` when another run already
    holds the repository lock, before anything is changed.
    """
    out, err = streams
    try:
        compiler = check_fresh_resolution(
            repo,
            collaborators.runner,
            collaborators.reader,
            RestoreOptions(collaborators.copy, collaborators.temp_dir, collaborators.clock),
        )
    except ManifestError as err_obj:
        err.write(f"msrv_check: {err_obj}\n")
        return 2
    except subprocess.CalledProcessError as err_obj:
        err.write(f"msrv_check: {' '.join(err_obj.cmd)} failed with {err_obj.returncode}\n")
        return 1
    except (RestoreError, RemovalError) as err_obj:
        err.write(f"msrv_check: {err_obj}\n")
        return 3
    except RepoBusyError as err_obj:
        err.write(f"msrv_check: {err_obj}\n")
        return 4
    if compiler.declared:
        out.write(f"msrv_check: using the declared package.rust-version {compiler.version}\n")
    else:
        out.write(
            f"msrv_check: no package.rust-version is declared; using the pinned channel "
            f"{compiler.version} from rust-toolchain.toml (fresh-resolution build, "
            f"not a declared minimum supported Rust version)\n"
        )
    out.write("msrv_check: built every target and feature against a fresh lockfile; Cargo.lock restored\n")
    return 0


def main() -> int:
    """Check the repository at the current directory."""
    return run_check(Path.cwd(), Collaborators(), (sys.stdout, sys.stderr))


if __name__ == "__main__":
    raise SystemExit(main())
