# Platform extensions — future scope

Runtime: define memory model before heap types; bounds/overflow behavior, ownership or GC, FFI and unsafe rules. Evaluate ownership with inference, reference counting and arenas via RFC; avoid claiming safety without validation. Structured async tasks, cancellation, deadlines, IO scheduling and resource cleanup; evaluate actors separately.

Auth: use mature credential hashing, session management, OIDC/OAuth integrations, RBAC/attribute policies, server-side checks, tenant isolation and audited security boundaries.

Jobs: durable queue, retries/backoff, idempotency keys, leases, cancellation, dead-letter handling, scheduled work and explicit at-least-once semantics.

Cache/cluster: scoped keys, invalidation, TTL, failure modes, consistency model, distributed observability. No implicit cross-tenant data sharing or promise of exactly-once distributed behavior.

Observe: structured logs, metrics, tracing, profiling, OpenTelemetry integration and redaction. Avoid secrets and PII in instrumentation.

Tools: vertex new, dev, check, test, fmt, build --release, db commands; package manifests and lockfiles, reproducible resolution, formatter, LSP, debugger, documentation and benchmarks. Package provenance, integrity and dependency review are security requirements.

Self-host: implement compiler in Vertex, bootstrap with known Rust release, compare conformance and observable behavior across successive compiler generations. Self-hosting does not imply bit-for-bit deterministic output until demonstrated.
