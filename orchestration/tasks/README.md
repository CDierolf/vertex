# Task board

board.json is the record: dependencies, allowed paths, acceptance criteria, state and review. This table is a reading copy of it; when the two differ, board.json is right. `python3 -I orchestration/check_board.py` validates it and lists what can start.

The state `independent_review` keeps its name from the two-vendor arrangement. Who reviews now, and what that review is called, is in GOVERNANCE.md.

| Task | Deliverable | Prerequisites | Primary / reviewer | State |
|---|---|---|---|---|
| VTX-001 | Review and accept v0.1 language semantics | None | Claude / ChatGPT | done |
| VTX-002 | Review ABI, IR and ELF architecture | VTX-001 | ChatGPT / Claude | done |
| VTX-003 | Bootstrap Rust workspace and CI | VTX-001, VTX-002 | Claude / ChatGPT | done |
| VTX-004 | Lexer and source diagnostics | VTX-003 | Claude / ChatGPT | done |
| VTX-005 | ELF writer and encoder | VTX-003 | ChatGPT / Claude | done |
| VTX-006 | AST and parser | VTX-004 | Claude / ChatGPT | done |
| VTX-007 | Semantic analysis and type checker | VTX-006 | ChatGPT / Claude | done |
| VTX-008 | Typed IR and verifier | VTX-002 | Claude / ChatGPT | done |
| VTX-018 | Lowering to IR | VTX-007, VTX-008 | Claude / Claude reviewer agent | done |
| VTX-019 | Initialisation check in bounded memory | VTX-008 | Claude / Claude reviewer agent | done |
| VTX-009 | Native code generation | VTX-005, VTX-008 | Claude / Claude reviewer agent | done |
| VTX-020 | Source size limit: decision and specification text | VTX-009 | Claude / Claude reviewer agent | done |
| VTX-010 | Compiler CLI integration | VTX-009, VTX-018, VTX-019, VTX-020 | Claude / Claude reviewer agent | done |
| VTX-021 | Command behaviour the specification does not decide: decision record | VTX-010 | Claude / Claude reviewer agent | done |
| VTX-023 | ADR-0010: accept the answers that describe the command as it is | VTX-021 | Claude / Claude reviewer agent | done |
| VTX-024 | ADR-0010: the four answers that change the command | VTX-023 | Claude / Claude reviewer agent | done |
| VTX-025 | A file-size limit kills build and leaves its temporary file | VTX-024 | Claude / Claude reviewer agent | done |
| VTX-022 | The native smoke test fails when another test forks while it writes its executable | VTX-010 | Claude / Claude reviewer agent | done |
| VTX-026 | A standard stream closed when the compiler starts | VTX-025 | Claude / Claude reviewer agent | done |
| VTX-028 | A file-size limit ends a trapping program with 153 instead of 70 | VTX-025 | Claude / Claude reviewer agent | done |
| VTX-030 | A start in secure-execution mode without /dev/null: the statically linked command with an entry point of its own, measured for the owner's decision | VTX-025 | Claude / Claude reviewer agent | done |
| VTX-029 | A test that runs a program with standard error closed can read the shell's 126 as the program's status | VTX-022 | Claude / Claude reviewer agent | done |
| VTX-011 | End-to-end conformance and review | VTX-010, VTX-021, VTX-023, VTX-024, VTX-025, VTX-026, VTX-028, VTX-030, VTX-034, VTX-035 | Claude / Claude reviewer agent | done |
| VTX-027 | Harness: executable gates, the smallest first step | VTX-011 | Claude / Claude reviewer agent | backlog |
| VTX-012 | Memory/type system RFCs | None | Claude / Claude reviewer agent | done |
| VTX-031 | Target independence: the boundaries between what is shared and what belongs to a CPU, a platform ABI, an executable format and an operating system | None | Claude / Claude reviewer agent | done |
| VTX-013 | Runtime and concurrency design | VTX-011, VTX-012, VTX-027, VTX-031 | Claude / Claude reviewer agent | backlog |
| VTX-014 | Web runtime design and implementation plan | VTX-013 | Claude / Claude reviewer agent | backlog |
| VTX-015 | ORM and database implementation plan | VTX-014 | Claude / Claude reviewer agent | backlog |
| VTX-016 | Reactive UI and browser backend plan | VTX-015 | Claude / Claude reviewer agent | backlog |
| VTX-032 | Mobile architecture: native iOS and Android applications from the same language, components and logic | VTX-013, VTX-016, VTX-031 | Claude / Claude reviewer agent | backlog |
| VTX-017 | Platform and self-host planning | VTX-016 | Claude / Claude reviewer agent | backlog |
| VTX-033 | Harness fast path: dependency-aware planning of up to three non-overlapping tasks, durable claims and bounded rework, and an advisory merge-gate check (issue #100) | None | Claude / Claude reviewer agent | backlog |
| VTX-034 | A limit on open files and standard error's state: the owner's ruling on issue #102 recorded, with section 6.3's text | VTX-025 | Claude / Claude reviewer agent | done |
| VTX-035 | Issue #78 fixed by ADR-0015's option A: ADR-0011 X3 amended first, then the statically linked command with an entry point of its own and its release recipe | VTX-026, VTX-030, VTX-034 | Claude / Claude reviewer agent | done |
| VTX-036 | The v0.1 release artifact: the signed executable, its licence materials and its C library named and tracked | VTX-011, VTX-035 | Claude / Claude reviewer agent | in_progress |
| VTX-037 | Conformance follow-ups: the findings R125-10 to R125-14 and R125-16 to R125-18 of the reviews of VTX-011 | VTX-011 | Claude / Claude reviewer agent | done |
| VTX-038 | RFC-0005: the empty argument list, and silence on success | None | Claude / Claude reviewer agent | done |
| VTX-049 | The start where fcntl is refused or poll fails: ADR-0012's W4 amended by RFC-0006, then the code (issues #69, #79 and #96) | VTX-011, VTX-026, VTX-034, VTX-035 | Claude / Claude reviewer agent | in_progress |
| VTX-050 | The release recipe links nothing that an earlier build left | VTX-035 | Claude / Claude reviewer agent | done |
| VTX-051 | A newcomer's first hour with Vertex, before v0.1 | None | Claude / Claude reviewer agent | done |
| VTX-055 | The guide's examples run in checks.sh and in CI | VTX-051 | Claude / Claude reviewer agent | done |
| VTX-056 | The scripts work in their own checkout: a path read whole, and none of Git's variables from the caller | VTX-035 | Claude / Claude reviewer agent | done |
| VTX-057 | The source line in a diagnostic, with a mark under the whole name | VTX-051 | Claude / Claude reviewer agent | backlog |
| VTX-058 | build has no regular file of its own on a standard descriptor when it looks at the output path (issue #141) | VTX-026 | Claude / Claude reviewer agent | backlog |
| VTX-059 | The tests of the start leave no process behind when their script ends early (issue #131) | VTX-026 | Claude / Claude reviewer agent | backlog |
| VTX-060 | The recipe and the checks say when a build is not the revision alone | VTX-056 | Claude / Claude reviewer agent | done |
| VTX-063 | The checks run what is compiled from the files that are there (issue #153) | VTX-060 | Claude / Claude reviewer agent | in_progress |
| VTX-064 | No list of the process's own memory is read as the source on a closed standard stream (issue #152) | VTX-049 | Claude / Claude reviewer agent | backlog |
