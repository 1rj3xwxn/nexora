# Contributing to Nexora

Nexora is an experimental Rust public-blockchain research project. Contributions are welcome, especially focused improvements to documentation, tests, protocol clarity, and small independently reviewable changes.

## Before starting

- Read README.md, docs/ARCHITECTURE.md, and docs/ROADMAP.md.
- For protocol changes, explain the invariant or compatibility concern being addressed.
- For larger changes, open an issue or discussion before investing in implementation.

## Development workflow

Use stable Rust and run:

~~~bash
cargo fmt --all -- --check
cargo test --all-targets
cargo clippy --all-targets -- -D warnings
~~~

## Contribution expectations

- Keep pull requests focused and explain the problem, approach, and tests.
- Add tests for behavior changes and regression fixes.
- Do not introduce cryptographic algorithms of our own.
- Do not treat data received from the network as trusted.
- Avoid adding dependencies without explaining why they are needed.
- Do not claim production readiness or security guarantees unsupported by evidence.

## Current scope

The immediate milestone is a minimal local blockchain. Contributions that add networking, consensus, tokens, or smart contracts before the foundational chain is implemented are likely to be deferred.
