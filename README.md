# Nexora

**An open-source cloud storage and distributed infrastructure platform built with Rust.**

Nexora is an independent project for learning, researching, and building practical cloud-storage infrastructure. The initial goal is a small, self-hostable object-storage service that can evolve toward a reliable multi-node system.

> Status: early development. Not production-ready. Do not use it as the only copy of important data.

## Project goals

- Build a usable single-node object-storage service first.
- Provide an S3-compatible HTTP API over time.
- Develop internal node-to-node communication and replication.
- Learn deployment, observability, security, recovery, and operations through a real system.
- Keep the architecture incremental: add distributed complexity only when a working single-node foundation exists.

## Initial technical direction

| Area | Initial choice |
|---|---|
| Language | Rust |
| Async runtime | Tokio (when async networking is introduced) |
| HTTP server | Axum (when the API phase begins) |
| External interface | S3-compatible HTTP API, introduced incrementally |
| Internal transport | TCP-based Nexora RPC, introduced in the multi-node phase |
| Message encoding | Protobuf, when the RPC contract is introduced |
| License | Apache-2.0 |

These are project direction choices, not claims that all components are implemented.

## Repository layout

```text
nexora/
├── src/                 # Initial application entry point
├── docs/                # Architecture decisions and development plan
├── .github/workflows/   # Continuous integration
├── Cargo.toml
├── LICENSE
└── README.md
```

## Getting started

Requirements: stable Rust toolchain and Cargo.

```bash
cargo run
cargo test
cargo fmt --check
cargo clippy -- -D warnings
```

Expected output:

```text
Nexora — distributed storage, built with Rust.
```

## Development plan

See [docs/ROADMAP.md](docs/ROADMAP.md) for the near-term milestones and acceptance criteria.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
