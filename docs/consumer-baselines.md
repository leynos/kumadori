# Consumer baselines

Status: Draft v0.1 for review. Date: 2026-12-24.

Audience: Kumadori maintainers, reviewers of the
[technical design](kumadori-design.md) and [roadmap](roadmap.md), and
integrators of Netsuke and Diapason.

This document is the current register of the consumer sources the design relies
on. The design's own Table 1 pinned sources on 2026-12-14 and remains the
historical record of the design-time evidence; this register records the
refreshed pins read at the start of roadmap step 1.1 and the corrected state of
each cited programme item. Every commit identifier is spelled in full, and a
tracker body, which can change, records the time it was retrieved.

Refresh this register whenever a consumer baseline moves or a cited programme
item changes state. Section 5 gives the commands.

## 1. Baseline register

The register is a finite set of baselines, each identified by a stable
identifier. The design-time column holds the pin the design relied on; the
refreshed column holds the pin read on 2026-12-24 at the start of the step 1.1
implementation. Section 1.1 of the plan keeps both sets, because the design
footnotes must remain resolvable.

### 1.1. Consumer baselines

These are the baselines a corpus case may name. Their `kind` field is one of
the three baseline kinds the corpus model admits: a `default-branch` commit, an
`open-pull-request` commit, or a `tracker` issue with its retrieval time.

<!-- corpus-register-table: start -->

| ID                     | Consumer | Repository       | Kind                | Design-time pin                            | Refreshed pin                               | Inspected  | Licence    |
| ---------------------- | -------- | ---------------- | ------------------- | ------------------------------------------ | ------------------------------------------- | ---------- | ---------- |
| `netsuke-main`         | netsuke  | `leynos/netsuke` | `default-branch`    | `5ab9ea9c2345952b8efe1c3bf17d2caed54d4c38` | `707f8514710884918cbcc45b35799c61ea7da370`  | 2026-12-24 | ISC        |
| `diapason-main`        | diapason | `leynos/vtcode`  | `default-branch`    | `4a6c3d0a733ad801d7c624a6af9151d5dd93188c` | `a37de93a0ce319632f2090d45f39459f1c16cbd7`  | 2026-12-24 | Apache-2.0 |
| `diapason-prototype`   | diapason | `leynos/vtcode`  | `open-pull-request` | `32a7ee70e764c5b6ef6338644ea320af995ff565` | `32a7ee70e764c5b6ef6338644ea320af995ff565`  | 2026-12-24 | Apache-2.0 |
| `netsuke-tracker-1104` | netsuke  | `leynos/netsuke` | `tracker`           | issue #1104, read 2026-12-14               | issue #1104, retrieved 2026-12-24T19:25:53Z | 2026-12-24 | ISC        |

_Table 1: Consumer baseline register._[^1][^2][^3][^4]

<!-- corpus-register-table: end -->

