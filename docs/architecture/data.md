# Vertex Data — compiler-integrated ORM (future design)

PostgreSQL-first, SQL-first, explicit database access. Compile-time checked mapping, query intermediates, typed parameters and row decoding. No lazy relationship queries or hidden N+1; explicit includes, batch loading. Database-specific extensions remain accessible.

```rust
entity User @table("users") {
    id: UUID @primary @default(uuid())
    email: String @unique @index
    name: String
    active: Bool = true
    posts: HasMany<Post>
}
entity Post @table("posts") {
    id: UUID @primary @default(uuid())
    author_id: UUID @references(User.id)
    title: String
    author: BelongsTo<User>
}
let users = await db.from(User)
    .where(u => u.active)
    .include(u => u.posts)
    .limit(100).all()
let summaries = await sql<UserSummary> {
    SELECT u.name, COUNT(p.id) AS post_count
    FROM users u LEFT JOIN posts p ON p.author_id = u.id
    GROUP BY u.id, u.name
}
```

Entity metadata drives typed mappings, query construction, migrations and decoding. Use dialect-independent query IR where feasible. Offline schema snapshots and supported SQL subset validated during compilation; vendor functions, dynamic SQL and ambiguous result types need explicit checked escape paths. Parameterized values by default, validated/quoted dynamic identifiers separately. Runtime DB schema drift remains possible; verify deployment compatibility.

Transactions: rollback on failure, savepoints, explicit isolation/locking, cancellation/timeouts, bounded retries only for retry-safe operations. Async pools with capacity/timeouts; prepared statement caching; streaming and cursor pagination; bulk operations, upsert, CTEs, recursion, window functions, composite keys, JSONB, FTS, spatial PostGIS, pgvector, views, read replicas, tenant scoping and RLS.

Reactive query example:
```rust
component Dashboard {
    reactive users = db.from(User).where(u => u.active).watch()
    render {
        for user in users {
            <div key={user.id}>{user.name}</div>
        }
    }
}
```
Use PostgreSQL notifications or CDC as invalidation sources, not proof of a complete durable event stream. Re-execute when incremental correctness cannot be established. Define snapshot/subscription consistency, commit ordering, deduplication, coalescing, reconnect/full resync, bounded subscriptions, pool pressure and authorization. Do not share cached results across tenant/principal boundaries unless proven safe.

Migration CLI: vertex db init, diff, generate, migrate, rollback, status, seed, inspect, explain, validate, drift. Version migrations, detect destructive changes and lock risk, require explicit review/approval, support staged backward-compatible changes. Dialect-specific transaction semantics and irreversible migrations must be explicit. EXPLAIN ANALYZE executes statements: protect mutating operations.

Initial use mature PostgreSQL driver; later native protocol adapter if justified. SQLite, MySQL, SQL Server and CockroachDB considered after PostgreSQL. Document store adapters separate. Observe query durations, allocations, pooling, N+1, slow queries and subscription latency. Benchmark against Ecto, Diesel, SQLx, Prisma, Drizzle and raw drivers under identical workload. No unsupported performance claims.
