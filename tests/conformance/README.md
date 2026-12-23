# Bootstrap conformance acceptance

Each positive fixture must compile and actually execute on Linux x86-64; check process exit status (not just compiler success). First target: factorial -> 120. Additional fixtures: precedence 2 + 3 * 4 -> 14; signed arithmetic; loops with mutable locals; branches; nested function calls; recursive calls; more than six parameters to exercise stack ABI (or explicitly reject until supported); Bool short-circuit avoiding trap; signed division/remainder; i64 overflow wrapping; negative return low-byte semantics; local shadowing.

Negative cases: invalid token, missing brace, unknown name, duplicate declaration, immutable assignment, mismatched types, wrong arity, absent main, wrong main signature, missing reachable return. Verify diagnostic span, nonzero exit and no new output artifact.

ELF checks: file/readelf if available; proper architecture and entry, segment bounds and permissions, no PT_INTERP or dynamic dependency in initial standalone output. Run encoder unit fixtures against known instruction byte sequences or an independent disassembler. Check deterministic builds from identical input/options. Use temporary output paths and handle expected nonzero exit statuses explicitly.

Proposed CLI:
```bash
vertex build examples/factorial.vtx -o /tmp/vertex-factorial
/tmp/vertex-factorial; status=$?
test "$status" -eq 120
```

These are acceptance requirements, not results. The results are in `docs/handoffs/VTX-011-conformance.md`.

The fixtures written from this list, their form, which item each one covers, and how to run them: `FIXTURES.md`.
