# Engineering handoff — VTX-030, a start in secure-execution mode without `/dev/null`: the statically linked command with an entry point of its own

Task ID: VTX-030
Primary: Claude (implementer agent)
Reviewer: none yet. A Claude reviewer agent's review would be a same-vendor agent review, not an independent one.
Branch: `docs/VTX-030-adr-0015`
Base SHA: `f6abea0` (`main`, after pull requests #107, #108 and #110); `main` at `b828fbe` (pull request #105, VTX-026) merged into the branch before the final checks.
Head SHA: the commit that adds this handoff; the coordinator reads it from the branch.
Status: first step, for review. ADR-0015 is Proposed: measurements for the owner's decision on issue #78, options, and one recommendation (A). Nothing is accepted or implemented.

## Scope and acceptance criteria
The board's acceptance of VTX-030 (quoted in part):

> A record of its own, ADR-0015, through .claude/skills/vertex-rfc/SKILL.md: the vertex command itself, as it stands after VTX-026, is built outside the repository as a static-pie executable with an entry point of its own, every run through orchestration/capped, and measured against today's command: secure-execution starts with and without /dev, by every means that can be had without real root and with what could not be run named (a set-user-ID or set-group-ID start, a security module); the matrices of VTX-026 again, so that nothing regresses; its size; what it loses or changes at run time; every unsafe item it needs, counted as ADR-0011 X3's rules count, and which of those rules would have to be amended (assembly at the entry; where the build flags live, in the repository or outside it, and what then vouches that a built command is the fixed one); what it does to orchestration/checks.sh and CI; and whether another C library changes the picture, if one can be had within the rules. The record states the options with each one's strongest case and its cost against PILLARS.md's order, among them adopting the static command for v0.1, adopting it later, and releasing with the departure recorded, and recommends one. [...] The task is done when ADR-0015 records the owner's decision [...]. ADR-0015 is not put to the owner before VTX-026 has merged and the measurements its recommendation rests on have been run again on the command built from main, with every difference from the earlier runs shown; until then the record says which of its numbers are the branch's. The same holds for its account of orchestration/checks.sh and CI [...].

This change is the first step only, as the coordinator's brief (`vertex-evidence/coordinator/brief-VTX-030-adr-0015.md`) asks: the record, as Proposed, its evidence, and this handoff. The task is not done until the owner's decision is recorded in ADR-0015. The brief adds: measure pull request #105's approved head `48a93d9` from a checkout of my own; no code, build flag or rule of the test of the sources changes in the repository. While this step ran, #105 merged as `b828fbe`, whose tree is `48a93d9`'s; head and static were built again from `b828fbe` and are the same bytes (ADR-0015, "Which numbers are whose"), so the acceptance's runs "on the command built from main" are these runs.

Where each item is in ADR-0015:
- the build and the entry: "What was built" (V0);
- secure-execution starts: V1 (probes), V2 (the command, five `/dev` environments, 27 states, 8 command lines), V3 (the entry's own end, under open-file limits); what could not be run: "What could not be run";
- VTX-026's runs again: V4 (E66 debug and release, E1, E25, E67, the end cases, the nine scripts, the count probe, the repository's tests);
- size and start time: V6; run time: V5;
- `unsafe` and X3: V7; `checks.sh`, CI and what vouches for a built command: V8; another C library: V9;
- options A to C and variants D1 to D6: "Alternatives"; the recommendation: "Decision"; the owner's questions: "For the owner".

What this change writes: `docs/decisions/0015-secure-execution-start.md`, this handoff, and `docs/handoffs/evidence/VTX-030-entry.patch`, `-secure.sh`, `-secure-end.sh`, `-cmp-secure.py`, `-classify.py`, `-guard-demo.sh`. Nothing under `compiler/` or `tools/`, no build flag, no specification text, nothing on the board. The board's `allowed_paths` names the record; the skill allows the handoff; the brief allows small text evidence under `docs/handoffs/evidence/VTX-030-*`, as VTX-026 and VTX-028 put theirs.

## Specification and ADR references
- `docs/specification/language-v0.1.md`, section 6.3: W2's two paragraphs (what a descriptor closed when the compiler starts may hold; the end with status 2), C2, C13.
- ADR-0011 X3 (items 1 to 3 and 6) as ADR-0012 W4 amends it; ADR-0012: "Decision authority" (the owner's scope of 2026-12-11 for #78), W4's table (row B), "Its cost", "What is not fixed" (#69, #79, #94, #95, #78), "An end before the compiler's own code", the limitation statement (lines 1015, 1027), follow-up 7; ADR-0014's "Decision authority" (the owner's answer on ADR or RFC, for ADR-0014 and ADR-0016).
- Pull request #105 (comments 7913955102, 7914469361) and issue #98 (comments 7913955796, 7914470078, and 7918712668, the coordinator's correction: of the second case's rows, the one with standard error alone closed departs from C13): the owner's two answers of 2026-12-21 on the filter that refuses the second `openat` of `/dev/null` ("Merge, record it"; "Yes, record the C13 part"). Issues #69 and #79, comments 7920584141 and 7920584853: #105 merged and verified, both issues open for the aborts B2R keeps (ADR-0012, line 942). Pull request #112, ADR-0016, Proposed and not relied on. They bear on the static command as the count probe shows (V4): a filter installed before `execve` reaches it as it reaches the dynamic one.
- `PILLARS.md`, `GOVERNANCE.md`, `.claude/skills/vertex-rfc/SKILL.md`, `.claude/skills/vertex-task/SKILL.md`, `README.md` (its build steps).

## Implementation and files changed
No implementation: a record and its evidence. The entry is a prototype for measurement (`VTX-030-entry.patch`, against `48a93d9`'s `tools/cli/xfsz/src/lib.rs`; applied, it gives the built file, SHA-256 `ba5df0a6…`), built in an export outside the repository and never committed to any tree.

Builds: `git archive` of `f6abea0` and `48a93d9` into directories of my own (never another agent's worktree); `orchestration/capped cargo build --locked -p vertex-cli --bin vertex`, debug (`CARGO_PROFILE_DEV_DEBUG=0`) and release, with `RUSTFLAGS` empty, `-C target-feature=+crt-static`, or that and `-C link-arg=-Wl,-e,vertex_entry`; one `target/` at a time, each removed after. `Cargo.lock` unchanged by every build. base and head are byte for byte try-094's binaries. After #105 merged: `git archive b828fbe` into the same directories, the patch applied for static, the four builds again (`src/rebuild-main.sh`, its expectation in its header): each the same bytes as its `48a93d9` build.

## Decisions (accepted vs proposed)
Nothing accepted. Proposed: option A for v0.1, on five conditions (ADR-0015, "Decision"). Choices of mine a reviewer should question:
- **The entry acts only in secure-execution mode**, and leaves B2R in place, where ADR-0012's follow-up 7 foresaw a static start replacing W4's. It is the smallest change that removes #78; D3 is the other.
- **It fills descriptor 0 itself, with `/dev/null`, not `/dev/full`.** By W2's letter, a file the C library opens after an entry of the compiler's own is not "opened before any of the compiler's own code ran" (ADR-0015, Context; D6). The cost: `check /dev/stdin` with 0 closed reports `missing-main` where today's command reports `source-too-large`, and gives 2 with `/dev/full` alone.
- **The C library's modes** (write-only on 0, read-only on 1 and 2) rather than the runtime's read-write, so that secure-execution rows stay today's where the C library could fill; read-write would turn `--help` with 1 closed from 2 into 0 (C2 allows both).
- **No check of what `/dev/null` opened**: W2 allows the file the name leads to, whatever it is.
- **Flags outside the repository** for v0.1, recommended over amending X3 item 3.
- **Not making a set-group-ID copy** for `sudo` or `docker` in the owner's home, which would have given a set-group-ID start without root; left as the owner's question 5.
- **Recommending A over B**, weighing an end by SIGSEGV (whose standing under W2 the text leaves open) above a C library frozen into the command. The owner may weigh them the other way; ADR-0015 says what would change the recommendation.

## Exact test commands and observed results
Every run of a built program went through `orchestration/capped` (written `capped`); runs without the host's `/dev`, and secure-execution starts, inside `capped unshare -r -m`; nothing ran as real root. Paths: `E` is `vertex-evidence/VTX-030`; drivers in `E/drivers/`, rows in `E/rows/`, logs in `E/logs/`. Host: Linux 7.0.0-48-generic x86-64, glibc 2.43-2ubuntu2.8, rustc 1.100.1, LLD 23.1.5, 22 processors.

| Run | Command | Result |
| --- | --- | --- |
| V2 secure | `capped unshare -r -m sh VTX-030-secure.sh base=… head=… plainstatic=… static=…`, release then debug | 1,080 rows a binary; static never ended by a signal; base, head, plainstatic 139 in 496; plainstatic = head whole; static ≠ head in 7 `check /dev/stdin` rows; debug = release whole |
| V3 limits | `capped unshare -r -m sh VTX-030-secure-end.sh …`, release and debug | 72 rows a binary; static 2 in all 72; base and head 139 ×52, 127 ×20 |
| E66 | `VTX-030-mx-run.sh debug` then `release` (`LABELS="base head static" MAXJOBS=3`; stopped from outside at about 10:20 and resumed by `run-mx-resume.sh`, the three partial files set aside) | base against head (`VTX-026-streams.py`): 0 differ whole in the 46,340 debug and 9,620 release rows where base runs. static against head (`VTX-030-classify.py`): 95,110 of 104,760 debug and 15,712 of 18,360 release equal whole; `preload` 8,130 and 1,608, each equal to static's own row under `free`; `loader` 1,520 and 1,040 (127 to 2 ×960 and ×640, to 134 ×560 and ×400); `other` 0 |
| E1, E25 | `VTX-030-em-run.sh` (`MAXJOBS=1`) | static = head whole, 250 and 1,008 rows, debug and release |
| E67 | `capped unshare -r -m sh VTX-030-e67.sh …` | static = head in 50 rows; 12 of 80 preloaded rows differ, each where the library acted; `preload-absent`: base 134 in 25 of 40 a build, head 0, 1 or 2 in all 40, head = base whole in the 15 where base runs |
| the guard | `capped unshare -r -m sh VTX-030-guard-demo.sh` | through the session's `rm`, `/dev/null` a regular empty file after `rm -rf` in an empty `/dev`; through `/usr/bin/rm`, none |
| rebuild from `b828fbe` | `sh src/rebuild-main.sh` | head and static, debug and release: identical to the `48a93d9` builds |
| end cases | `capped unshare -r -m python3 -I VTX-026-end.py …` | static = base whole in 12; 2 in the 24 where base gives 134 |
| nine scripts | `VTX-030-repro-run.sh` | 6 as expected; 3 not, each a preloaded library's line |
| count probe | `capped sh VTX-030-count-probe.sh E/bin` | static = head but for process IDs |
| trace | `capped strace … launch4 -c 2 -n 1:1 -- vertex-static check ok.vtx` | row B: `poll` `EINVAL`, fallback `openat` `EMFILE`, SIGABRT |
| test of the sources | `capped cargo test --locked -p vertex-cli --test unsafe_exception` on the patched tree | 157 passed, 2 failed: item 1 (pinned text), item 2 (`global_asm`, line 353) |
| lint | `capped rustc --edition 2024 --emit=metadata` of `#![deny(unsafe_code)]` with `global_asm!` | error: "usage of `core::arch::global_asm`" |
| tests, both flags | `RUSTFLAGS="… +crt-static … -e,vertex_entry" capped cargo test --workspace --locked --no-fail-fast` | 23 of 25 test binaries: entry 0, SIGSEGV |
| tests, `+crt-static` | `RUSTFLAGS="-C target-feature=+crt-static" capped cargo test --workspace --locked --no-fail-fast` | all pass but the two findings |
| tests against the entry | the same test binaries run by `capped` against the command built with both flags | 24 of 25 pass; the 25th, the two findings |
| timing | `sh VTX-030-timing.sh` (each run capped; after the matrices ended) | medians, `check ok.vtx`: base 864.4 and 891.3 µs, head 868.6 and 888.7, static 603.2 and 620.0; `--help` 847.6, 845.8, 594.1; statuses 0 in all 12,000 runs |
| checks | `PATH=/usr/bin:$PATH orchestration/checks.sh`, once, on the branch's head after the merge of `main` | in the report to the coordinator, with the head's SHA and the log's path: writing it here would change the head it ran on |

Expectations written before the runs: in the header of each driver (`VTX-030-secure.sh`, `-secure-end.sh`, `-mx-run.sh`, `-em-run.sh`, `-e67.sh`, `-repro-run.sh`, `-count-probe.sh`, `-timing.sh`, `-guard-demo.sh`, `src/rebuild-main.sh`) and of `VTX-030-classify.py` (its classes), each dated, before the rows it describes were read; for the probes (V1) no written expectation was kept. Met as written, but for two points: the count probe's lines differ in process IDs as well as the program's name; and `VTX-030-classify.py`'s check that a preloaded configuration's row equals `free`'s flagged 36 rows on its first run on `dev`, all of them command lines that name the case directory, whose number differs by configuration: the check was corrected to set that number aside; on `prog` it flagged 36 more, the same number inside the field that holds a regular `/dev/null` whole, in base64, which the first correction had not decoded, and printed for them how static differed from head rather than from its own row under `free`; both were corrected, and each correction is dated in its header. After them, no row of any environment, debug or release, is in that class; the final counts above are from the corrected script, run again on every environment. `VTX-030-secure.sh`'s expectation was written before its first run, which is set aside (below); the valid run was made after the `PATH` line was added, with the `dev`, `nullonly` and `nullfile` rows of the first run already seen.

## Skipped tests and why
- Set-user-ID, set-group-ID, security-module and real-root starts; a filter in secure-execution mode; musl; another host: ADR-0015, "What could not be run".
- The ignored tests of the repository (about 6 GiB and 1.8 GiB, and a measurement) were not run, as in every run of the suite.
- No run repeated on binaries built from `b828fbe`: they are byte for byte the binaries measured.

## Correctness/security review notes
- The entry runs before any relocation, thread-local storage or IFUNC: it uses system calls only, no call, no global data but its own read-only strings, and restores `rsp` and `rdx` before `_start`. Read in the disassembly of the release build: it is what the source says, 293 bytes.
- Its end path was reached only by open-file limits (V3), not by a refused `epoll_create1`, since a filter cannot be combined with a capability start here.
- The session's `PATH` began with a guarded `rm` that writes `2>/dev/null`; it made `/dev/null` a regular file in an empty `/dev`. Found when the first secure-execution run's `nodev` rows of static equalled its `nullfile` rows; that run is kept in `E/rows/secure/invalid-rm-guard/` with `WHY.txt`. It also reached try-094's E67 (VTX-026), shown by `VTX-030-guard-demo.sh` and the rows: its driver runs `rm` once per case after mounting the empty `/dev`; all 160 rows "preload-absent" (80 a build) carry `null[]`, which the case script prints only for a regular `/dev/null`, and none of try-094's other rows in an environment without `/dev/null` does. Checked against `main`'s texts: VTX-026's handoff (its table of runs, E67's preloaded row) says "dev and absent … all where today's runs, 0 differ whole"; with `/dev/null` truly absent the command before W4 gives 134 in 25 of the 40, so "all where today's runs" is wrong of that environment, while the conclusion, 0 differ where it runs (15), holds. ADR-0012 does not count try-094's rows: its E67 figures (70 cases, 56 where today's runs) are the reviewer agent's earlier probes (try-092), not read here. My earlier draft said ADR-0012 counted them; corrected. Outside this task; for the coordinator (ADR-0015, "Consequences and risks").

## Known limitations and outstanding questions
- Every number is of one build (`main`'s at `b828fbe`, and with the entry) on one host; condition 1 of ADR-0015 says when they are to be run again.
- The specification's silences met: ADR-0015, "Where the specification does not decide".
- Claims not checked: musl's start (V9, from memory); that `setcap` is on the CI runner; the time CI would take; that `dlopen` in the static command is unreachable.

## Review findings and resolution
None yet.

## Next ready tasks and blockers
- The record's review: a specification guardian agent's report and a reviewer agent's approval, as the acceptance asks.
- Then the owner's questions (ADR-0015, "For the owner"). If A: the amendment of X3 by the first row, then the implementation; VTX-011's evidence follows the owner's choice.

## Owner approval if applicable
Required: the choice among A, B and C, and, for A, the C library's rule and where the flags live. Not given; this record asks for it.
