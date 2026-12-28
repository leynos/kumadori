#!/usr/bin/env bash
# Dependency-boundary gate: prove `deny.toml` accepts the library and rejects
# the banned packages, while development dependencies stay excluded.
#
# The check runs `cargo deny --offline check bans` against the repository and
# against the controls under `tests/boundary-controls/`. A control is a minimal
# crate with an empty `src/lib.rs` that reaches a local package named
# `regorus`: `direct` depends on it normally, `transitive` reaches it through
# another local crate, `optional` depends on it through a non-default feature,
# and `dev-only` uses it only as a development dependency. `deny.toml` enables
# every feature, so `optional` must be rejected.
#
# Expected results:
#   repository  accepted (exit 0)
#   direct      rejected (exit 2, `error[banned]` naming the package)
#   transitive  rejected (exit 2, `error[banned]` naming the package)
#   optional    rejected (exit 2, `error[banned]` naming the package)
#   dev-only    accepted (exit 0)
#
# A missing tool, a manifest error, or any other exit status is a failure of
# the gate, never a pass: rejection is recognised only by exit status 2 and the
# `error[banned]` text naming the package.

set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$REPO_ROOT"
CARGO_DENY="${CARGO_DENY:-cargo-deny}"
DENIED_PACKAGE="regorus"

if ! command -v "$CARGO_DENY" >/dev/null 2>&1; then
    echo "cargo-deny is required to check the dependency boundary; install it with: cargo binstall cargo-deny" >&2
    exit 1
fi

FAILED=0
OUTPUT_DIR="$(mktemp -d)"
trap 'rm -rf "$OUTPUT_DIR"' EXIT

run_check() { # name manifest expected status_description
    local name="$1" manifest="$2" expected="$3" description="$4"
    local log="$OUTPUT_DIR/$name.log" status=0
    "$CARGO_DENY" --manifest-path "$manifest" --offline check bans >"$log" 2>&1 || status=$?
    if [[ "$expected" == "accept" ]]; then
        if [[ "$status" -eq 0 ]]; then
            echo "ok   $name accepted ($description)"
        else
            echo "FAIL $name should be accepted ($description), exit $status" >&2
            tail -20 "$log" >&2
            FAILED=1
        fi
    else
        if [[ "$status" -eq 2 ]] && grep -q "error\[banned\]" "$log" \
            && grep -q "$DENIED_PACKAGE" "$log"; then
            echo "ok   $name rejected ($description)"
        else
            echo "FAIL $name should be rejected with error[banned] naming $DENIED_PACKAGE ($description), exit $status" >&2
            tail -20 "$log" >&2
            FAILED=1
        fi
    fi
}

run_check "repository" "$REPO_ROOT/Cargo.toml" accept "the kumadori package's normal closure"
run_check "direct" "$REPO_ROOT/tests/boundary-controls/direct/Cargo.toml" reject "a direct normal dependency on $DENIED_PACKAGE"
run_check "transitive" "$REPO_ROOT/tests/boundary-controls/transitive/Cargo.toml" reject "a transitive normal dependency on $DENIED_PACKAGE"
run_check "optional" "$REPO_ROOT/tests/boundary-controls/optional/Cargo.toml" reject "an optional normal dependency on $DENIED_PACKAGE enabled by a non-default feature"
run_check "dev-only" "$REPO_ROOT/tests/boundary-controls/dev-only/Cargo.toml" accept "a development-only dependency on $DENIED_PACKAGE"

if [[ "$FAILED" -ne 0 ]]; then
    echo "boundary check FAILED" >&2
    exit 1
fi
echo "boundary check ok"
