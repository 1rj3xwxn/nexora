# Nexora — Solana-Inspired Architecture

## Project scope

Nexora is an experimental Rust public-blockchain project. Its long-term implementation and architecture reference is **Agave** ([anza-xyz/agave](https://github.com/anza-xyz/agave)), the Solana validator client. Solana provides the protocol and ecosystem context. Nexora aims to progressively implement simplified versions of the major responsibilities represented in Agave: transaction processing, accounts and execution, ledger, validator operation, leader-based block production, networking, consensus, storage, and client APIs.

Nexora is not a Solana fork and does not currently promise Solana protocol or client compatibility. Agave is studied as a real implementation, not copied as a codebase. At each milestone, inspect the then-current source, understand the subsystem's responsibility and boundaries, and reduce it to a small implementation that fits the current development stage. Nexora defines its own protocol and does not claim Solana compatibility.

The current repository is a scaffold. The conceptual components below are not implemented merely because they appear in this document.

## Reference architecture and Nexora learning model

| Solana area | Responsibility | Nexora's first simplified form |
|---|---|---|
| Client/RPC | Submit transactions and query node data | Local CLI and direct function calls |
| Transaction message | Signed request describing operations and account references | Minimal payload, then a small signed message |
| Accounts | Store owner, data, and lamport-like value/state | Small in-memory account map |
| Transaction pipeline | Decode, sanitize, verify, load, execute, commit/rollback | Sequential stages in one process |
| Runtime / SVM | Execute instructions/programs against account state | One deterministic native operation first |
| Slot / block production | Order transactions into ledger data | Local monotonic block/slot-like sequence |
| Validator / leader | Produce and validate proposed ledger data | Multiple controlled local processes and test leader rotation |
| Consensus | Resolve competing histories and establish finality | A small explicit voting prototype after networking |
| Networking | Peer discovery, transaction forwarding, block propagation | TCP learning transport, then P2P evaluation |
| Ledger / AccountsDB | Persist blocks and account state | In-memory first, durable storage later |

## Long-term conceptual flow

~~~
Client / Wallet / Application
            |
            v
      RPC / Transaction API
            |
            v
     Transaction ingress
            |
            v
 Decode -> Sanitize -> Signature verification
            |
            v
      Load referenced accounts
            |
            v
       Runtime / Programs
            |
            v
   Deterministic state transition
            |
            v
       Commit or rollback
            |
            v
     Slot / Block production
            |
       +----+----+
       |         |
       v         v
   Consensus   Block propagation
       |         |
       +----+----+
            |
            v
      Validator P2P network
            |
            v
      Ledger / Account storage
~~~

This is a conceptual map, not a claim that all Solana stages occur in precisely this linear order in every implementation. The actual validator uses pipelined and parallel components. Nexora intentionally begins with a sequential, single-process flow so that each invariant can be understood and tested.

## Architectural boundaries

- **Primitives:** protocol versions, hashes, identifiers, and shared types. Keep encodings explicit.
- **Transaction:** message structure, signatures, instructions, and stateless validation.
- **Account:** account identity, ownership, data, and state representation.
- **Runtime:** deterministic instruction execution and state-transition rules. It must not depend on network arrival timing.
- **Ledger:** slots/blocks, block hashes, ordering, and structural validation.
- **Consensus:** validator agreement, fork choice, and finality. A structurally valid block is not automatically finalized.
- **Network:** peer identity, message transport, discovery, forwarding, and propagation. All received data is untrusted.
- **Storage:** durable ledger and account-state persistence with recovery semantics.
- **RPC:** external interface for submitting transactions and querying node state. It must not bypass validation.

These are logical responsibilities. They do not need to be separate Cargo crates at the beginning.

## Current implementation boundary: Phase 1

The first implementation is a local ledger only:

~~~
src/
├── main.rs
├── lib.rs
├── hash.rs
├── transaction.rs
├── block.rs
└── blockchain.rs
~~~

Expected concepts:
- BlockHeader: monotonic height, previous block hash, and transaction-list commitment. Phase 1 omits timestamps to keep the first format deterministic and minimal.
- Block: header, opaque transaction payload list, and computed hash. The header hash commits to the transaction list through its hash.
- Transaction: opaque data only at this stage; not yet a signed Solana-style message.
- Blockchain: in-memory ordered blocks and validation methods.

Do not introduce accounts, signatures, instructions, runtime, networking, validators, consensus, or durable storage in Phase 1.

## Core correctness rules

1. Consensus-critical data must have a documented deterministic byte encoding.
2. A block hash is recomputed from the canonical header representation.
3. A stored or claimed hash is never trusted without recomputation.
4. Every non-genesis block must reference its actual predecessor.
5. The block/slot sequence must follow the explicitly defined rule.
6. Invalid data must be rejected before it is accepted into the ledger.
7. Execution must become deterministic before multiple nodes are expected to reproduce state.
8. Network messages and peer-provided blocks are untrusted, regardless of peer identity.

## Dependency direction

- Ledger primitives must not depend on a specific network transport.
- Runtime must not depend on networking, wall-clock arrival order, or external I/O.
- Consensus may consume validated block/runtime interfaces, but must not be conflated with structural block validation.
- Networking transports messages and candidate data; it does not make them valid.
- RPC calls domain interfaces and cannot mutate state around the transaction pipeline.
- Storage persists domain data and should not leak database-specific types into consensus-critical logic.

## Evolution strategy

1. Start with an in-memory local ledger.
2. Add accounts and signed transactions.
3. Add a sequential transaction pipeline and deterministic runtime.
4. Split the program into validator processes and experiment with leader selection.
5. Learn TCP framing, async connection handling, and then peer networking/forwarding.
6. Add block propagation and synchronization.
7. Define and test consensus/finality assumptions.
8. Expand execution toward programs, account access rules, and safe parallelism.
9. Add durable storage and RPC.
10. Evaluate security and performance before any public testnet.

This order is chosen for incremental learning and correctness. It is not intended to reproduce Solana's historical implementation sequence.

## Agave implementation reference

Agave is the primary source-code reference for Nexora. When a phase begins:

1. Locate the corresponding subsystem in the current [Agave repository](https://github.com/anza-xyz/agave).
2. Read enough surrounding code and documentation to understand its responsibility, inputs/outputs, invariants, and dependencies.
3. Write down the simplified behavior Nexora needs now; do not transplant large abstractions or dependencies merely because Agave uses them.
4. Implement and test the reduced behavior in Rust.
5. Record the differences, omitted mechanisms, and future steps toward the reference.

Verify current paths and designs directly; module names and architecture can change between Agave versions. Also consult current official Solana documentation for protocol context. In particular:
- Transaction pipeline and transaction processing.
- Accounts, transactions, instructions, and programs.
- Validator operation, slots, leader scheduling, and consensus.
- Networking, transaction forwarding, and block propagation.
- Ledger and account storage.

Older Solana articles describe historical designs and optimizations. Components such as Proof of History, Tower BFT, Gulf Stream, Turbine, and Sealevel should be studied in context; do not assume every historical mechanism remains unchanged or should be copied verbatim.
