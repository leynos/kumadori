# Kumadori

*Shell analysis with the evidence attached.*

Kumadori is a [df12 Productions](https://df12.studio/) project for shared shell
analysis in Rust. [Netsuke](https://github.com/leynos/netsuke) and
[Diapason](https://github.com/leynos/vtcode) are the initial consumers: one
generates build recipes; the other needs evidence for command-policy decisions.

**Status: design and scaffold.** The source tree currently exports a greeting
stub. The analysis and transformation capabilities below are proposed, and the
[roadmap](docs/roadmap.md) tracks their qualification and implementation.

______________________________________________________________________

## Why Kumadori?

Shell syntax carries information that disappears when commands become lists of
words or strings to match. The proposed library preserves that information and
makes its limits explicit:

- **Source fidelity:** retain source locations, argument boundaries, and
  provenance through analysis and qualified edits.
- **Shared understanding:** reuse syntax and semantic evidence across build
  tooling and interactive agents.
- **Visible uncertainty:** report unsupported behaviour and missing context
  alongside established facts.
- **Clear ownership:** let each application decide what evidence permits it
  to do.

The [technical design](docs/kumadori-design.md) explains these contracts and
the lessons taken from both consumers.

______________________________________________________________________

## Quick start

### Get the repository

The current starting point is the source and its design documents. With Git,
Bash, and Make available:

<!-- illustrative-example: readme-clone-and-help | clones a new checkout -->

```bash
git clone https://github.com/leynos/kumadori.git
cd kumadori
make help
```

### Read the design

This command displays the proposal's scope, evidence, and consumer differences:

<!-- tested-example: readme-read-design -->

```bash
sed -n '1,100p' docs/kumadori-design.md
```

Start with the [terms of reference](docs/terms-of-reference.md) for the problem
and scope, then the [design](docs/kumadori-design.md) for the contracts. There
is no shell-analysis command or application programming interface (API) to
invoke yet. The [developer's guide](docs/developers-guide.md) documents the
pinned nightly toolchain and build prerequisites for contributors.

______________________________________________________________________

## Planned capabilities

- Qualified POSIX/Bash parsing behind an internal parser adapter.
- Source and context models that distinguish syntax from semantic claims.
- Bounded effect analysis with explicit state, dependencies, and uncertainty.
- Checked source-span edits and context-sensitive transformation kernels.
- Validated evidence and redacted diagnostics for separate consumer policies.

Each capability needs its own evidence before release. The library will not
execute the shell source it analyses or provide an execution-approval token.

______________________________________________________________________

## Learn more

- [Terms of reference](docs/terms-of-reference.md): users, scope, and
  outcomes.
- [Context and vocabulary](docs/context.md): the shared domain language.
- [Technical design](docs/kumadori-design.md): contracts and verification.
- [Roadmap](docs/roadmap.md): proposed delivery slices and acceptance gates.
- [User's guide](docs/users-guide.md): current scaffold and tooling.
- [Developer's guide](docs/developers-guide.md): contributor workflow.
- [Documentation contents](docs/contents.md): the complete documentation set.

______________________________________________________________________

## Licence

ISC. See [LICENSE](LICENSE).

______________________________________________________________________

## Contributing

Concrete consumer cases, source-provenance requirements, and bounded
counterexamples help qualify the design. See [AGENTS.md](AGENTS.md) and the
[developer's guide](docs/developers-guide.md) for contribution and validation
requirements. Proposed interfaces remain open to review.
