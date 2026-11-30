# Nexora

**An open-source Solana-inspired public blockchain implementation in Rust.**

Nexora's long-term technical target is to understand and progressively build a public blockchain using the major architectural ideas found in Solana: an account-based state model, signed transactions and instructions, a deterministic runtime, validator nodes, leader-based block production, transaction forwarding, block propagation, peer networking, and a consensus protocol.

Nexora will not attempt to reproduce Solana's full architecture at the beginning. Each development stage will implement a deliberately simplified version of the relevant Solana subsystem, at a complexity level that can be understood, tested, and operated at that stage. Complexity will increase only after the previous stage has passed its acceptance criteria.

The project has three goals:

- **Technical research:** learn Rust, networking, distributed systems, cryptography, storage, execution, and consensus by building a working system.
- **Open-source collaboration:** maintain clear modules, tests, documentation, and contribution paths so other developers can participate.
- **Future product opportunities:** create a reliable technical foundation that may support applications or infrastructure products later. Commercial success is not assumed.

> **Status:** early implementation scaffold. Nexora is not a Solana fork, does not implement Solana compatibility, is not a production blockchain, and has no public testnet. Do not use it to secure real assets.

## Agave as the long-term implementation target

**Agave** ([anza-xyz/agave](https://github.com/anza-xyz/agave)) is Nexora's primary long-term source-code and architecture reference. Agave is the Solana validator client implementation. Nexora aims to progressively build a simplified Rust validator client whose major responsibilities and subsystem boundaries move closer to Agave as the project matures.

This is a learning and implementation target, not a plan to fork, copy, or immediately reproduce Agave. Nexora will define its own protocol and will not claim Solana compatibility. At each milestone, study the corresponding Agave subsystem, identify its purpose and boundaries, then implement only a smaller version appropriate to the current stage.

When a milestone is reached, consult the then-current Agave source and official Solana documentation. Verify current module names and designs instead of relying on remembered or historical architecture. Do not assume that every historical Solana mechanism must be reproduced.

Solana remains the protocol and ecosystem context; Agave is the primary implementation reference.

| Solana concept | Nexora's staged learning implementation |
|---|---|
| Slots, entries, blocks, and block hashes | Begin with a simple local block sequence; evolve toward slot-oriented block production |
| Accounts and account state | Start with a small deterministic account/state store |
| Transactions, messages, and instructions | Start with a minimal signed transaction; add instruction structure and account references incrementally |
| Transaction processing pipeline | Build a simple sequential validation, execution, and commit/rollback pipeline before optimization |
| Programs and runtime (SVM) | Begin with a small native system-program interface; study a VM only after the execution model is stable |
| Validators and leader scheduling | Start with a controlled local validator set and a simple deterministic leader selection experiment |
| Gossip, transaction forwarding, and block propagation | Begin with local TCP experiments, then introduce P2P discovery, forwarding, and propagation |
| Consensus and finality | Implement and test a clearly scoped consensus prototype; select a design only after studying the then-current Solana protocol |
| AccountsDB, ledger storage, and RPC | Start with in-memory state and ledger; add durable storage and APIs after correctness is established |

This table describes an educational evolution path, not feature equivalence. Nexora will define its own protocol, data formats, parameters, and security assumptions. It will not claim Solana compatibility unless a specific compatibility target is explicitly designed and tested.

## Development principles

1. **Solana is the long-term reference; current learning capacity sets the immediate scope.** Every phase is a smaller, testable model of a larger subsystem.
2. Deliver one runnable slice at a time, with explicit acceptance tests and a demonstration.
3. Introduce concepts only when needed. Do not build the complete Solana architecture in advance or create empty crates for hypothetical features.
4. Prefer correctness, deterministic behavior, and explicit protocol rules over premature performance optimization.
5. Use established cryptographic primitives and maintained libraries; do not invent cryptography.
6. Keep execution, ledger validation, consensus, storage, and networking behind clear boundaries.
7. Treat AI-assisted coding as implementation support, not a substitute for understanding, design review, or testing.
8. Do not make token issuance, tokenomics, or fundraising a prerequisite for engineering progress.
9. Distinguish historical Solana designs from the protocol actually in use when a topic is studied. Do not assume a historical component such as Proof of History or Tower BFT must be copied unchanged.

## Initial technical direction

| Area | Initial direction |
|---|---|
| Language | Rust |
| Build | Start as a compact Cargo package; use a workspace when module boundaries justify it |
| Async runtime | Tokio when asynchronous networking is introduced |
| P2P networking | Study Solana's networking model; evaluate rust-libp2p as a learning implementation, not as a claim of Solana wire compatibility |
| Encoding | Explicit, versioned, deterministic encoding for consensus-critical data |
| Hashing | A documented cryptographic hash function |
| Signatures | Ed25519 using a maintained Rust library when signed transactions are introduced |
| State | Begin with a small in-memory account/state model |
| Execution | Sequential deterministic execution first; parallel execution only after correctness and conflict rules are clear |
| Testing | Unit, integration, property-based, adversarial, and multi-node tests |

These are planned choices, not claims that the components are already implemented. Protocol choices will be documented before they become compatibility commitments.

## Conceptual target architecture

~~~
Clients / Wallets / Applications
              |
              v
        RPC / Transaction API
              |
              v
 Transaction ingress and validation
              |
              v
       Transaction pipeline
  (sanitize / verify / load / execute)
              |
              v
       Runtime and Accounts
              |
              v
       Slot / Block production
              |
       +------+------+
       |             |
       v             v
  Consensus      Block propagation
       |             |
       +------+------+
              |
              v
       Validator P2P network
              |
              v
     Ledger and state storage
~~~

This is a conceptual map for the long-term target, not the order in which all components will be implemented. Actual module boundaries and data flow will be refined as each milestone becomes concrete.

## Repository layout

~~~
nexora/
├── src/                         # Compact initial implementation
├── apps/
│   └── validator/               # Introduced when a separate node is needed
├── crates/
│   ├── primitives/              # Shared protocol types
│   ├── transaction/             # Messages, instructions, signatures
│   ├── account/                 # Account model and state
│   ├── runtime/                 # Deterministic transaction execution
│   ├── ledger/                  # Slots, entries, blocks, validation
│   ├── consensus/               # Validator agreement and finality
│   ├── network/                  # Peer communication and propagation
│   ├── storage/                  # Ledger and account persistence
│   └── rpc/                      # Node API
├── docs/
│   ├── ARCHITECTURE.md
│   ├── ROADMAP.md
│   ├── PROTOCOL.md
│   └── decisions/
├── tests/
├── Cargo.toml
└── README.md
~~~

This is an intended direction, not a mandate to create empty crates immediately. The first implementation can remain a compact Rust package.

## Getting started

Requirements: stable Rust toolchain and Cargo.

~~~bash
cargo run
cargo test
cargo fmt --check
cargo clippy --all-targets -- -D warnings
~~~

The current executable demonstrates Phase 1: creating a local in-memory ledger, appending blocks, printing their hashes, and validating the chain. Run `cargo test` to execute the unit tests. The implementation and its acceptance status are tracked in [docs/ROADMAP.md](docs/ROADMAP.md).

## Development plan

See [docs/ROADMAP.md](docs/ROADMAP.md) for the staged Solana-inspired development path and acceptance criteria. See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/PROTOCOL.md](docs/PROTOCOL.md) for architecture and protocol design constraints.

## Contributing

Contributions are welcome as the project becomes executable. Please read [CONTRIBUTING.md](CONTRIBUTING.md) before proposing changes.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
