# Nexora — Development Roadmap

This roadmap describes an incremental path toward an experimental public blockchain implemented in Rust. Milestones are accepted through tests and reproducible demonstrations, not by calendar dates.

The project has three parallel intentions: technical research, an open-source project that other developers can join, and the possibility of future products. None of these implies that a token or a profitable network will exist.

## Guiding principles

1. Deliver a small, runnable result at every stage.
2. Understand and test each layer before adding the next.
3. Keep consensus, execution, blockchain data structures, storage, and networking as separate concerns.
4. Specify deterministic encoding and validation rules before nodes need to interoperate.
5. Use established cryptographic libraries and review security-sensitive code carefully.
6. Do not describe a learning prototype as production-ready.
7. Keep the initial scope small; do not create empty modules for hypothetical future features.

## Phase 0 — Repository foundation

**Goal:** establish a clear project identity and a repeatable Rust development workflow.

- [x] Reposition repository from distributed storage to blockchain research and development.
- [x] Document project goals, architecture direction, and staged roadmap.
- [x] Preserve the existing license and CI workflow.
- [ ] Run formatting, tests, and Clippy locally and confirm CI is green.
- [ ] Agree on the first protocol data model before implementing it.

**Acceptance:** a clean checkout builds on stable Rust and the project scope is clear to a new contributor.

## Phase 1 — Minimal local blockchain

**Goal:** build a blockchain that runs in one process, with no network, wallet, token, or consensus mechanism.

Planned concepts and tasks:

- [ ] Define foundational types: BlockHeader, Block, Transaction (initially only a simple data payload), and Blockchain.
- [ ] Define a deterministic byte encoding for block-header hashing. Do not hash arbitrary JSON output.
- [ ] Implement block hashing using a documented cryptographic hash.
- [ ] Create and validate a genesis block.
- [ ] Append blocks with correct height and previous-block hash.
- [ ] Recompute hashes during validation; never trust a stored hash field by itself.
- [ ] Reject altered block data, broken links, invalid heights, and invalid hashes.
- [ ] Add a small CLI to create, list, inspect, and verify the local chain.
- [ ] Add unit and integration tests for valid and invalid chains.

**Acceptance:** a developer can create a local chain, append blocks, inspect it, and run a verifier that detects tampering and broken links.

**Explicitly not included:** P2P networking, multi-node operation, consensus, real asset transfers, wallets, smart contracts, mining, tokenomics, or a web interface.

## Phase 2 — Real transactions and account model

**Goal:** replace placeholder transaction payloads with authenticated, validated transactions.

- [ ] Define account identifiers and transaction fields.
- [ ] Add Ed25519 key generation and transaction signatures using a maintained Rust cryptography library.
- [ ] Define a canonical transaction signing payload and version it.
- [ ] Validate signatures, nonces, and basic transaction constraints.
- [ ] Introduce a minimal state model and deterministic state transitions.
- [ ] Test invalid signatures, replay attempts, duplicate transactions, and state-transition edge cases.

**Acceptance:** transactions are signed, independently verifiable, and produce deterministic state changes.

## Phase 3 — Multiple local nodes over TCP

**Goal:** understand node communication before adopting a full P2P stack.

- [ ] Define node identity and a versioned message envelope.
- [ ] Implement a small Tokio-based TCP transport for local experiments.
- [ ] Exchange basic status and block announcements.
- [ ] Validate all received data before accepting it.
- [ ] Test disconnects, malformed messages, duplicate messages, and reconnects.

**Acceptance:** multiple local processes can communicate and exchange validated chain data. This is a learning transport, not yet an open P2P network.

## Phase 4 — P2P networking with rust-libp2p

**Goal:** replace experimental peer connectivity with a modular P2P networking layer.

- [ ] Integrate rust-libp2p behind a Nexora network interface.
- [ ] Add peer identity and protocol identification.
- [ ] Implement peer discovery appropriate to the test environment.
- [ ] Introduce authenticated request/response and gossip-based announcements.
- [ ] Investigate NAT traversal and relay behavior.
- [ ] Add connection limits, message size limits, timeouts, and peer scoring where justified.

**Acceptance:** independently launched nodes can discover/connect to peers and exchange protocol messages under documented test conditions.

## Phase 5 — Chain synchronization and durable storage

**Goal:** make nodes recover and converge on validated chain data.

- [ ] Define block and chain synchronization protocols.
- [ ] Handle out-of-order, duplicate, missing, and invalid blocks.
- [ ] Add durable storage behind a narrow storage interface.
- [ ] Recover chain state after process restart.
- [ ] Test slow peers, interrupted synchronization, corrupted local data, and storage failures.

**Acceptance:** a restarted node can recover its local state and synchronize validated blocks from peers.

## Phase 6 — Consensus and open-network assumptions

**Goal:** move from data exchange to a defined agreement protocol.

- [ ] Document the threat model and validator/participant assumptions.
- [ ] Study Sybil resistance, validator admission, equivocation, finality, and network partitions.
- [ ] Build a small, clearly labeled consensus prototype for controlled test networks.
- [ ] Test conflicting blocks, faulty participants, delayed messages, and restarts.
- [ ] Evaluate the limits of the prototype before considering an open validator set.

**Acceptance:** the consensus rules and their safety/liveness assumptions are documented and tested in a controlled multi-node environment.

A simple authority-based prototype may be useful for learning, but it is not by itself a production solution for an open public chain.

## Phase 7 — Execution, state, and developer interfaces

- [ ] Stabilize deterministic transaction execution and state transitions.
- [ ] Define state storage and state-root commitments.
- [ ] Add a versioned RPC interface.
- [ ] Provide a basic CLI and developer documentation.
- [ ] Add reproducible local multi-node test scenarios.

**Acceptance:** developers can submit transactions to a local test network and query resulting chain/state data through documented interfaces.

## Phase 8 — Security, performance, and public testnet evaluation

- [ ] Threat-model networking, consensus, cryptography, storage, and API boundaries.
- [ ] Add fuzzing, property tests, and adversarial multi-node tests.
- [ ] Benchmark validation, propagation, synchronization, and storage.
- [ ] Define upgrade and protocol compatibility procedures.
- [ ] Publish operational guidance and known limitations.
- [ ] Run a public testnet only after the security and recovery baseline is credible.

**Acceptance:** limitations, attack assumptions, test results, and operational requirements are published. A testnet is still not a production guarantee.

## Immediate next tasks

1. Confirm the Rust toolchain and CI checks.
2. Design the minimal block and header types.
3. Specify deterministic header encoding and hash input.
4. Implement genesis creation and block validation.
5. Add tests for tampering, broken links, and invalid heights.
6. Add a minimal CLI only after the core library behavior is tested.

## Deliberately out of scope for the first phase

- Token issuance, tokenomics, staking rewards, or fundraising.
- Smart contracts or a virtual machine.
- P2P networking and distributed consensus.
- High-throughput optimization and sharding.
- Bridges, wallets, explorers, and a browser UI.
- Production security claims.

These may become future research topics, but they must not distract from a correct and testable local blockchain.
