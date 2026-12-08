# Vertex Web and UI (future design)

First-class components, route declarations, typed actions, lifecycle, SSR, keyed collections, state and reactive dependencies. Browser receives HTML/CSS and minimal bridge for events, DOM updates and browser APIs; Wasm can host client logic. Never assume native x86 direct browser execution.

Proposed syntax:
```rust
component Counter @route("/counter") {
    state count: i64 = 0
    action increment() { count += 1 }
    render {
        <div>
            <h1>Count: {count}</h1>
            <button on:click={increment}>Increment</button>
        </div>
    }
}
```

Server-side actions explicit; client actions cannot access secrets or database directly. Generate typed RPC and validate every server request independently of client types; authenticate and authorize each operation. State is session/component scoped by default; no accidental global mutable state. Use stable keys, state versions, ordered patches, deduplication, reconnect snapshots, backpressure, bounded queues, cancellation and subscription cleanup. Distinguish optimistic vs confirmed state. Safe HTML escaping default; explicit reviewed escape hatch. Define CSRF/origin protections, CSP, session expiry and authorization on rejoin.

Runtime: HTTP routing, request/response types, middleware, WebSockets, async IO, static assets, streaming and structured errors. Use audited TLS libraries or mature reverse proxy; do not write crypto. Deployment goal is one application binary + embedded assets when supported; infrastructure is explicit.

Acceptance: a counter with two clients isolated by default, a shared dashboard with authorized live updates, reconnect/resync, event replay handling, escaped HTML and integration/browser tests. Benchmark patch bytes, latency and memory, not hype.
