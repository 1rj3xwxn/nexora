# Nexora — Solana-Inspired Development Roadmap

## Purpose

Nexora's long-term target is a simplified Rust implementation of a Solana-style validator client, using **Agave** ([anza-xyz/agave](https://github.com/anza-xyz/agave)) as its primary source-code and architecture reference. Solana provides the protocol and ecosystem context; Agave is the implementation we study to understand real validator responsibilities and subsystem boundaries.

This roadmap does not attempt to fork or reproduce Agave in one attempt. It divides the relevant architecture into progressively more complex, runnable learning milestones. Nexora defines its own protocol and does not claim Solana compatibility.

**At every stage, implement the simplest useful version of the Solana subsystem relevant to that stage.** Only add the next layer after the current one is understood, tested, and accepted. The implementation may differ from Solana internally; compatibility is not an objective unless explicitly stated.

Milestones are accepted through tests and reproducible demonstrations, not calendar dates. The project has three intentions: technical research, open-source collaboration, and possible future product opportunities. None implies a token, a profitable network, or production readiness.

## Rules for every phase

1. **Study Agave first:** identify the relevant current Agave subsystem, its responsibility, interfaces, and the problem it solves. Use the current source at [anza-xyz/agave](https://github.com/anza-xyz/agave) and current official Solana documentation; verify paths and designs when the phase begins.
2. **Explain before implementing:** describe the Solana/Agave concept in your own words and why the subsystem exists.
3. **Simplify to the current level:** define the smallest useful Nexora version that matches the current learning progress. Do not copy Agave-scale complexity.
4. **Design before coding:** specify data structures, interfaces, invariants, failure cases, and acceptance tests.
5. **Implement in Rust:** keep the result runnable and focused. Do not add empty crates or speculative modules for distant phases.
6. **Test and accept:** add unit/integration tests and a reproducible demonstration. A phase is not complete until its acceptance criteria pass and the design is understood.
7. **Compare and record:** document what Nexora implements, what it deliberately omits relative to Agave, and what would be needed to move closer to the reference.
8. Preserve deterministic behavior wherever consensus-critical behavior is involved.
9. Do not optimize throughput before correctness, reproducibility, and failure handling are established.
10. Do not assume historical Solana mechanisms or old Agave module layouts describe the current protocol. Re-check the current implementation when reaching each subsystem.
11. Nexora is independently designed: do not claim Solana compatibility, production readiness, or security guarantees without implementation and evidence.

## Phase 0 — Project foundation

**Solana reference:** understand the broad responsibilities of a validator and the major parts of the Solana architecture.

- [x] Establish Nexora as a Rust public-blockchain research project.
- [x] Set Solana as the protocol context and Agave as the primary long-term implementation/architecture reference.
- [x] Document the staged simplification rule.
- [ ] Confirm stable Rust toolchain, formatting, tests, Clippy, and CI.
- [ ] Create a short glossary of Solana concepts as they become relevant.

**Acceptance:** a new contributor can explain the project's target, current scope, and why the implementation is intentionally much smaller than Solana.

## Phase 1 — Minimal local ledger

**Solana reference:** ledger basics — slots/blocks, block hashes, previous-block linkage, and transaction containers.

**Nexora simplification:** one process, one in-memory chain, no accounts, signatures, network, validator set, or consensus yet.

- [x] Define minimal BlockHeader, Block, Transaction (initially opaque payload), and Blockchain types.
- [x] Use a simple monotonically increasing height/slot-like index.
- [x] Define deterministic header encoding; do not hash arbitrary JSON serialization.
- [x] Calculate and verify block hashes using SHA-256 and documented domain-separated encodings.
- [x] Create a genesis block and append subsequent blocks.
- [x] Validate height sequence, previous hash, transaction commitment, and recomputed block hash.
- [x] Reject modified transaction data, broken links, invalid heights, and invalid block hashes.
- [x] Provide a minimal executable demonstration that creates, lists, inspects, and verifies a local chain.

**Implementation status:** the Phase 1 types, in-memory chain, executable demonstration, and unit tests are now in the repository. The acceptance criteria are pending execution of `cargo test`, `cargo fmt --check`, and `cargo clippy --all-targets -- -D warnings` in a Rust environment. Do not mark Phase 1 accepted until those checks pass.

**Not included:** Solana's full slot/entry model, account model, signed transactions, runtime, networking, consensus, token economics, or smart contracts.

## Phase 2 — Solana-style accounts and signed transactions (simplified)

**Solana reference:** accounts, transaction messages, signatures, recent blockhash, and instructions.

**Nexora simplification:** one local process and a tiny account set. No fees, rent, address lookup tables, durable nonces, versioned message formats, or parallel execution.

- [ ] Define an account identifier and a minimal account record (owner, data/balance fields only as required by the first use case).
- [ ] Define a minimal transaction message with signer, recent ledger hash/nonce, and one simple operation.
- [ ] Add Ed25519 signing and verification using a maintained library.
- [ ] Introduce an instruction representation only when the simple transaction flow is clear.
- [ ] Validate signatures, message structure, signer authorization, and replay protection.
- [ ] Add deterministic tests and fixed signing test vectors.

**Acceptance:** valid signed transactions can be independently verified; malformed, unauthorized, altered, and replayed transactions are rejected.

## Phase 3 — Single-node transaction pipeline and runtime

**Solana reference:** transaction processing pipeline, account loading, instruction execution, and commit/rollback.

**Nexora simplification:** sequential execution in one process, one minimal native operation (for example, transfer), and an in-memory account store. No SVM/BPF VM or parallel scheduler.

- [ ] Implement explicit stages: decode → sanitize → verify signatures → load accounts → validate operation → execute → commit or rollback.
- [ ] Define deterministic state-transition rules.
- [ ] Implement a minimal native system operation against accounts.
- [ ] Ensure failed transactions do not partially apply state changes.
- [ ] Define duplicate-transaction handling and basic execution errors.
- [ ] Test insufficient balance, invalid authorization, duplicate/replayed transactions, malformed instructions, and rollback.

**Acceptance:** the same ordered input produces the same state; valid transactions update accounts; invalid transactions leave state unchanged.

## Phase 4 — Validator process and controlled leader experiment

**Solana reference:** validator responsibilities, slots, leader schedule, and block production.

**Nexora simplification:** run multiple local validator processes in a controlled environment. Use a simple deterministic round-robin leader schedule for learning only. This is not an open-network Sybil-resistant consensus protocol.

- [ ] Separate node process startup from the local ledger library.
- [ ] Define validator identity and basic node configuration.
- [ ] Represent slots and the expected block producer.
- [ ] Implement a deterministic test leader schedule.
- [ ] Let the designated local leader assemble a candidate block from valid transactions.
- [ ] Let other nodes independently validate the candidate.
- [ ] Test missing leaders, invalid proposals, process restarts, and duplicate proposals.

**Acceptance:** multiple local processes can identify the expected producer and independently validate proposed blocks under controlled test assumptions.

## Phase 5 — Networking: messages, peer connectivity, and transaction forwarding

**Solana reference:** validator networking, peer discovery/gossip, transaction ingress and forwarding (study the current implementation rather than assuming old transport details).

**Nexora simplification:** start with the user's current networking level: basic TCP client/server, then Tokio concurrency, framing, and connection lifecycle. Only then add P2P abstractions.

- [ ] Define a versioned, length-delimited message envelope with size limits.
- [ ] Build a small Tokio TCP transport for local experiments.
- [ ] Handle multiple connections, timeouts, malformed frames, disconnects, and reconnects.
- [ ] Exchange node status and submit signed transactions to a validator.
- [ ] Forward transactions toward the designated leader using a simple explicit rule.
- [ ] After the TCP learning implementation is understood, evaluate rust-libp2p for peer identity, discovery, request-response, and gossip.
- [ ] Document how this differs from Solana's actual networking and transaction forwarding.

**Acceptance:** multiple local validator processes can exchange bounded, validated messages and deliver a transaction to the intended local leader under repeatable tests.

## Phase 6 — Block propagation and ledger synchronization

**Solana reference:** block/ledger data propagation, shreds or equivalent data units, repair, and validator catch-up.

**Nexora simplification:** first send complete blocks between a few local nodes; do not implement Turbine, erasure coding, or optimized shred repair at the outset.

- [ ] Define block announcement and block request/response messages.
- [ ] Validate blocks before appending them.
- [ ] Handle duplicate, missing, out-of-order, and invalid blocks.
- [ ] Add a simple synchronization procedure from a peer.
- [ ] Test interrupted transfers, slow peers, conflicting histories, and restart recovery.
- [ ] Study Solana's block dissemination design and identify which bottlenecks more advanced propagation solves.

**Acceptance:** a restarted or lagging local node can retrieve and validate missing blocks from another node in a controlled test network.

## Phase 7 — Consensus and finality

**Solana reference:** validator voting, leader/fork handling, stake assumptions, safety, liveness, and finality. Study the Solana consensus protocol current at the time this phase begins.

- [ ] Write a threat model before selecting an algorithm.
- [ ] Define validator membership and the assumptions under which nodes may agree.
- [ ] Prototype a small voting/finality protocol for a controlled validator set.
- [ ] Handle conflicting proposals, equivocation, delayed messages, partitions, and restarts.
- [ ] Document safety and liveness assumptions and test them under adversarial schedules.
- [ ] Compare the prototype with the then-current Solana design; do not assume historical Proof of History or Tower BFT is necessarily the current target.
- [ ] Do not call a round-robin leader schedule or authority-based demo an open public-chain consensus solution.

**Acceptance:** the prototype has explicit membership, fault, safety, and liveness assumptions and passes reproducible multi-node tests. This is not a production consensus claim.

## Phase 8 — More Solana-like execution and performance architecture

**Solana reference:** richer transaction/instruction format, program execution, compute budgets, account access rules, parallel execution, and transaction processing pipeline.

**Nexora simplification:** improve the sequential runtime first; add a small program interface before considering a VM; introduce parallelism only after read/write conflicts are modeled.

- [ ] Generalize the minimal native operation into a program/instruction interface.
- [ ] Define account access declarations and deterministic execution semantics.
- [ ] Add transaction resource limits and a basic compute budget.
- [ ] Explore safe parallel scheduling for transactions with non-conflicting account access.
- [ ] Evaluate a VM only after program interfaces and state-transition rules are stable.
- [ ] Benchmark and compare sequential versus parallel execution.
- [ ] Add fuzzing and adversarial runtime tests.

**Acceptance:** the runtime has documented execution semantics, bounded resource use, deterministic results, and tests for conflicting account access.

## Phase 9 — Durable ledger/accounts, RPC, and developer experience

**Solana reference:** ledger storage, account database, validator RPC, and client-facing transaction submission/query interfaces.

- [ ] Add durable block and account-state storage behind narrow interfaces.
- [ ] Recover a node after process restart and verify consistency.
- [ ] Define versioned RPC methods for transaction submission and querying blocks/accounts/status.
- [ ] Add a CLI and minimal developer client.
- [ ] Test storage corruption, interrupted writes, API limits, and synchronization recovery.
- [ ] Document operational requirements and protocol compatibility.

**Acceptance:** developers can submit transactions and query a local multi-node network through documented interfaces, and nodes recover their ledger/state after restart.

## Phase 10 — Security, performance, and public testnet evaluation

- [ ] Threat-model cryptography, runtime, networking, consensus, storage, and RPC.
- [ ] Add property tests, fuzzing, adversarial network simulations, and multi-node fault tests.
- [ ] Benchmark transaction validation, execution, propagation, synchronization, and storage.
- [ ] Define protocol upgrade and backward-compatibility procedures.
- [ ] Publish known limitations, attack assumptions, and operational guidance.
- [ ] Consider a public testnet only after independent review and credible recovery/security baselines.

**Acceptance:** results and limitations are public and reproducible. A testnet is not a production security guarantee.

## Immediate next tasks

The current starting point is the user's Rust networking level represented by the Rust-Network examples: basic TCP client/server, multithreaded connections, introductory Tokio TCP, Axum, and WebSocket. These examples show exposure to the topics, not automatic mastery of framing, task coordination, peer discovery, or distributed failure handling.

The initial Phase 1 implementation is now present. Before moving on, run the checks listed above and review the code together. The original Phase 1 design tasks were:

1. Understand the relationship between BlockHeader, Block, Transaction, and Blockchain.
2. Define the minimal Rust types and deterministic block-header encoding.
3. Implement genesis creation and append/validation.
4. Test tampering, broken links, and invalid heights.
5. Accept Phase 1 before adding accounts or signatures.

Networking practice can continue separately in small exercises. Do not require completing an entire networking curriculum before beginning the local ledger.

## Explicitly deferred

Until the relevant phase, do not add Solana's complete transaction format, full AccountsDB, SVM/BPF, GPU signature verification, QUIC production stack, Gossip protocol, Turbine/shreds, erasure coding, production leader scheduling, stake economics, production consensus, tokenomics, bridges, wallets, explorers, or performance optimizations.

The purpose of deferral is not to exclude these ideas permanently. It is to introduce each only when the current implementation and learning progress can support it.
