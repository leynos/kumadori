"""Check that the crate builds against a freshly resolved lockfile.

The committed ``Cargo.lock`` fixes the dependency resolution every local gate
and CI build uses. A downstream project ignores that lockfile and resolves its
own, so a new dependency release can break it without any check noticing.
This script moves the committed lockfile aside, resolves a new one with
Cargo's ``rust-version``-aware fallback resolver, builds every target and
feature with the chosen compiler, and restores the committed file byte for
byte on every exit path.

The compiler is the declared ``package.rust-version`` when the manifest
declares one. Kumadori is a library that has not yet promised a minimum
supported Rust version (MSRV), so until it does the script uses the channel
pinned in ``rust-toolchain.toml`` and says so: the run is a fresh-resolution
build on the pinned channel, not a test of a declared minimum.

The check is adapted from ``leynos/pg-embed-setup-unpriv`` (ISC-licensed),
with the pinned-channel fallback and the compiler report added.

Examples
--------
>>> commands_for("nightly-2026-12-10")[1][:3]
['cargo', '+nightly-2026-12-10', 'generate-lockfile']
"""

from __future__ import annotations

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


class ManifestError(Exception):
    """Raised when a manifest or toolchain file cannot be read or understood."""


class Compiler:
    """The compiler a run uses and why it was chosen.

    Attributes
    ----------
    version:
        The toolchain Cargo is asked for with ``+<version>``.
    declared:
        ``True`` when ``package.rust-version`` named the compiler, ``False``
        when the pinned channel was used instead.
    """

    def __init__(self, version: str, declared: bool) -> None:
        """Record the chosen compiler and whether the manifest declared it."""
        self.version = version
        self.declared = declared

    def report(self) -> str:
        """Describe the choice for the run's output."""
        if self.declared:
            return f"using the declared package.rust-version {self.version}"
        return (
            f"no package.rust-version is declared; using the pinned channel "
            f"{self.version} from rust-toolchain.toml (fresh-resolution build, "
            f"not a declared minimum supported Rust version)"
        )


def read_text(path: Path, kind: str) -> str:
    """Return the text of ``path``.

    Raises
    ------
    ManifestError
        When the file cannot be read.
    """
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
    """Return the ``toolchain.channel`` pinned in rust-toolchain.toml.

    Raises
    ------
    ManifestError
        When the file names no channel.
    """
    toolchain = parse_toml(text, source).get("toolchain", {})
    channel = toolchain.get("channel")
    if not isinstance(channel, str) or not channel:
        message = f"{source} declares no toolchain.channel"
        raise ManifestError(message)
    return channel


def resolve_compiler(
    repo: Path,
    reader: typ.Callable[[Path, str], str] = read_text,
) -> Compiler:
    """Choose the compiler: the declared ``rust-version``, else the pinned channel."""
    manifest_path = repo / "Cargo.toml"
    declared = parse_rust_version(reader(manifest_path, "manifest"), "Cargo.toml")
    if declared is not None:
        return Compiler(declared, declared=True)
    toolchain_path = repo / "rust-toolchain.toml"
    channel = parse_channel(reader(toolchain_path, "toolchain file"), str(toolchain_path))
    return Compiler(channel, declared=False)


def commands_for(version: str) -> list[list[str]]:
    """Return the commands that install, resolve and build at ``version``."""
    return [
        ["rustup", "toolchain", "install", version, "--profile", "minimal"],
        ["cargo", f"+{version}", "generate-lockfile"],
        ["cargo", f"+{version}", "check", "--locked", "--all-targets", "--all-features"],
    ]


#: Variables that select a compiler and would override `cargo +<version>`.
COMPILER_OVERRIDES: typ.Final = ("RUSTC", "CARGO_BUILD_RUSTC", "RUSTDOC", "CARGO_BUILD_RUSTDOC")

#: Variables that replace the repository's own Cargo configuration flags.
INHERITED_FLAG_VARIABLES: typ.Final = ("RUSTFLAGS",)


def subprocess_environment(inherited: typ.Mapping[str, str]) -> dict[str, str]:
    """Return the environment a check command runs in.

    An inherited ``RUSTFLAGS`` is dropped, not blanked: Cargo selects one
    rustflags source, and an inherited value would replace both the
    repository's ``.cargo/config.toml`` flags and the development flags the
    Makefile uses. The resolver variable is set for every command; only
    ``generate-lockfile`` reads it. An inherited compiler override is dropped:
    Cargo honours ``RUSTC`` over the ``+<version>`` toolchain, so a newer
    compiler in the caller's environment would let the check pass on code the
    chosen version cannot build.
    """
    dropped = (*COMPILER_OVERRIDES, *INHERITED_FLAG_VARIABLES)
    kept = {key: value for key, value in inherited.items() if key not in dropped}
    return {**kept, RESOLVER_VARIABLE: "fallback"}


def run_in(command: list[str], repo: Path) -> None:
    """Run one command in ``repo`` under `subprocess_environment`, failing loudly."""
    environment = subprocess_environment(os.environ)
    subprocess.run(command, cwd=repo, env=environment, check=True)  # noqa: S603


def check_fresh_resolution(
    repo: Path,
    runner: Runner = run_in,
    reader: typ.Callable[[Path, str], str] = read_text,
) -> Compiler:
    """Build ``repo`` against a lockfile resolved without the committed one.

    The committed ``Cargo.lock`` is restored whatever happens: byte-identical
    when it existed, and absent when it did not. Returns the compiler used.
    """
    compiler = resolve_compiler(repo, reader)
    lockfile = repo / "Cargo.lock"
    had_lockfile = lockfile.exists()
    with tempfile.TemporaryDirectory() as scratch:
        backup = Path(scratch) / "Cargo.lock"
        if had_lockfile:
            shutil.copy2(lockfile, backup)
        try:
            for command in commands_for(compiler.version):
                runner(command, repo)
        finally:
            if had_lockfile:
                shutil.copy2(backup, lockfile)
            else:
                lockfile.unlink(missing_ok=True)
    return compiler


def main() -> int:
    """Check the repository at the current directory; return the exit code.

    A manifest or toolchain problem is reported on stderr with exit code 2,
    and a failed command propagates as exit code 1.
    """
    try:
        compiler = check_fresh_resolution(Path.cwd())
    except ManifestError as err:
        sys.stderr.write(f"msrv_check: {err}\n")
        return 2
    except subprocess.CalledProcessError as err:
        sys.stderr.write(f"msrv_check: {' '.join(err.cmd)} failed with {err.returncode}\n")
        return 1
    sys.stdout.write(f"msrv_check: {compiler.report()}\n")
    sys.stdout.write("msrv_check: built every target and feature against a fresh lockfile; Cargo.lock restored\n")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