The Netsuke repository is ISC-licensed and `leynos/vtcode` is Apache-2.0 (its
root `Cargo.toml` states `MIT OR Apache-2.0` for the Diapason packages). No
consumer fixture, code, schema, or test table was copied into Kumadori; the
corpus inputs are authored for Kumadori. The short attributed quotations in §2
and §4 (the RFC and ADR status lines and the consumer `rust-toolchain.toml`
files) are the verbatim excerpts the plan requires for the evidence-state rule
and compiler record (`D3`, `EP-M1`), not copied fixtures. See the licence note
in the [developer guide](developers-guide.md#shared-conformance-corpus).

### 1.2. Non-consumer sources cited by the design

These pin the documentation and upstream comparison sources the design
footnotes name. They are not corpus baselines.

| Source                    | Repository                                  | Design-time pin                            | Refreshed pin                              | Inspected  | Kind             | Licence       |
| ------------------------- | ------------------------------------------- | ------------------------------------------ | ------------------------------------------ | ---------- | ---------------- | ------------- |
| Kumadori repository       | `leynos/kumadori`                           | `ce3f47ea3913fc97dc8be3169d95657551db1e20` | `7f367dab99ea1618703ec357bbddfd6374bde795` | 2026-12-24 | `default-branch` | ISC           |
| df12 documentation skills | `leynos/df12-documentation-skills`          | `2aa55237cdb7c81b1056a15dffff36260d9a28bd` | `4cc2e484c5bfacae62d7b246a0f6c8a550576b16` | 2026-12-24 | `default-branch` | ISC           |
| df12 documentation style  | `leynos/agent-helper-scripts` (style guide) | `826ba3803b1d750d5c26d410ed254996fb9d9f16` | `7d85120d70c6329881fc6db1541e9f248bf8bec1` | 2026-12-24 | `default-branch` | none declared |
| Brush parser candidate    | `reubeno/brush`                             | unpinned (design links the repository)     | `e998e37c27703bb6ff94b48b659109c5bff1e9a6` | 2026-12-24 | `default-branch` | MIT           |
| `mvdan/sh` reference      | `mvdan/sh`                                  | unpinned (design links the repository)     | `47f4f9c1243cffaa06495a5f3a22ea4aa4f30c36` | 2026-12-24 | `default-branch` | BSD-3-Clause  |

_Table 2: Documentation and upstream sources the design cites._

The imported [documentation style guide](documentation-style-guide.md) matches
the `documentation-library/documentation-style-guide.md` file at
`826ba3803b1d750d5c26d410ed254996fb9d9f16` byte for byte (SHA-256
`e15cde24fa50f7af73bc9fae8753fb5f9c4be5ccceb7e3aef44ef5841131e7ee`). At the
refreshed head `7d85120d70c6329881fc6db1541e9f248bf8bec1` the source file has
since gained an "Amendment and supersession" section and is 1087 lines long.

### 1.3. Moving references cited by the design

`leynos/vtcode` pull requests and issues the design cites are not fixed
sources. Their state on 2026-12-24 is:

| Reference         | Repository       | State at retrieval     | Head or last update                        | Title                                                                          |
| ----------------- | ---------------- | ---------------------- | ------------------------------------------ | ------------------------------------------------------------------------------ |
| Pull request #296 | `leynos/vtcode`  | open, draft            | `c66f3d5e54811f80cdb15db28be34aeda6cab226` | Isolate policy worker deadlines in nextest (1.1.1)                             |
| Issue #322        | `leynos/vtcode`  | open                   | updated 2026-12-12T10:04:12Z               | Return a stable policy-worker fault if the host blocks wait-timeout signalling |
| Pull request #348 | `leynos/vtcode`  | open, draft            | `2c44a12dde5c7bf6511356275dcfe77ff572daa1` | fix(policy): wait on individual worker descriptors in Linux sandboxes          |
| Pull request #372 | `leynos/vtcode`  | open, draft (see §2.3) | `32a7ee70e764c5b6ef6338644ea320af995ff565` | feat(policy): validate delegated product default replacements                  |
| Issue #1104       | `leynos/netsuke` | open                   | updated 2026-11-05T21:51:01Z               | Implement RFC 0036: harmonize shell parsing and verification                   |

_Table 3: Moving references and their state at retrieval._

### 1.4. Observation kinds and permitted requirements

The closed set of observation kinds the corpus manifest may use, and the
requirements each kind may witness. A kind outside this table is rejected when
the manifest loads.

<!-- corpus-observation-kinds: start -->

| Observation kind                 | Permitted requirements |
| -------------------------------- | ---------------------- |
| `source-bytes-preserved`         | R1, R6                 |
| `argument-boundaries-preserved`  | R1                     |
| `occurrence-provenance-recorded` | R1                     |
| `syntactic-role-reported`        | R1, R2                 |
| `unresolved-region-reported`     | R2, R5                 |
| `possible-effect-retained`       | R2                     |
| `context-field-unknown-retained` | R3                     |
| `dependency-identity-reported`   | R3                     |
| `no-subject-execution`           | R4                     |
| `limit-exhaustion-reported`      | R4, R5                 |
| `invalid-input-rejected`         | R5                     |
| `protected-content-withheld`     | R5                     |
| `edit-refused`                   | R6                     |
| `untouched-bytes-preserved`      | R6                     |
| `ownership-separated`            | R7                     |
| `dependency-closure-excludes`    | R7                     |

_Table 7: Closed set of observation kinds and the requirements they may
witness._

<!-- corpus-observation-kinds: end -->

### 1.5. Corpus register and traceability matrix

These two tables are rendered from the corpus at `tests/corpus/baselines.toml`
and `tests/corpus/manifest.toml` and compared cell by cell with this document
by the corpus contract tests (`L-2`). Edit the corpus, not these tables, and
regenerate them from the validated manifest.

<!-- corpus-rendered-register: start -->

| ID                     | Consumer | Repository       | Kind              | Pin                                           | Inspected  |
| ---------------------- | -------- | ---------------- | ----------------- | --------------------------------------------- | ---------- |
| `netsuke-main`         | netsuke  | `leynos/netsuke` | default-branch    | `707f8514710884918cbcc45b35799c61ea7da370`    | 2026-12-24 |
| `diapason-main`        | diapason | `leynos/vtcode`  | default-branch    | `a37de93a0ce319632f2090d45f39459f1c16cbd7`    | 2026-12-24 |
| `diapason-prototype`   | diapason | `leynos/vtcode`  | open-pull-request | `32a7ee70e764c5b6ef6338644ea320af995ff565`    | 2026-12-24 |
| `netsuke-tracker-1104` | netsuke  | `leynos/netsuke` | tracker           | `issue #1104, retrieved 2026-12-24T19:25:53Z` | 2026-12-24 |

_Table 8: Corpus baseline register rendered from `baselines.toml`._

<!-- corpus-rendered-register: end -->

<!-- corpus-traceability-matrix: start -->

| Consumer | R1                                                                                                                                                                                                | R2                                                                                                                                                                                                                    | R3                                                           | R4                                                              | R5                                                        | R6                                                                                             | R7                                                     |
| -------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------ | --------------------------------------------------------------- | --------------------------------------------------------- | ---------------------------------------------------------------------------------------------- | ------------------------------------------------------ |
| netsuke  | netsuke-r1-active-backslash-marker, netsuke-r1-command-list-eval, netsuke-r1-composed-fragments, netsuke-r1-direct-argv, netsuke-r1-glob-backslash, netsuke-r1-stages, netsuke-r1-transport-bytes | netsuke-r2-ansi-c-string, netsuke-r2-backtick-quote, netsuke-r2-case-pattern, netsuke-r2-comment-boundary, netsuke-r2-dynamic-eval, netsuke-r2-hash-in-word, netsuke-r2-heredoc-delimiter, netsuke-r2-pending-heredoc | netsuke-r3-posix-list-gap                                    | netsuke-r4-eval-nesting                                         | netsuke-r5-failure-attribution                            | netsuke-r6-heredoc-active-backslash, netsuke-r6-heredoc-marker, netsuke-r6-ordered-replacement | netsuke-r7-advisory-lint, netsuke-r7-programme-tracker |
| diapason | diapason-r1-empty-argument, diapason-r1-non-utf-8-argument, diapason-r1-redirection                                                                                                               | diapason-r2-uncalled-function, diapason-r2-unknown-status                                                                                                                                                             | diapason-r3-snapshot-divergence, diapason-r3-unknown-context | diapason-r4-nested-substitution, diapason-r4-oversize-prototype | diapason-r5-canary-withheld, diapason-r5-incomplete-input | waiver                                                                                         | diapason-r7-prototype-crate                            |

_Table 9: Traceability matrix of counting cases and waivers per consumer and
requirement._

<!-- corpus-traceability-matrix: end -->

## 2. Cited programme items

### 2.1. Netsuke RFC 0036 and ADR 0043

At both the design pin and the refreshed pin,
`docs/rfcs/rfc-0036-shell-parsing-and-verified-transformations.md` is
byte-identical and its status line (line 6) reads verbatim:

```plaintext
- **Status:** Proposed
```

`docs/adrs/adr-0043-consolidated-structured-command-execution-contract.md` is
also byte-identical at both pins; its Status section (lines 3–11) reads
verbatim:

```plaintext
## Status

Accepted. The structured-command amendments share one execution contract:
relative stream paths resolve against the block's resolved `cwd`; absolute
`cwd` is rejected; the ephemeral `capture_stdout` and the named
`stdout: { env: NAME }` capture remain distinct facilities; and the per-stage
`temp_dir` environment binding and the secure-temporary working directory
remain distinct facilities that may combine. The consolidated surface reserves
manifest-format minor version `1.1.0`.
```

Under the evidence-state rule, a document citation against a default-branch
baseline is `proposed` whatever its own status line says; the ADR's own status
`Accepted` is recorded here so an accepted design record and a proposed RFC
stay distinguishable.

### 2.2. Netsuke tracker #1104 and its child issues

Tracker #1104 is OPEN, last updated 2026-11-05T21:51:01Z; its body was read at
2026-12-24T19:25:53Z. The body states that RFC 0036 was merged to `main` as
`bf7f9e8ccd0188ebb69ed6e282f4d8639866e769` (pull request #1074) and that "RFC
acceptance establishes follow-up work; it does not complete it". The RFC's own
status line still reads `Proposed`.

All nine child issues are OPEN and were last updated 2026-11-05: `#1090`
(SP-01), `#1091` (SP-02), `#1092` (SP-03), `#1093` (SP-04), `#1094` (SP-05),
`#1095` (SP-06), `#1096` (SP-07), `#1097` (SP-08), and `#1098` (SP-09). The
five architecture decision record (ADR) issues the tracker raises are also OPEN:
`#1099` (parser and dialect selection), `#1100` (admission and contextual
encoding), `#1101` (interpreter trust and transport), `#1102` (proof
architecture and gates), and `#1103` (observable compatibility changes).

The tracker body's harmonization register lags the pull requests and the code.
Its register describes many fixes as open, draft, or "Not yet raised", while
the pull requests are merged and each merge commit is an ancestor of both the
design pin and the refreshed pin. Section 2.4 records both readings.

### 2.3. Diapason prototype pull request #372

Pull request #372 is OPEN and a draft. Its head is still
`32a7ee70e764c5b6ef6338644ea320af995ff565`, unchanged since the design
inspection on 2026-12-14, and its base branch is `diapason-evolink-usage`, not
the default branch. At 2026-12-24 the head is 94 commits ahead of the merge
base with the default branch and 15 commits behind the refreshed default branch.

Merged Diapason documents that the design cites, including
`docs/design/diapason-shell-policy-design.md` and
`docs/rfcs/rfc-0001-diapason-shell-policy.md`, are byte-identical between the
design and refreshed default-branch pins. The prototype's sealed memory-file
handoff (Section 2.5) is absent from the merged design, so it remains
`draft-stack` evidence.

### 2.4. Registered defects and merged fixes

The tracked origins, their fix pull requests and merge commits at the refreshed
Netsuke pin `707f8514710884918cbcc45b35799c61ea7da370`, and the fixed code
located there. Every merge commit is an ancestor of both the design pin and the
refreshed pin, verified with GitHub's compare endpoint (`behind_by = 0`).

| Origin                                                                   | Fix pull request | Merge commit                               | Merged     | Fixed code at refreshed pin                                                                                                                                                                                                                                                                                    |
| ------------------------------------------------------------------------ | ---------------- | ------------------------------------------ | ---------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| #967 script bytes through the `printf` transport                         | #1049            | `a74320e86ef17e01d90d3217ed5518063f7044bd` | 2026-11-04 | `src/ninja_gen/recipe_shell/transport.rs` lines 130–184: `encode_printf_operand`, `encode_single_quoted_word`, `encode_double_quoted_word`, and `escape_posix_script` compose the three transport layers.                                                                                                      |
| #971 POSIX token boundaries for shell comments                           | #1058            | `974428fefad54a237266df783acde5a9531f64a5` | 2026-11-13 | `src/ir/cmd_interpolate/posix_lexical/mod.rs` lines 352–378: `is_shell_word_boundary` line 360 decides where a comment may start.                                                                                                                                                                              |
| #980 Windows recipe interpreters bound to trusted absolute paths         | #1082            | `c876cb79e910a345e130e59da57e54e3526863bb` | 2026-11-06 | `src/recipe_shell/mod.rs` lines 26–90: `InterpreterExecutable` line 26 and `from_absolute_path` line 61 reject a relative path; `src/ninja_gen/mod.rs` lines 223–260 resolve the default interpreter; `docs/adrs/adr-0071-bind-windows-recipe-interpreters-to-trusted-absolute-paths.md` records the decision. |
| #984 active backslashes before POSIX path placeholders                   | #1075            | `0f41b01971fecd0905cee669b5f389c17d32d177` | 2026-11-06 | `src/ir/cmd_interpolate/posix_lexical/mod.rs` lines 94–116: `backslash_escapes_marker` line 94; `src/ir/cmd_interpolate/posix_lexical/delimiter.rs` lines 204–244: `render_delimiter` rejects a marker after an active escape.                                                                                 |
| #990 literal Unix backslashes in glob result paths                       | #1076            | `83dcb492ddf33c4b6a2a3c336377b8899c051e1a` | 2026-11-05 | `src/manifest/glob/normalize.rs` lines 178–191: `strip_base` returns the checked spelling unchanged on Unix; line 95 `force_literal_escapes`.                                                                                                                                                                  |
| #998 POSIX word boundaries when parsing heredoc delimiters               | #1081            | `10fa3ce13f6478d7951f3c99b29e97395d47b80`  | 2026-11-14 | `src/ir/cmd_interpolate/posix_lexical/delimiter.rs` lines 58–72: `parse_delimiter` line 58 and `is_terminated_by` line 102; `src/ir/cmd_interpolate/posix_lexical/mod.rs` line 201 `SourceChar::is_word_terminator`.                                                                                           |
| #1017 glob filenames containing PowerShell commas                        | #1130            | `a14a8475b0c79f5c58c34e1bdf9e06a534baddc9` | 2026-11-14 | `src/manifest/glob/mod.rs` lines 230–244: `is_shell_inert_path` line 238 admits only characters portable as one unquoted shell word, excluding the comma.                                                                                                                                                      |
| #1029 native argument boundaries through legacy PowerShell invocation    | none raised      | none                                       | —          | No fix exists; the issue is OPEN at 2026-12-24.                                                                                                                                                                                                                                                                |
| #988 active backslashes before heredoc path placeholders                 | #1172            | `739f3833c61d16c4d64192510ab9f7fa7066ca2e` | 2026-11-22 | `src/ir/cmd_interpolate/posix_lexical/delimiter.rs` lines 204–244: `render_delimiter` rejects an active escape before a marker at lines 216–218; regression coverage in `src/ir/cmd_interpolate/posix_lexical/tests/escaped_delimiters.rs`.                                                                    |
| #991 pending heredocs start only at shell command boundaries             | #1170            | `b2e4b009091ee9b36fcf14c83ad5dddce06133db` | 2026-11-23 | `src/ir/cmd_interpolate/posix_lexical/mod.rs` lines 309–337: `activate_pending_heredoc` line 309 checks the declaring frame and newline context; `src/ir/cmd_interpolate/posix_lexical/declaration.rs`.                                                                                                        |
| #992 placeholders inside Bash dollar-single-quoted strings               | #1173            | `e9010db845ee92dc9de2684fa89182a186c18276` | 2026-11-24 | `src/ir/cmd_interpolate/posix_lexical/ansi_c.rs` lines 18–21: `opens_ansi_c_string` line 18; lines 66–89: `observe_ansi_c_character` line 66.                                                                                                                                                                  |
| #993 PowerShell command lists validated using their shared lexical state | #1176            | `4f58b3e59ba2f7429aeee4d05f307754d07d9cef` | 2026-11-23 | `src/ir/from_manifest/support/command_resolution.rs` lines 43–67: `resolve_shared_power_shell_list` line 51; `src/ir/cmd_interpolate/substitution/powershell/lexical/boundary.rs`.                                                                                                                             |
| #999 case-pattern terminators inside command substitutions               | #1171            | `46ed6d5896a89eff435319d3b24dfc3b07ca56c9` | 2026-11-26 | `src/ir/cmd_interpolate/case_nesting/mod.rs` lines 76–199: `CaseNesting` line 76, `is_open_at` line 136, `consume_pattern_opener` line 169.                                                                                                                                                                    |
| #1000 backtick quote state restored to its owning shell region           | #1169            | `56d1e0a224cec931eed9b55948b5f112113aba69` | 2026-11-25 | `src/ir/cmd_interpolate/script_substitution/backticks.rs` lines 18–50: `BacktickRegion` line 18 and `new` line 42.                                                                                                                                                                                             |

_Table 4: Registered Netsuke defects and their merged fixes at the refreshed
pin._

The tracker register and the pull requests disagree in both directions:

- The register labels #971, #980, #984, #990, and #998 as open, draft, or "Not
  yet raised" in places, and labels #1017, #988, #991, #992, #993, #999, and
  #1000 as "Not yet raised". The pull requests exist, are merged, and their
  merge commits are ancestors of both pins.
- The register lists #1029 as "Not yet raised". That agrees with the tracker
  and with GitHub: the issue is OPEN and has no fix pull request.

The pull requests, their merge commits, and the fixed code at the refreshed pin
support the merged states. This register records both readings rather than
rewriting the tracker body, which is mutable and outside this repository.

### 2.5. Prototype wiring and `ShellSnapshot` callers

The Diapason prototype declares `graph` and `legacy` in the binary root,
`crates/codegen/diapason-policy/src/main.rs` lines 4–6
(`mod graph; mod legacy; mod worker;`). The library root, `src/lib.rs`, does
not declare either module; it declares and re-exports the policy reduction and
host modules instead. `worker.rs` uses `crate::graph::{Graph, MAX_BYTES}` (line
2), serializes the graph in `analyse` (lines 71–74) and deserializes and
validates it in `policy` (lines 95–96), and dispatches `--legacy-worker` to
`crate::legacy::compare` (line 128). `main.rs` reaches both through its probe
modes: `probe()` (lines 140–146) runs `--parse` then `--evaluate`, and
`--compare-legacy` (line 175) calls `compare_legacy()`. Both modules are wired
into the prototype binary and neither is part of its library application
programming interface (API).

The sealed memory-file handoff (`evidence_file` and `seal` in `main.rs` lines
111–126) is used by those probe modes and is described only in the prototype's
own guide (lines 90 and 211–213). The merged Diapason design contains no
mention of a sealed handoff, `memfd`, or seal, so that mechanism is
`draft-stack` evidence.

`ShellSnapshot` is defined in
`crates/codegen/diapason-core/src/tools/shell_snapshot.rs` lines 163–174, with
`ShellSnapshotManager` at line 206 and `capture_shell_snapshot` at line 353. It
is re-exported from `crates/codegen/diapason-core/src/tools/mod.rs` lines 184
and 268–270, and used by `SnapshotExecutor` in
`crates/codegen/diapason-core/src/tools/shell.rs` lines 112–164 and by
`ShellRunner<SnapshotExecutor>` lines 198–222. At this pin the agent's shell
handler selects neither:
`crates/codegen/diapason-core/src/tools/handlers/shell_handler.rs` line 86
constructs `ShellRunner::new`, which uses `SystemExecutor`, and a GitHub code
search for `SnapshotExecutor` and `with_snapshot` finds only `shell.rs`, the
snapshot documentation, and unrelated identifiers. The type and its executor
are therefore implemented public library code, exercised by their own tests and
documented in `docs/features/SHELL_SNAPSHOT.md`, but not selected by the
agent's shell handler.

The snapshot records `shell_path`, `shell_kind`, `env`, `captured_at`, and
`config_fingerprints` only. `FileFingerprint::from_path` (lines 145–153) maps a
metadata failure to `(None, None)`, the same value an absent file receives, and
`has_changed` (lines 155–159) compares those values. A denied path and an
absent path are therefore indistinguishable, a file that appears after capture
compares as changed, and the design's other context fields (dialect version,
invocation flags, working directory, options, aliases, functions, traps, and
command-resolution state) have no field at all rather than an explicit unknown.
This is the divergence the Diapason R3 case records.

## 3. Drift between the pin sets

### 3.1. Netsuke

| Path the design cites                                                      | Status at refreshed pin | Note                                                                                |
| -------------------------------------------------------------------------- | ----------------------- | ----------------------------------------------------------------------------------- |
| `docs/rfcs/rfc-0036-shell-parsing-and-verified-transformations.md`         | unchanged               | Status still `Proposed`.                                                            |
| `docs/adrs/adr-0043-consolidated-structured-command-execution-contract.md` | unchanged               | Status `Accepted`; not amended.                                                     |
| `docs/roadmap.md`                                                          | changed (+15/−6)        | Roadmap item 7.1.3 ticked and ADR-0090 follow-ups added; no shell-programme change. |
| `src/ir/from_manifest/support/command_resolution.rs`                       | unchanged               | Shared PowerShell list lexing.                                                      |
| `src/ir/graph/mod.rs`                                                      | unchanged               | Build graph, not the prototype shell graph.                                         |
| `src/ninja_gen/command_list/mod.rs`                                        | unchanged               | Command-list renderer and scanner.                                                  |
| `src/lint/rules/shellscan/mod.rs`                                          | unchanged               | Advisory scanner.                                                                   |
| `src/stdlib/command/execution.rs`                                          | unchanged               | Manifest-time command execution.                                                    |
| `src/stdlib/command/filters.rs`                                            | unchanged               | Manifest-time command filters.                                                      |

_Table 5: Netsuke path drift between the design and refreshed pins._

The design does not cite Netsuke's `Cargo.toml`, but it changed between the
pins (package version `0.1.0-beta4` to `0.1.0`), and `docs/netsuke-design.md`
changed (+44/−31); neither affects a cited claim. Netsuke's
`rust-toolchain.toml` is unchanged.

### 3.2. Diapason

| Path the design cites                                                                                                          | Status at refreshed pin | Note                                                              |
| ------------------------------------------------------------------------------------------------------------------------------ | ----------------------- | ----------------------------------------------------------------- |
| `docs/design/diapason-shell-policy-design.md`                                                                                  | unchanged               | Status "Draft target architecture; no implementation claim".      |
| `docs/rfcs/rfc-0001-diapason-shell-policy.md`                                                                                  | unchanged               | Status `Proposed`.                                                |
| `crates/codegen/diapason-core/src/tools/shell_snapshot.rs`                                                                     | unchanged               | Same size and content as at the design pin.                       |
| `docs/project/diapason-shell-policy-roadmap.md`                                                                                | unchanged               | Companion plan; not cited by the Kumadori design directly.        |
| Prototype paths at `32a7ee70` (`README.md`, `Cargo.toml`, `graph.rs`, `legacy.rs`, `units.rs`, `worktree.rs`, `generation.rs`) | unchanged               | The open pull request head is the design pin.                     |
| `Cargo.toml` (root)                                                                                                            | changed (+0/−2)         | Only the `homepage` key was removed; the design does not cite it. |

_Table 6: Diapason path drift between the design and refreshed pins._

The Diapason `rust-toolchain.toml` is unchanged.

### 3.3. Documentation and own-repository drift

- `leynos/kumadori`: `7f367dab99ea1618703ec357bbddfd6374bde795` is four
  commits past the design pin `ce3f47ea3913fc97dc8be3169d95657551db1e20`:
  `ce7f49e4` (design), `af673384` (Concordat enrolment), `56b17b82` (cold build
  policy), and `7f367dab` (scheduled-run issue). The cited `Cargo.toml`,
  `src/lib.rs`, and `rust-toolchain.toml` are unchanged.
- `leynos/df12-documentation-skills`: `4cc2e484c5bfacae62d7b246a0f6c8a550576b16`
  is nine commits past `2aa55237cdb7c81b1056a15dffff36260d9a28bd`. Several
  skills were edited (`commit-message`, `release-notes`, `roadmap-doc`,
  `roadmap-grooming`, `tech-design-doc`, `terms-of-reference-doc`). The file
  `docs/documentation-style-guide.md` is the same blob
  (`d5afa05b542bbece1e3e771070059a00a374e52c`) at both commits.
- `leynos/agent-helper-scripts`: the style guide source moved from
  `826ba3803b1d750d5c26d410ed254996fb9d9f16` to
  `7d85120d70c6329881fc6db1541e9f248bf8bec1`; the source file gained the
  amendment and supersession section described in Section 1.2. The repository
  has no licence file or licence metadata, so the local imported copy's licence
  status stays as recorded.

## 4. Compilers

Netsuke's `rust-toolchain.toml` at both pins, verbatim:

```toml
# Netsuke builds with the Polonius alpha borrow-checking analysis, which is
# enabled by default on nightly toolchains from 2026-08-04 onwards and so is
# nightly-only. The dated pin keeps builds reproducible; see
# docs/adrs/adr-0006-adopt-the-polonius-borrow-checker-on-a-pinned-nightly-toolchain.md before changing the channel.
[toolchain]
channel = "nightly-2026-11-10"
components = ["rustfmt", "clippy", "rust-analyzer"]
```

Diapason's `rust-toolchain.toml` at the design pin, the refreshed pin, and the
prototype pin, verbatim:

```toml
[toolchain]
channel = "1.93.0"
components = ["clippy", "rustfmt", "rust-src", "rust-analyzer"]
profile = "default"
targets = [
    "x86_64-unknown-linux-gnu",
    "aarch64-unknown-linux-gnu",
]
```

Diapason's root `Cargo.toml` declares `edition = "2024"` and
`rust-version = "1.93.0"` in both `[package]` and `[workspace.package]`; the
prototype inherits the same workspace values. Netsuke's `Cargo.toml` declares
`edition = "2024"` and no `rust-version`. Netsuke uses `shlex` and
`shell-quote` and no shell parser dependency at the refreshed pin.

The maintainer's direction of 2026-12-24 (plan decision D16) is that Diapason
moves to a nightly compiler under the df12 standards: an application needs no
minimum supported Rust version (MSRV) unless it also exposes a library surface.
The compiler mismatch is therefore not an obstacle to a Polonius-dependent
core. Diapason's move is work in `leynos/vtcode`, outside this plan, and is a
prerequisite of the Diapason harness in task 1.2.3. Kumadori's own
`rust-version`, as a library, remains for task 1.2.1. Main later declared
`rust-version = "1.89"` and a fresh-consumer check in `0a74410` (PR #25, after
the base this branch was cut from); plan decision D49 records how the
fresh-resolution check now builds on that stable compiler.

## 5. Refresh procedure

Run from a checkout with network access and GitHub credentials. The citation
check is host-only and is not a repository gate. It needs the full commit
identifier of a source, its path, and the first and last lines cited; each line
it prints must read `ok`.

```sh
check() { # owner/repo commit path first-line last-line
  /usr/bin/gh api "repos/$1/commits/$2" --jq .sha | grep -x "$2" >/dev/null &&
    /usr/bin/gh api -H "Accept: application/vnd.github.raw" \
      "repos/$1/contents/$3?ref=$2" |
      awk -v first="$4" -v last="$5" '
        NR >= first && NR <= last && NF > 0 { seen = 1 }
        END { exit (seen && NR >= last && first >= 1 && first <= last) ? 0 : 1 }' &&
    echo "ok $1 $3#L$4-L$5" || echo "STALE $1 $3#L$4-L$5"
}
```

The `awk` stage reads the whole file and requires at least one non-empty line
in the range and that the last cited line exists, so a range ending past the
end of the file prints `STALE`. Neither stage closes its input pipe early, so
`set -o pipefail` cannot turn a valid citation into a false `STALE` (the earlier
`grep -q .` form did exactly that).

Refresh the baselines and check the cited programme items with:

```sh
/usr/bin/gh api repos/leynos/netsuke/commits/HEAD --jq .sha
/usr/bin/gh api repos/leynos/vtcode/commits/HEAD --jq .sha
/usr/bin/gh pr view 372 -R leynos/vtcode \
  --json state,isDraft,headRefOid,mergedAt
/usr/bin/gh issue view 1104 -R leynos/netsuke --json state,updatedAt,body
```

Then re-read the pull requests named in the harmonization register, not the
tracker body, with
`gh pr view <number> -R leynos/netsuke --json state,mergedAt,mergeCommit`, and
confirm each merge commit's ancestry with:

```sh
/usr/bin/gh api "repos/leynos/netsuke/compare/<merge>...<pin>" \
  --jq '.status, .ahead_by, .behind_by'
```

A `behind_by` of `0` with status `ahead` or `identical` means the merge is an
ancestor of `<pin>`. A `STALE` line from the citation check means the cited
path or line range must be corrected before the register is committed.

## References

[^1]: [Netsuke](https://github.com/leynos/netsuke), ISC-licensed; refreshed
      pin `707f8514710884918cbcc45b35799c61ea7da370` inspected 2026-12-24.
[^2]: [Diapason in `leynos/vtcode`](https://github.com/leynos/vtcode),
      Apache-2.0; refreshed pin
      `a37de93a0ce319632f2090d45f39459f1c16cbd7` inspected 2026-12-24.
[^3]: [VT Code draft pull request #372](https://github.com/leynos/vtcode/pull/372)
      at `32a7ee70e764c5b6ef6338644ea320af995ff565`, inspected 2026-12-24.
[^4]: [Netsuke tracker #1104](https://github.com/leynos/netsuke/issues/1104),
      body retrieved 2026-12-24T19:25:53Z.
