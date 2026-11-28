# Nexora — Near-term Development Plan

This roadmap prioritizes working software and verifiable engineering outcomes. Dates are indicative; milestones are accepted by tests and demonstrations, not by elapsed time.

## Guiding principles

1. Build vertically: each milestone should leave a runnable, testable result.
2. Start with a single node; do not implement distributed coordination prematurely.
3. Keep data correctness, failure behavior, and operational visibility in scope from the beginning.
4. Use AI-assisted implementation where useful, but review the design and verify behavior with tests.
5. Do not claim production readiness before recovery, security, and failure testing.

## Milestone 0 — Repository foundation

**Status:** Initial files created.

- [x] Apache-2.0 license present.
- [x] Rust package manifest and executable entry point.
- [x] Basic README and development roadmap.
- [ ] Verify locally with `cargo fmt --check`, `cargo test`, and `cargo clippy -- -D warnings`.
- [ ] Add CI and confirm the first green workflow.

**Acceptance:** a clean checkout builds and tests on stable Rust.

## Milestone 1 — Single-node object storage MVP

**Target:** first practical storage service.

- [ ] Define a small HTTP API for health, object upload, object download, and object deletion.
- [ ] Stream request bodies to disk; avoid loading large objects entirely into memory.
- [ ] Store object metadata separately from object bytes.
- [ ] Calculate and verify a content checksum (SHA-256).
- [ ] Use temporary files plus atomic rename for safe object writes.
- [ ] Add integration tests for upload/download/delete, missing objects, and interrupted or invalid requests.
- [ ] Document local setup and API examples.

**Acceptance:** users can store, retrieve, and delete objects; tests verify byte-for-byte integrity and expected error responses.

## Milestone 2 — Persistence and operational basics

- [ ] Introduce a metadata database behind a small storage abstraction.
- [ ] Define object identity, metadata, and on-disk layout.
- [ ] Add structured tracing and useful error context.
- [ ] Add configuration for data directory, bind address, and limits.
- [ ] Provide Docker-based local deployment.
- [ ] Test restart behavior and disk-full / permission-error handling where practical.

**Acceptance:** metadata and objects survive process restarts, and common operational failures are diagnosable.

## Milestone 3 — S3-compatible API slice

- [ ] Select a narrowly scoped S3 API compatibility target.
- [ ] Implement the first required S3 operations and authentication/signature handling.
- [ ] Test using an existing S3 client.
- [ ] Publish an explicit compatibility matrix; do not claim full S3 compatibility.

**Acceptance:** a documented subset works with at least one standard S3 client.

## Milestone 4 — Multi-node technical prototype

- [ ] Define node identity and configuration.
- [ ] Specify versioned internal RPC messages and error semantics.
- [ ] Implement authenticated node-to-node connections over TCP.
- [ ] Add heartbeat and basic node health tracking.
- [ ] Implement a simple, documented data-placement strategy.
- [ ] Add replication and tests for node unavailability.

**Acceptance:** a small test cluster can place and retrieve replicated objects and report unavailable replicas.

## Milestone 5 — Recovery, observability, and deployment

- [ ] Detect missing or inconsistent replicas.
- [ ] Implement controlled background repair with concurrency limits.
- [ ] Expose metrics, health checks, and structured logs.
- [ ] Add backup/restore and recovery procedures.
- [ ] Test node restart, temporary network partition, and disk failure simulations.
- [ ] Document deployment, upgrade, rollback, and troubleshooting.

**Acceptance:** failure scenarios are repeatable, observable, and recoverable without silently corrupting object data.

## Immediate next work

1. Run the repository locally and verify the initial Rust package.
2. Add a minimal CI workflow for formatting, tests, and Clippy.
3. Create the first HTTP health endpoint.
4. Add object upload/download/delete as one end-to-end vertical slice.
5. Add persistence and integrity tests before expanding the API.

## Explicitly out of scope for the first iterations

- Full S3 API compatibility.
- Kubernetes operator or a full cloud control plane.
- Multi-region consensus and complex membership protocols.
- Erasure coding, multi-tenancy, billing, and a web console.
- Production-grade guarantees before failure and recovery testing.
