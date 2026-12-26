"""Check that the crate builds against a freshly resolved lockfile.

The script moves ``Cargo.lock`` aside, resolves a fresh lockfile with Cargo's
``rust-version``-aware fallback resolver, builds every target and feature,
and restores the committed bytes after every run. A failed restore or
``backup.txt`` record keeps and names the backup; a generated or partial
lockfile can remain, and an unremovable one with no backup is named.

The compiler is ``package.rust-version`` when declared, else the channel in
``rust-toolchain.toml`` (not a declared minimum); ``RUSTFLAGS`` is emptied. A
complete backup carries ``backup.txt`` with repository, run, created time, and
digest. An exclusive lock refuses a concurrent run with exit ``4`` before
changing the lockfile. Adapted from ``leynos/pg-embed-setup-unpriv`` (ISC)
with the compiler report.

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
#: Signature of the function that moves the lockfile into the backup.
MoveFile: typ.TypeAlias = typ.Callable[[Path, Path], object]
#: Signature of the function that copies the backup over the lockfile path.
CopyFile: typ.TypeAlias = typ.Callable[[Path, Path], object]
#: Signature of the clock that stamps a backup's creation time.
Clock: typ.TypeAlias = typ.Callable[[], datetime.datetime]


class ManifestError(Exception):
    """Raised when a manifest or toolchain file cannot be read or understood."""


class RestoreError(Exception):
    """Raised when the committed lockfile cannot be restored; the backup stays."""


class RecordError(Exception):
    """Raised when ``backup.txt`` cannot be written; the backup stays."""


class RemovalError(Exception):
    """Raised when a generated lockfile cannot be removed; there is no backup."""


class CommandStartError(Exception):
    """Raised when a required command cannot be started."""


class RepoBusyError(Exception):
    """Raised when another run already holds the repository's lockfile lock."""


@dataclasses.dataclass(frozen=True)
class Compiler:
    """The compiler a run uses (``version``) and whether it was ``declared``."""

    version: str
    declared: bool


def compiler_report(compiler: Compiler) -> str:
    """Return the success report naming the chosen compiler."""
    if compiler.declared:
        return f"msrv_check: using the declared package.rust-version {compiler.version}\n"
    return (
        f"msrv_check: no package.rust-version is declared; using the pinned channel "
        f"{compiler.version} from rust-toolchain.toml (fresh-resolution build, "
        f"not a declared minimum supported Rust version)\n"
    )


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
        raise ManifestError(f"{source} is not valid TOML: {err}") from err


def parse_rust_version(text: str, source: str) -> str | None:
    """Return ``package.rust-version`` from manifest ``text``, or ``None``.

    Raises ``ManifestError`` if the manifest is not TOML or is unusable.

    Examples
    --------
    >>> parse_rust_version('[package]\\nrust-version = "1.92"\\n', "Cargo.toml")
    '1.92'
    """
    package = parse_toml(text, source).get("package", {})
    version = package.get("rust-version")
    if version is None:
        return None
    if not isinstance(version, str) or not version:
        raise ManifestError(f"{source} declares an unusable package.rust-version")
    return version


def parse_channel(text: str, source: str) -> str:
    """Return the ``toolchain.channel`` pinned in ``source``, or raise."""
    toolchain = parse_toml(text, source).get("toolchain", {})
    channel = toolchain.get("channel")
    if not isinstance(channel, str) or not channel:
        raise ManifestError(f"{source} declares no toolchain.channel")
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
#: Encoded flags override emptied ``RUSTFLAGS``; dropped for stable compilers.
INHERITED_FLAG_VARIABLES: typ.Final = ("CARGO_ENCODED_RUSTFLAGS",)


def subprocess_environment(inherited: typ.Mapping[str, str]) -> dict[str, str]:
    """Return ``inherited`` with flags cleared and ``RESOLVER_VARIABLE`` set."""
    dropped = (*COMPILER_OVERRIDES, *INHERITED_FLAG_VARIABLES)
    kept = {key: value for key, value in inherited.items() if key not in dropped}
    return {**kept, RESOLVER_VARIABLE: "fallback", "RUSTFLAGS": ""}


def make_runner(
    inherited: typ.Mapping[str, str],
    execute: typ.Callable[..., object] = subprocess.run,
) -> Runner:
    """Return a :data:`Runner`; ``execute`` has ``subprocess.run``'s shape."""
    environment = subprocess_environment(inherited)

    def run(command: list[str], repo: Path) -> None:
        # Fixed literal vector from `commands_for`; no caller input or shell.
        try:
            execute(command, cwd=repo, env=environment, check=True)  # noqa: S603
        except OSError as err:
            program = command[0] if command else "command"
            detail = f"cannot start {program}: {err}; check the installation"
            raise CommandStartError(detail) from err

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
        f"repository: {repo.resolve()}\nrun: {scratch.name}\n"
        f"created: {created}\ndigest: {digest}\n"
    )
    temp = scratch / "backup.txt.tmp"
    temp.write_text(record, encoding="utf-8")
    temp.replace(scratch / "backup.txt")


