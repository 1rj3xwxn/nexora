# Nexora

**An open-source public blockchain project built with Rust.**

Nexora is a long-term research and engineering project to build a public blockchain from a small, understandable foundation. Development will proceed in verifiable stages: first a local blockchain, then signed transactions, multiple nodes, peer-to-peer networking, synchronization, and consensus.

The project has three goals:

- **Technical research:** learn networking, distributed systems, cryptography, storage, and consensus by building a working system.
- **Open-source collaboration:** maintain clear modules, tests, documentation, and contribution paths so other developers can participate.
- **Future product opportunities:** create a reliable technical foundation that may support applications or infrastructure products later. Commercial success is not assumed.

> **Status:** early planning and repository setup. Nexora is not a production blockchain, has no public testnet, and must not be used to secure real assets.

## Development principles

1. Build one working slice at a time; every milestone must have runnable results and acceptance tests.
2. Start with a single-process chain before introducing networking or distributed coordination.
3. Prefer correctness, deterministic behavior, and clear protocol rules over premature performance optimization.
4. Use established cryptographic primitives; do not invent cryptographic algorithms.
5. Keep blockchain logic independent from the networking implementation.
6. Treat AI-assisted coding as implementation support, not a substitute for design review, testing, or understanding.
7. Do not make tokenomics, token issuance, or fundraising a prerequisite for engineering progress.

## Initial technical direction

| Area | Initial direction |
|---|---|
| Language | Rust |
| Build | Cargo workspace as the project grows |
| Async runtime | Tokio, when asynchronous networking is introduced |
| P2P networking | rust-libp2p, introduced in a later milestone |
| Serialization | Explicit, versioned, deterministic protocol encoding |
| Hashing | A clearly specified cryptographic hash function |
| Transaction signatures | Ed25519, introduced with real transactions |
| Testing | Unit, integration, property-based, and multi-node tests |
| Storage | In-memory first; durable storage after core behavior is validated |

These are planned choices, not claims that the components are already implemented. Protocol choices will be documented before they become compatibility commitments.

## Planned architecture

~~~text
Applications / CLI
       |
       v
RPC / API
       |
       v
Execution and state transition
       |
       v
Blockchain data model ---- Storage
       |
       v
Consensus
       |
       v
P2P network (rust-libp2p)
~~~

The implementation will not create every module on day one. Modules will be extracted when there is a real boundary and working functionality to put inside them.

## Repository layout

~~~text
nexora/
├── apps/
│   └── node/                 # Node executable (introduced as needed)
├── crates/
│   ├── primitives/           # Shared protocol types
│   ├── crypto/               # Hashing and signatures
│   ├── blockchain/           # Blocks and chain validation
│   ├── transaction/          # Transaction format and validation
│   ├── execution/             # State transition logic
│   ├── consensus/             # Block agreement
│   ├── network/               # P2P networking
│   ├── storage/               # Durable chain/state storage
│   └── rpc/                   # Node API
├── docs/
│   ├── ARCHITECTURE.md
│   ├── ROADMAP.md
│   ├── PROTOCOL.md
│   └── decisions/
├── tests/
├── scripts/
├── Cargo.toml
└── README.md
~~~

This is the intended direction, not a requirement to create empty crates immediately. The first implementation can remain a compact Rust package.

## Getting started

Requirements: stable Rust toolchain and Cargo.

~~~bash
cargo run
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
~~~

The current executable is only a project scaffold. The first engineering milestone is specified in [docs/ROADMAP.md](docs/ROADMAP.md).

## Development plan

See [docs/ROADMAP.md](docs/ROADMAP.md) for milestones, scope boundaries, and acceptance criteria. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/PROTOCOL.md](docs/PROTOCOL.md) for the evolving design.

## Contributing

Contributions are welcome as the project becomes executable. Please read [CONTRIBUTING.md](CONTRIBUTING.md) before proposing changes.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
