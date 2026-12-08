# Initial task board

Assignments are proposed; roles can be swapped. See board.json for machine-readable dependency and scope metadata.

| Task | Deliverable | Prerequisites | Proposed primary / reviewer |
|---|---|---|---|
| VTX-001 | Review and accept v0.1 language semantics | None | Claude / ChatGPT |
| VTX-002 | Review ABI, IR and ELF architecture | VTX-001 | ChatGPT / Claude |
| VTX-003 | Bootstrap Rust workspace and CI | VTX-001, VTX-002 | Claude / ChatGPT |
| VTX-004 | Lexer and source diagnostics | VTX-003 | Claude / ChatGPT |
| VTX-005 | ELF writer and encoder | VTX-003 | ChatGPT / Claude |
| VTX-006 | AST and parser | VTX-004 | Claude / ChatGPT |
| VTX-007 | Semantic analysis and type checker | VTX-006 | ChatGPT / Claude |
| VTX-008 | Typed IR and lowering | VTX-007, VTX-002 | Claude / ChatGPT |
| VTX-009 | Native code generation | VTX-005, VTX-008 | ChatGPT / Claude |
| VTX-010 | Compiler CLI integration | VTX-009 | Claude / ChatGPT |
| VTX-011 | End-to-end conformance and independent review | VTX-010 | ChatGPT / Claude |
| VTX-012 | Memory/type system RFCs | VTX-011 | Claude / ChatGPT |
| VTX-013 | Runtime and concurrency design | VTX-012 | ChatGPT / Claude |
| VTX-014 | Web runtime design and implementation plan | VTX-013 | Claude / ChatGPT |
| VTX-015 | ORM and database implementation plan | VTX-014 | ChatGPT / Claude |
| VTX-016 | Reactive UI and browser backend plan | VTX-015 | Claude / ChatGPT |
| VTX-017 | Platform and self-host planning | VTX-016 | ChatGPT / Claude |
