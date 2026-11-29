# Nexora — Protocol Design Notes

This document records protocol constraints before the first block format is implemented. It is not yet a finalized wire specification.

## Versioning

Protocol-visible structures should carry an explicit version or belong to a versioned envelope. A future node must be able to reject unsupported versions clearly rather than silently interpreting data differently.

## Deterministic encoding

Consensus-critical values must have one unambiguous byte representation.

- Do not hash arbitrary JSON serialization.
- Define field order, integer width, byte order, length prefixes, and optional-field behavior.
- Reject non-canonical or malformed encodings.
- Add test vectors so independent implementations can reproduce the same bytes and hashes.

## Block hash

The block hash must be derived from the canonical encoding of the block header. The block's claimed hash is metadata to compare against a recomputed value, not an input to its own hash calculation.

The exact header fields and hash algorithm will be selected and documented in Phase 1 before implementation.

## Transaction signatures

When signed transactions are introduced, define the exact signing payload, chain/network identifier, nonce semantics, and signature algorithm. A signature must not be reusable across unintended networks or transaction domains.

## Validation

Validation should be layered:

1. Decode and enforce size/format limits.
2. Check structural and cryptographic validity.
3. Check chain context and state-dependent rules.
4. Apply deterministic state transitions.
5. Persist or relay only after the relevant validation succeeds.

## Compatibility

Changes to consensus-critical encoding or validation rules require explicit protocol-version and migration decisions. Tests should include fixed vectors for every stable encoding.
