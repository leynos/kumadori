# Documentation contents

[Documentation contents](contents.md) is the index for Kumadori's documentation
set.

## Product definition and delivery

- [Terms of reference](terms-of-reference.md) defines the initial consumers,
  problem, proposed scope, success criteria, and open questions.
- [Context and vocabulary](context.md) fixes the shared domain language and the
  term boundaries the other documents cite.
- [Technical design](kumadori-design.md) defines the proposed analysis,
  provenance, evidence, and transformation contracts with their source basis.
- [Consumer baselines](consumer-baselines.md) registers the refreshed pins,
  evidence states, and programme-item status of the consumer sources the design
  relies on.
- [Roadmap](roadmap.md) sequences qualification and implementation as Goals,
  Ideas, Steps, and Tasks (GIST) workstreams.
- [Analysis and policy boundary ADR](adrs/adr-0001-analysis-policy-boundary.md)
  records the proposed division between reusable analysis and consumer-owned
  admission, authorization, and execution.
- [Design-foundations execution record](execplans/establish-design-foundations.md)
  records the scope and validation of the documentation change; it does not
  authorize product implementation.
- [Consumer contracts and reuse boundary execution plan](execplans/1-1-establish-the-consumer-contracts-and-reuse-boundary.md)
  records the plan for roadmap step 1.1 and its implementation progress.

## Project guides

- [User guide](users-guide.md) explains how to use the generated project and
  its public build and test commands.
- [Developer guide](developers-guide.md) explains the local workflow and
  implementation tooling for contributors.
- [Repository layout](repository-layout.md) explains the generated project's
  top-level files, directories, and ownership boundaries.
- [Documentation style guide](documentation-style-guide.md) defines the
  spelling, structure, Markdown, Architecture Decision Record (ADR), Request
  for Comments (RFC), and roadmap conventions used by this documentation set.
- [Polonius borrow-checker policy](polonius.md) records the nightly compiler
  contract, borrow-centric design rules, and audit tags used by this project.

## Rust reference material

- [Reliable testing in Rust via dependency injection](reliable-testing-in-rust-via-dependency-injection.md)
  explains how to keep tests deterministic by injecting environment, clock,
  filesystem, and other external dependencies.
- [Rust doctest Don't Repeat Yourself guide](rust-doctest-dry-guide.md)
  explains how to write maintainable, executable Rust documentation examples.
- [Rust testing with `rstest` fixtures](rust-testing-with-rstest-fixtures.md)
  explains fixture-based, parameterized, and asynchronous testing with `rstest`.

## Engineering practice

- [Complexity antipatterns and refactoring strategies](complexity-antipatterns-and-refactoring-strategies.md)
  explains cognitive complexity, the bumpy-road antipattern, and refactoring
  approaches for maintainable code.
- [Scripting standards](scripting-standards.md) explains the preferred Python
  scripting stack, command execution patterns, and test expectations for helper
  scripts.
