# Nexora — Initial Architecture

## Project scope

Nexora is an experimental public-blockchain project written in Rust. Its long-term direction is a network anyone can join, run a node for, and interact with. The current repository is only a scaffold; none of the distributed architecture below should be read as implemented functionality.

The first milestone is deliberately local and single-process. Networking and consensus are postponed until the data model and validation rules are testable.

## Conceptual layers

~~~text
Users / Applications
        |
        v
CLI / RPC / API
        |
        v
Transaction validation
        |
        v
Execution and state transition
        |
        v
Blockchain data model <----> Storage
        |
        v
Consensus
        |
        v
P2P network (rust-libp2p)
        |
        v
Other Nexora nodes
~~~

## Responsibilities and boundaries

- **Primitives:** shared types, identifiers, protocol versions, and common data structures.
- **Crypto:** hashing, key handling, and signature verification through established libraries.
- **Transaction:** transaction format, canonical signing payload, and stateless validation.
- **Blockchain:** block/header types, block hashing, chain linkage, and structural validation.
- **Execution:** deterministic state transition rules. It must not depend on network arrival order.
- **Consensus:** rules for proposing, validating, and agreeing on blocks. Keep it separate from block validity.
- **Network:** peer connections, discovery, message framing, and propagation. It transports untrusted data; it does not decide that data is valid.
- **Storage:** durable blocks and state, with explicit recovery behavior.
- **RPC:** external node interface. It must not bypass transaction or block validation.

## Initial implementation boundary

Phase 1 can be a single Rust package with a small number of modules:

~~~text
src/
├── main.rs
├── lib.rs
├── block.rs
├── blockchain.rs
└── hash.rs
~~~

This is an illustrative starting point, not a mandate to create every file before it is needed. Extract crates into a Cargo workspace when stable module boundaries and independent tests justify it.

## Core correctness rules

1. A block hash is recomputed from a documented, deterministic encoding of its header.
2. A block's claimed hash is never trusted without recomputation.
3. A non-genesis block must reference the hash of its actual predecessor.
4. Heights must follow the chain's defined sequence.
5. Validation must reject malformed or inconsistent data before it is persisted or relayed.
6. The same valid input must produce the same state transition on every node.
7. Network messages are untrusted, even when received from a known peer.

## Dependency direction

- Blockchain data structures should not depend on rust-libp2p or a particular transport.
- Consensus may use blockchain validation interfaces, but structural block validity is not equivalent to consensus finality.
- Execution should be deterministic and isolated from clocks, random network timing, and external I/O.
- RPC and networking should call into core interfaces rather than contain business rules.
- Storage should expose domain-oriented operations rather than leak database-specific types.

## Evolution strategy

Start with in-memory chain data. Add file or database persistence only after the chain invariants are tested. Introduce signed transactions before multi-node execution. Introduce a simple local transport for learning, then evaluate rust-libp2p for peer discovery and P2P behavior. Design consensus only after message validation and chain synchronization are understood.

## Open design decisions

The following are intentionally unresolved and must be decided with written rationale and tests when the relevant phase begins:

- Canonical protocol encoding and versioning.
- Final hash algorithm and domain separation.
- Account/state model and transaction semantics.
- Storage engine and crash consistency.
- Peer discovery and network bootstrapping.
- Consensus algorithm, validator model, Sybil resistance, and finality.
- Protocol upgrades and backward compatibility.
