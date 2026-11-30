# Nexora — Protocol Design Notes

This document records constraints for Nexora's future protocol. It is not a finalized wire specification and does not claim Solana compatibility.

## Relationship to Solana

Agave ([anza-xyz/agave](https://github.com/anza-xyz/agave)) is the primary implementation and architecture reference for Nexora. Solana is the protocol and ecosystem context. Nexora studies Agave's current subsystem responsibilities and progressively implements deliberately simplified Rust versions of the relevant concepts: ledger ordering, accounts, signed transaction messages, instructions, deterministic execution, validator networking, block propagation, and consensus.

Nexora will define its own protocol formats and rules. Studying or borrowing architectural ideas from Agave does not make Nexora compatible with Solana. Solana's formats, limits, cryptographic domains, runtime semantics, and network protocols must not be copied partially and then described as compatible. Any future compatibility claim must identify the exact protocol surface and pass compatibility tests.

## Staged protocol design

Protocol complexity is introduced only when its milestone requires it:

1. **Local ledger:** deterministic block-header encoding, block hash, previous-hash linkage, and a minimal transaction payload.
2. **Accounts and signed transactions:** account identifiers, canonical signing payload, signer authorization, nonce/replay rule, and a minimal instruction representation.
3. **Runtime:** deterministic account loading, instruction validation, execution, and commit/rollback behavior.
4. **Validator messages:** versioned message envelope, explicit message types, framing, size limits, and timeouts.
5. **Block propagation and synchronization:** block announcements, requests, responses, validation, and recovery behavior.
6. **Consensus:** validator membership, proposal/vote formats, fork handling, safety/liveness assumptions, and finality.
7. **Expanded execution:** program interface, account access declarations, resource limits, and possible parallel execution.
8. **RPC and persistence:** versioned external API and durable ledger/account state.

Do not define all future wire formats prematurely. Each format must be specified and tested before independent nodes rely on it.

## Versioning and canonical encoding

- Every network message and externally persisted consensus-critical structure must have an explicit versioning strategy.
- Consensus-critical values must have one unambiguous byte representation.
- Define field order, integer width, byte order, length prefixes, optional-field behavior, and domain separation.
- Do not hash arbitrary JSON serialization.
- Reject non-canonical, oversized, truncated, or malformed encodings.
- Add fixed test vectors so independent implementations can reproduce the same bytes, hashes, and signatures.

## Block and ledger hashes

Phase 1 uses SHA-256 and two explicit domain-separated encodings:

- The transaction-list commitment is SHA-256 of the transaction domain separator, the transaction count as an unsigned 64-bit big-endian integer, and each payload preceded by its unsigned 64-bit big-endian length.
- The block-header hash is SHA-256 of the header domain separator, height as an unsigned 64-bit big-endian integer, the 32-byte previous-block hash, and the 32-byte transaction-list commitment.

The domain separators are the UTF-8 byte strings `NEXORA_TRANSACTIONS_V1` and `NEXORA_BLOCK_HEADER_V1`. This is a deliberately small Phase 1 encoding, not a finalized network or persistent-storage format.

A block's claimed hash is metadata to compare with a recomputed value, not an input to its own hash calculation. Every transaction payload is committed through the transaction-list hash, which is itself included in the header hash. Later ledger structures may evolve toward slot/entry concepts, but any change to hash input must be versioned and tested.

## Transactions and signatures

When signed transactions are introduced, specify:
- The exact message bytes covered by the signature.
- The signature algorithm and public-key encoding.
- Chain/network domain separation.
- Signer and account authorization rules.
- Nonce or recent-block reference and replay protection.
- Transaction size and structural limits.

The first version will be intentionally much smaller than Solana's full versioned transaction/message model. Fees, durable nonces, address lookup tables, and other advanced features are deferred.

## Accounts and execution

When the account model is introduced, specify account identity, owner, data representation, and permitted state changes. The runtime must define deterministic instruction semantics and explicit commit/rollback behavior. Programs must not be able to mutate accounts outside the declared execution context.

Parallel execution is deferred until account read/write conflicts and deterministic scheduling rules are explicit.

## Network messages

Network messages are untrusted input. Before decoding or allocating based on peer-provided lengths, enforce limits. Define message type, version, request correlation, timeout behavior, duplicate handling, and error responses. Transport security and peer identity do not replace application-level validation.

## Consensus and finality

Consensus protocol design must include explicit validator membership assumptions, fault model, proposal and vote rules, fork handling, safety, liveness, and finality. The algorithm must be selected after studying current Solana consensus documentation at the relevant development phase. Historical Solana consensus descriptions must not be treated as automatically current.

## Compatibility and upgrades

Any change to consensus-critical encoding, transaction semantics, runtime behavior, or validator messages requires an explicit compatibility decision. Use protocol versions, migration rules, and regression vectors. Never silently reinterpret old data.