def remove_generated_lockfile(lockfile: Path) -> None:
    """Remove a generated lockfile; raise :class:`RemovalError` naming it on failure."""
    try:
        lockfile.unlink(missing_ok=True)
    except OSError as err:
        raise RemovalError(f"cannot remove generated {lockfile}: {err}") from err


def restore_committed_lockfile(lockfile: Path, backup: Path, copy: CopyFile) -> None:
    """Copy the backup over ``lockfile``; failures name the retained backup."""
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
def hold_repository_lock(repo: Path) -> typ.Generator[None, None, None]:
    """Hold an exclusive advisory lock on ``repo``; real ``flock``, kernel-released."""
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
    """How the backup is moved, copied, stamped, and where its scratch directory lives."""

    copy: CopyFile = shutil.copy2
    temp_dir: Path | None = None
    clock: Clock = utc_now
    move: MoveFile = shutil.move


def _completed_move(lockfile: Path, backup: Path, scratch: Path) -> bool:
    """Whether a move completed or the original left its path after moving."""
    if not backup.exists():
        return False
    if (scratch / "backup.txt").is_file():
        return True
    return not lockfile.exists()


@dataclasses.dataclass(frozen=True)
class LockfileBackup:
    """Where the pre-run lockfile was moved and what was committed."""

    lockfile: Path
    backup: Path
    scratch: Path
    had_lockfile: bool


def _settle_lockfile(backup: LockfileBackup, repo: Path, options: RestoreOptions) -> None:
    """Restore, remove, or discard the lockfile backup after the run."""
    if not backup.had_lockfile:
        try:
            remove_generated_lockfile(backup.lockfile)
        finally:
            shutil.rmtree(backup.scratch, ignore_errors=True)
        return
    if not _completed_move(backup.lockfile, backup.backup, backup.scratch):
        shutil.rmtree(backup.scratch, ignore_errors=True)
        return
    record_failure: RecordError | None = None
    if not (backup.scratch / "backup.txt").is_file():
        try:
            record_backup(backup.scratch, repo, backup.backup, options.clock)
        except OSError as err:
            message = f"cannot write backup.txt in {backup.scratch}; original kept at {backup.backup}: {err}"
            record_failure = RecordError(message)
    # A failed restore names the retained backup and takes precedence over a
    # record failure; it raises before the scratch directory is removed.
    restore_committed_lockfile(backup.lockfile, backup.backup, options.copy)
    if record_failure is not None:
        raise record_failure
    shutil.rmtree(backup.scratch, ignore_errors=True)


@contextlib.contextmanager
def moved_lockfile(repo: Path, options: RestoreOptions) -> typ.Generator[tuple[Path, bool], None, None]:
    """Move ``Cargo.lock`` to a scratch backup and restore or remove it later.

    Yields the scratch directory and whether a committed lockfile existed; move
    and record are protected together. The real path exercises move ordering.
    """
    lockfile = repo / "Cargo.lock"
    scratch = Path(tempfile.mkdtemp(prefix="msrv-lockfile-", dir=options.temp_dir))
    backup = LockfileBackup(lockfile, scratch / "Cargo.lock", scratch, lockfile.exists())
    try:
        if backup.had_lockfile:
            options.move(lockfile, backup.backup)
            record_backup(scratch, repo, backup.backup, options.clock)
        yield scratch, backup.had_lockfile
    finally:
        _settle_lockfile(backup, repo, options)


def check_fresh_resolution(
    repo: Path,
    runner: Runner = run_in,
    reader: typ.Callable[[Path, str], str] = read_text,
    options: RestoreOptions = RestoreOptions(),
) -> Compiler:
    """Build ``repo`` against a lockfile resolved without the committed one.

    ``Cargo.lock`` moves out first; ``backup.txt`` records it; restore follows.
    """
    compiler = resolve_compiler(repo, reader)
    with hold_repository_lock(repo), moved_lockfile(repo, options):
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

    Returns 0 (success), 1 (command failure), 2 (manifest/toolchain),
    3 (recovery or record failure), or 4 (repository locked).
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
    except CommandStartError as err_obj:
        err.write(f"msrv_check: {err_obj}\n")
        return 1
    except (RestoreError, RecordError, RemovalError) as err_obj:
        err.write(f"msrv_check: {err_obj}\n")
        return 3
    except RepoBusyError as err_obj:
        err.write(f"msrv_check: {err_obj}\n")
        return 4
    out.write(compiler_report(compiler))
    out.write("msrv_check: built every target and feature against a fresh lockfile; Cargo.lock restored\n")
    return 0


def main() -> int:
    """Check the repository at the current directory."""
    return run_check(Path.cwd(), Collaborators(), (sys.stdout, sys.stderr))


if __name__ == "__main__":
    raise SystemExit(main())
