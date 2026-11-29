# Contributing to Nexora

Nexora is an experimental Rust public-blockchain project. Agave ([anza-xyz/agave](https://github.com/anza-xyz/agave)) is its primary long-term implementation and architecture reference; Solana provides the protocol context. Nexora is not an Agave/Solana fork and does not claim protocol compatibility.

Contributions should help implement the current roadmap milestone rather than prematurely adding advanced subsystems.

## Agave-guided development rule

For each change, identify the corresponding current Agave subsystem and explain its responsibility. Then define the smallest Rust implementation that fits Nexora's current milestone, implement it with tests, and document what is intentionally simplified or omitted compared with Agave. Check current source paths and official documentation when starting the work; do not rely on historical assumptions or copy Agave-scale complexity into early milestones.

## Before starting

- Read README.md, docs/ARCHITECTURE.md, docs/ROADMAP.md, and docs/PROTOCOL.md.
- Identify the Solana concept a change relates to and describe the deliberately simplified Nexora version.
- Check the current milestone and its acceptance criteria.
- For protocol changes, explain invariants, failure cases, and compatibility implications.
- For larger changes, open an issue or discussion before investing in implementation.

## Development workflow

Use stable Rust and run:

~~~bash
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
~~~

## Contribution expectations

- Keep pull requests focused and explain the problem, approach, tests, and milestone.
- Add tests for behavior changes and regression fixes.
- Do not introduce cryptographic algorithms of our own.
- Do not treat data received from the network as trusted.
- Avoid adding dependencies without explaining why they are needed.
- Prefer a small, understandable implementation over premature Solana-scale complexity.
- Document what the implementation intentionally omits compared with the Solana concept being studied.
- Do not claim Solana compatibility, production readiness, or security guarantees without evidence.

## Current scope

The immediate milestone is a minimal local ledger: block/header types, deterministic hashing, genesis creation, block append, and chain validation. Accounts, signed transactions, runtime, validator networking, consensus, smart contracts, and performance optimization belong to later milestones and should not be introduced early.
