# Nexora — Initial Architecture

## Current state

The repository currently contains only the Rust application skeleton. The architecture below is an intended evolution path, not implemented functionality.

## Evolution path

```text
S3 clients / applications
        |
        | S3-compatible HTTP API
        v
API layer
        |
        v
Object and metadata services
        |
        +------ metadata database
        |
        +------ local object data
                    |
             (later, multi-node)
                    |
              Nexora RPC
                    |
             peer storage nodes
```

## Boundaries

- **API layer:** validates requests, authenticates callers, and translates protocol requests into storage operations.
- **Object service:** owns object lifecycle semantics and coordinates metadata with byte storage.
- **Metadata layer:** owns durable object metadata and indexes.
- **Blob layer:** owns writing, reading, checksums, and on-disk object layout.
- **Cluster layer (future):** owns node identity, peer communication, placement, replication, and repair.

## Design constraints

- Keep external S3 compatibility separate from the internal cluster protocol.
- Do not expose database-specific types across service boundaries.
- Stream large object bodies and apply explicit size/concurrency limits.
- Treat metadata/data consistency as a first-class design problem.
- Version internal RPC messages before relying on them across nodes.
- Add distributed coordination only after single-node persistence is reliable.

## Open decisions

Decisions such as metadata database, object layout, authentication details, replication consistency, and node placement will be recorded as they are needed and tested. Avoid choosing infrastructure prematurely.
