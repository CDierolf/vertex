# Engineering handoff — VTX-025, ADR-0011: X3 and X4 implemented (third step)

Task ID: VTX-025
Primary: Claude (implementer agent)
Reviewer: none yet on this head. On `f994de2`, and again on `190bf2a`, a mutation check, a prober and the guardian reported; on `6be7420` a reviewer agent requested changes; on `a156f5c` the guardian reported, a reviewer agent requested changes and the mutation agent reported; on `786abad` the guardian reported, a reviewer agent approved, with two suggestions, and the mutation agent reported. The coordinator's dispositions are comments on pull request #61. Any review this gets is a same-vendor agent review, not an independent one.
Branch: `feat/vtx-025-xfsz`
Base SHA: `823270a` (`main` when the step was claimed). The coordinator merged `main` at `33bf9ae` into the branch as `4a267a0`. That merge adds one bullet to `.claude/skills/vertex-review/SKILL.md` and nothing else, so compare against `33bf9ae` (`git diff 33bf9ae...HEAD`) to see this step alone.
Head SHA: the commit that adds this revision of the handoff. The commits on the branch:
- `8adf315`: the coordinator's claim (VTX-025's board entry);
- `c9da054`: tests 1 to 16 and the reader test 16 uses, written before the exception exists, and seen failing ("Red, then green");
- `ccef95a`: the crate `vertex-xfsz`, the call first in `main`, and the five lines of `Cargo.lock`;
- `6cd0a7f`: test 16's check on the start of `main` made stricter against decoys (m4 to m6), tests first;
- `28c5f46`: the guard's documentation names the thread whose mask it reads;
- `0f364cd`: an attribute that holds a macro's metavariable is refused (v1, v2), tests first;
- `4a267a0`: the coordinator's merge of `main`;
- `cc73ae3`: ADR-0011 says X3 and X4 are implemented, and makes the corrections asked of this step;
- `7d34534`: the first revision of this handoff;
- `f994de2`: the coordinator's board entry naming that head;
- round two, after the reports on `f994de2`:
  - `a14e746`: the cases the mutation check found missing, the guard as a function of the status text, and `vertex` with no arguments under limit 0;
  - `a8e13f0`: item 4's reader replaced by a smaller, linear one, tests first;
  - `5b73226` and `2661638`: a `[workspace]` below the root passes item 3, as the record now says, and its formatting;
  - `5ac31ee`: tests that kill the survivors of round two's mutation check, and three branches deleted that changed no verdict;
  - `d5304e8`: ADR-0011 states every rule the test enforces, with its cost, point 8 as told at acceptance, and the route `#$g`;
  - `5b79ab3`: round two's revision of this handoff;
- the coordinator's, between rounds: `abe1538`, a merge of `main` at `b013f86`, which brings `orchestration/check_doctests.sh`, a seventh check (rustdoc's count of doctests must be 0 in every crate); `fb4122a`, its sentence in the record on points 3, 9 and 14; `190bf2a`, the board;
- round three, after the reports on `190bf2a`:
  - `7090a73`: the reader's three missing tests, the wordings left open pinned by tests, and the guard's panic as a function of the status text, tests first;
  - `b676fd6`: a table's row that begins with a letter is plain, pinned;
  - `a5d4ff3`: ADR-0011 answers the reports: `r#unsafe` in every list, I2, the nested `[workspace]`, item 4's open wordings and its costs, point 7, and pull request #62;
  - `87c7314`: round three's revision of this handoff;
- the coordinator's, between rounds: `6be7420`, the board; `07805f6`, two sentences of the record reworded for the guardian (what the check on the command's `[[bin]]` counts; point 8's sentence on lint tables qualified);
- round four, after the review of `6be7420`:
  - `98feca2`: the reviewer's probes S1 to S4b and the deep manifest as tests, failing before the fixes;
  - `e5cc5cd`: the fixes: the exception's manifest pinned, target paths, a first line rustc drops, a byte-order mark, every symbolic link, a `[project]` table, and keys counted toward the manifest's depth;
  - `d4afa90` and `4429839`: the survey's first route, a package named by a path under the root's `target/` or outside the repository, test first, then the rule;
  - `0f3f02c` and `5042a97`: the survey's second, a name that is not UTF-8, test first, then the walk's refusal;
  - `a30f3a9`: ADR-0011's round-four edits and this handoff's revision;
  - `24d8b9d`: the lexer's module documentation says that item 2 refuses a first line rustc drops and a byte-order mark; the gate ran at this commit;
  - `5584ed1`: the gate's result in this handoff;
- the coordinator's, between rounds: `a156f5c`, the board; `a924050`, ADR-0011's claim narrowed to the files the test reads, and the pinned manifest's cost to the workspace's lints stated (after the guardian's report on `a156f5c`);
- round five, after the reports on `a156f5c`:
  - `2b5f17b`: the reviewer's ROOTPKG, its inline form and TOOLCHAIN as tests, failing before the rules;
  - `65e5c8f`: the rules: no Rust source directly in the root, no target there named by the root's manifest, no toolchain file anywhere;
  - `1bf29f0`: the cases the mutation check of `a156f5c` found missing;
  - `53c2a84`: the shebang reader's loop takes one character a pass;
  - `d3957a7`: ADR-0011's round-five edits, and the module documentation's sentence on the two directories; the gate ran at this commit;
  - `2db7c79`: this handoff's revision for round five, with the gate's result;
- the coordinator's, between rounds: `786abad`, the board; `cec128b` and `1d93a67`, sentences of the record and this handoff's owed list, after the guardian's and the reviewer's reports on `786abad` (R61-9, R61-10);
- round six, after the reports on `786abad`, tests only:
  - `d7c0329`: the nine cases the mutation check of `786abad` found missing;
  - `f21a40f`: a second input in the ninth, which tells its mutant apart;
  - the commit that revises this handoff for round six, the head. It changes this file alone.

Status: third step, "Follow-up" (c) of ADR-0011, round six, for review. X3 and X4 were accepted in pull request #57. This step implements both.

## Scope and acceptance criteria
The board's acceptance of VTX-025 ends: "then the command changes, tests first. The task is done when the answer has been accepted and implemented". X3 and X4 are accepted, and this step is the implementation, under ADR-0011's "Follow-up" (c) and 2:
- tests 1 to 16 written first, each shown to fail without the change, except the guards (tests 3, 7, 8 and the half of 15 with no limit);
- the `SigIgn`/`SigBlk` guard;
- a SIGXFSZ from another process (the reviewer of `1c1f464`'s R3);
- test 16 holds the pin, items 2 to 4 and the check on the start of `main`;
- the gate: every probe test 16 lists fails the Rust test on a scratch copy;
- the second computation: rustdoc's own count of doctests;
- the measurement;
- the record's corrections that the reports on `1c1f464`, on pull request #59, on `f994de2` and on `190bf2a` asked of this step;
- round four: the reviewer of `6be7420`'s R61-1 to R61-6, as the coordinator disposed of them, and a survey of inputs of the same kind;
- round five: the reviewer of `a156f5c`'s R61-7 and R61-8, the mutation check's missing tests, and every way I know that rustc, rustdoc or Cargo can be made by a tracked file to read under the root's `target/` or `.git/`;
- round six: the nine cases the mutation check of `786abad` found missing.

`Cargo.lock` changes by the five lines its board entry allows, and by nothing else:

```text
$ git diff --numstat 823270a cc73ae3 -- Cargo.lock
5	0	Cargo.lock
```

Rounds two to six do not touch `Cargo.lock`. Nothing in `compiler/`, `.github/`, `orchestration/` (apart from the coordinator's claim and board entry) or `.claude/` is changed by this step. No specification text is changed. The root `Cargo.toml` is not changed, although its header's "Two packages" stops being true here ("Next ready tasks").

## Specification and ADR references
- ADR-0011:
  - X3 (form (i)), with "Why it is sound", and the check, "What `forbid` and the check are", items 1 to 4 and, from round two, items 6 and 7;
  - X4;
  - "Follow-up" 2: tests 1 to 16, "The guard", the gate, and "A second computation for item 4";
  - "Follow-up" (c).
- ADR-0010 C2, C13 and row 2 of section 6.3's table, which X4 makes the command meet under a limit on file size. The specification's text is unchanged: X4 is a second-row answer with no text.
- `.claude/skills/vertex-task/SKILL.md`, "Rules that hold everywhere", which states the rules the test enforces, as they stood before round two.

## Implementation and files changed
The interface is one function:

```text
vertex_xfsz::ignore_file_size_signal()
```

It ignores SIGXFSZ, with one call of the C library's `signal`, on Linux x86-64, and does nothing elsewhere. `main` of the `vertex` command calls it first. After the call, a write that would pass a limit on file size fails with `EFBIG` ("File too large", os error 27) instead of ending the process. The command's existing error paths then give the statuses that the specification gives a write that fails: `build` leaves its old output and no temporary file, with status 2; a usage that cannot be written is status 2; and when standard error is the file, the status describes the source (C13).

The files:
- `tools/cli/xfsz/Cargo.toml`, `tools/cli/xfsz/src/lib.rs`: new. The source is the text pinned by test 16, byte for byte. The lint table is the workspace's with `unsafe_code = "deny"`.
- `tools/cli/Cargo.toml`: a path dependency on `vertex-xfsz`.
- `tools/cli/src/main.rs`: the call, as the first statement of `main`.
- `Cargo.lock`: five lines.
- `tools/cli/tests/file_size_limit.rs`: tests 1 to 15, the guard, its unit tests, the SIGXFSZ from another process, and, from round two, `vertex` with no arguments under limit 0. In round three the guard's panic is a function of the status text, `require_sigxfsz_at_its_default_in`, with tests that expect it.
- `tools/cli/tests/common/mod.rs`: `copy_while_none_starts`, which copies the command (for test 15's copy at mode 0111) while no child is being started, so that no child inherits the copy's open file.
- `tools/cli/tests/unsafe_exception.rs`: test 16, as ten tests over the repository (round four adds `every_source_is_read_as_rustc_reads_it`).
- `tools/cli/tests/source_rules/`: the reader test 16 uses, with its unit tests. It has no external crates:
  - a Rust lexer, with rustc's rules for comments, literals, raw identifiers and lifetimes;
  - item 4's reader of doc comments, `markdown.rs` (196 lines) and `docs.rs` (34 lines), which replaced round one's CommonMark block reader and its reading of rustdoc's unindenting (567 and 376 lines at `f994de2`);
  - a TOML 1.0 reader for the manifests;
  - a walk of the repository.

  Round four adds `rules_cargo_tests.rs`, the reviewer of `6be7420`'s probes and the survey's first route as tests over a repository held in memory, and the second pin, `PINNED_MANIFEST`, in `pinned.rs`.

  Round five adds the refusal of a Rust source directly in the root and of a toolchain file (`rules.rs`), the root manifest's rule on target paths (`manifest.rs`), and a form of the shebang reader's loop that always ends (`lexer.rs`), with their tests and the mutation check's in the existing test files.

  Wherever its reading could differ from the tool's, it refuses more.
- `docs/decisions/0011-file-size-limit.md`: X3 and X4 implemented, the corrections ("Review findings"), round two's statement of every rule, round three's answers to the reports on `190bf2a`, round four's rules, each in every list, with the reviewer of `6be7420`'s probes in "Follow-up" 2, and round five's, with the reviewer of `a156f5c`'s probes there and a tracked build output under `target/` named as not closed.

## Decisions (accepted vs proposed)
Accepted, and not reopened: X3 in form (i), X4, the pinned text, items 1 to 4, and tests 1 to 16 as ADR-0011 lists them.

What this step decided, each for a reviewer to question. Each is said in the record where it describes the test:
1. **The guard reads `/proc/thread-self/status`, not `/proc/self/status`.** The record said `/proc/self/status`. That file gives the main thread's `SigBlk`, which glibc's `pthread_create` sets to every signal while the harness starts a thread.
   - In `red-3`, test 13's guard failed on `SigBlk: fffffffffffbfeff`, every signal blocked but SIGKILL and SIGSTOP. In the same run, eleven other tests passed the guard and saw the command ended by signal 25.
   - `SigIgn` in `/proc/thread-self/status` is the process's, and `SigBlk` is that of the thread that starts the command. That is what a child inherits.
   - In round two the guard became a function of the status text, `sigxfsz_not_at_its_default`, with unit tests. In round three so did its panic, `require_sigxfsz_at_its_default_in`, with three `should_panic` tests (blocked, ignored, a mask missing) and one that expects no panic. Which file it reads, and whether each test calls it, stay untestable in place: only a runner that ignores or blocks the signal would show either.
2. **Test 16's check on `main` is stricter than "begins with the call".** `main`, `vertex_xfsz` and `ignore_file_size_signal` each occur once in `main.rs`, with comments and literals set aside, and the last two occur in no other source but the exception. `tools/cli/Cargo.toml` declares exactly one `[[bin]]`, named `vertex`, at `src/main.rs`. Probes m4, m5 and m6 each passed the first version.
3. **`r#unsafe` is counted as the keyword.** rustc reads it as an ordinary name. Counting it refuses a name nobody needs. Since round three it is in point 8, the Amendments row, "Follow-up" 5 and "Consequences and risks", in item 2's words.
4. **Item 4 reads each run of doc comments alone, by nine rules** (round two; this replaces round one's reading with up to four columns fewer taken off). The rules, in the record's words, are under "The reader's rules and what they cost" below. Two of them depart from wordings the coordinator decided on pull request #61 ("D"). The coordinator accepted both in its dispositions on the reports on `190bf2a`, and the record's "Review" now says so:
   - **A tab anywhere in a doc comment is refused.** The coordinator's wording was that a tab advances to the next multiple of four columns. That holds only after rustdoc has taken its characters off: after `/// p` and a blank `///`, a line of `///`, three spaces, a tab and `assert!(true);` is a doctest to rustdoc 1.100.1, since one space is taken off and the tab then reaches column four; counted on the text after the marker, the tab ends at column four and one column off leaves three, no code. With `///` and the tab alone, rustdoc takes the tab itself off and finds no doctest. Refusing tabs needs no columns at all. No tracked `.rs` file holds a tab (117 files, `try-025c/r2/tabs-in-sources.txt`, empty).
   - **A documentation split by an attribute is read as two runs.** The coordinator's wording was that it is read as rustdoc joins it. Each run is read alone, and the rules are chosen so that runs that each pass hold no code however rustdoc joins them. A `text` fence or a paragraph's continuation split by an attribute is therefore refused, although rustdoc joins it into no code. That is the rule's cost, pinned by `a_documentation_split_by_an_attribute_is_two_runs`. rustdoc's join was checked (`gate3b/r2-rustdoc-list/split-by-attribute.out`): a fence opened before `#[inline]` and closed after it is one fence to rustdoc.
5. **A `$` in any attribute is refused** (items 2 and 4), for v1 and v2. Its cost is in the record.
6. **What a narrowing needs.** Narrowing a rule is an amendment of X3 through the first row, and adding a spelling is an ordinary reviewed change. In round two F3 made "costs one reviewed change" say so too.
7. **The SIGXFSZ from another process.** `check` reads its source from a FIFO. The test waits, for at most 10 s, until bit 24 of the command's `SigIgn` is set. It then sends the signal, and only then writes the source.
8. **The block size of `ulimit -f` is found by trying**, not assumed.
9. **The root's `unsafe_code` as a table** (round two, A.2). Cargo 1.100.1 compiled an `unsafe` block under a root `unsafe_code = { level = "allow" }`, and refused it under `{ level = "forbid" }` and `{ level = "forbid", priority = 1 }` (`gate3b/r2-cargo-lints/results.txt`). The test accepts the string and the table with level `forbid`, refuses any other level or none, and refuses `unsafe-code` beside it, which Cargo reads as the same lint.
10. **`build = false` is not a build script**, as Cargo reads it: with `build = false`, Cargo 1.100.1 did not compile a `build.rs` holding `compile_error!`, and with `build = true` it did (`gate3b/r2-build-false/`, `gate3b/r2-build-true/`). The test agrees, and still refuses a `build.rs` at a package's root whatever `build` says.
11. **A `[workspace]` below the root is not refused by item 3**, and the record says the route is not closed. From the root, Cargo refused two workspace roots; from inside the package, it built an `unsafe` block under that package's own `unsafe_code = "allow"` (`gate3b/r2-nested-workspace/`). Items 1, 2 and 4 still read its sources. Pinned by `a_workspace_below_the_root_is_not_refused_by_item_3`.
12. **A lifetime or label named `asm` or `include` is not an identifier in item 2's sense.** Pinned by a unit test in `rules_more_tests.rs`.
13. **A first line rustc drops is found with rustc's own set of white space** (round four), not the lexer's. The lexer takes Unicode's White_Space, which holds the no-break space and U+3000; rustc 1.100.1 does not, and `#!` then a no-break space then `[` is a shebang to it. `is_shebang` follows what 23 inputs compiled by rustc 1.100.1 showed (`gate3b/r4-shebang/summary.txt`): after `#!`, white space (tab, line feed, vertical tab, form feed, carriage return, space, U+0085, U+200E, U+200F, U+2028, U+2029) and comments that are not doc comments are set aside, nested block comments included, and only `[` next makes an attribute; a doc comment, a block comment left open, `/bin/sh` or nothing at all makes a shebang. A byte-order mark is refused rather than taken off, as the coordinator preferred; rustc takes it off before it looks for `#!` (inputs `h-`, `i-` and `w-` there).
14. **A target's `path` with a segment `target` or `.git` anywhere is refused** (R61-1), not only one under the root's, which the test does not read. A deeper `target/` is read, so this refuses more than needed; the cost is in the record. `./src/lib.rs` passes.
15. **The depth counts keys** (R61-5): a value's depth is the number of keys above it, its table header's and its own dotted key's, inside an inline table too, and of arrays around it, so `a = 1` is at depth 1. An array of tables counts as its key. Past 128, the reader returns an error, which is a finding, before it builds anything deeper, so nothing that deep is built or dropped. The earlier bound was one array further: 129 nested arrays after `a =` were read, and now 128 are.
16. **A package named by a path must be one the test reads** (the survey's first route). I chose a rule that also refuses a path outside the repository, since its manifest is not among those the walk read, and a glob in `members`, which the test cannot expand as Cargo does. A dependency on a registry or a git repository names no path; the record names it as not closed, as the coordinator foresaw, with what stops it.
17. **A name that is not UTF-8 is refused** by the walk (the survey's second route). It was read under its lossy form, which may be another file's name.
18. **R61-6 is not taken as stated** ("Review findings", round four). The record keeps the sentence that a child inherits the starting thread's mask, with the runs that show it, and the guard is left as it is. The reviewer withdrew R61-6 in its review of `a156f5c`.
19. **Any Rust source directly in the root is refused by item 3** (R61-7), as the coordinator worded it, a crate root or not, and the root's manifest may name no target there in any spelling (`lib.rs`, `./lib.rs`, `././main.rs`), the file present or not. Either rule alone refuses ROOTPKG (`r5/red/each-red.summary`). A `build.rs` beside a root with no `[package]` was a pass pinned by round two's build-script test; it is now refused as a source in the root, and that test checks only the build-script finding there.
20. **A toolchain file is refused by its exact name**, `rust-toolchain` or `rust-toolchain.toml`, at any depth, the two names rustup reads. One below the root matters only when Cargo runs in its directory or below, which `checks.sh` and CI do not; it is refused anyway, as the coordinator asked.
21. **The shebang reader's loop takes one character a pass**, passing over a comment by an index, so it ends with the text whatever it reads: the two mutants that looped are wrong answers now, each caught by the existing cases (`r5/mut/summary.txt`). Its verdicts are unchanged; every test passes, rustc's 23 inputs of round four included.
22. **`members` that is not an array is read as one path** and held to the rule for one: `"../x"`, `"target/probe"` and `3` are refused, and `"compiler"` passes item 3, which Cargo 1.100.1 refuses itself ("invalid type: string \"compiler\", expected a sequence", `gate3b/r5-members/`). Pinned by `members_that_are_not_an_array_are_read_as_one_path`.
23. **A build output kept as a tracked file under the root's `target/` is named in the record as not closed, and no rule is written for it.** The walk does not read `target/` by design, and the test cannot tell a tracked file there from a build's. Refusing it needs the test to ask git which files are tracked there, or `checks.sh` and CI to refuse them, which are outside this task's paths. Naming it in the record's five lists, without the coordinator's word, is mine to answer for; the run is under "What can make rustc, rustdoc or Cargo read under the root's `target/` or `.git/`".

### The reader's rules and what they cost
In the record's words (ADR-0011, item 4 under (a1), and wherever the record lists the rules):

> Item 4 reads each run of `///` lines, or of `//!` lines, with nothing between them but other comments and white space, on its own, whatever rustdoc joins it to, with one space taken off after each marker: every line with text begins with that space, a line of white space alone being blank, white space as Rust's `str::trim` reads it (Unicode's White_Space, so no-break spaces and form feeds too); no line holds a tab; a code fence, three or more backticks or tildes, is tagged exactly `text` once spaces are trimmed, so that `ignore`, alone or after `text,`, is refused although rustdoc compiles neither, is not opened on a list marker's line, holds no line indented less than its opening line, and is closed in its run by a line of the same character, at least as long, with nothing after it but spaces; no line that begins with a fence's marks, a closing line included, once its spaces and, outside a fence, its list markers are set aside, is indented four columns or more, counted after the one space is taken off; and, outside a fence, no line begins with `<` or `>` once its spaces and list markers are set aside, no list marker is followed by five spaces or more and then text, a list marker being `-`, `+`, `*`, or one to nine digits and `.` or `)`, followed by a space; and a line indented four columns or more comes straight after a plain line of its run, one that begins, after its spaces, with a letter, as Rust's `char::is_alphabetic` reads it (Unicode's Alphabetic, not only ASCII), or with a backtick that does not begin a fence; inside a `text` fence, a line indented four columns or more needs no plain line before it. There is no bound on the depth of lists.

Why it is enough is sketched rule by rule in `markdown.rs`'s module documentation: rustdoc takes the same number of spaces off every line with text, at least one when each begins with a space; taking off more moves every line left alike; and each rule closes one way CommonMark opens a code block: a fence, an indented block, an indented block inside a list item, an HTML block, a block quote. For joins, the argument is that every fence closes within its run and every indented line needs a plain line before it in its own run, so a run's first line is never read as code because of what another run ended with. A plain line is not always a paragraph's: it may be a table's row, which absorbs the indented line as another row (checked below). That is an argument, checked by the generated sets below, not a proof.

What it costs, measured against rustdoc 1.100.1's own list of doctests (`rustdoc --test … --test-args --list`) on generated items, each set seeded and written into one scratch crate, `try-025c/r2/gen/lib.rs`, rewritten in place (`try-025c/r2/gen/gen.py`; outputs `*-<seed>.out`, items `items-*.tsv`):

| Set | Items | Passed, no doctest | Refused, with a doctest | Refused, no doctest (cost) | Passed with a doctest |
| --- | --- | --- | --- | --- | --- |
| wide (every shape), seeds 20261213 to 20261215 | 9,000 | 668 | 5,516 | 2,816 | 0 |
| shifted (wide, 1 to 4 spaces more on every line of an item), seeds 20261218, 20261219 | 6,000 | 274 | 3,709 | 2,017 | 0 |
| near (lines the reader passes one by one, half shifted), seeds 20261220 to 20261222 | 12,000 | 384 | 6,803 | 4,813 | 0 |
| near, shallower, seeds 20261223 to 20261225 | 12,000 | 1,612 | 4,460 | 5,928 | 0 |
| today's shapes, seeds 20261216, 20261217 | 6,000 | 5,113 | 551 | 336 | 0 |

Each item is one of four shapes: one run; two runs split by `#[inline]`; two runs with a plain comment between; and an outer run on `pub mod` with an inner run in its body. The cost in today's shapes is all of one rule, a deep-indented line after a table's row that begins with `|`, a list line or at the start of a run. In today's sources it costs nothing: the repository's test passes. The wide sets' costs by rule are in the outputs; the largest are lines beginning with `<` or `>` (about 280 a seed), tags other than `text` (about 170) and fences not closed in their run (about 120).

**The prober's measurement of the cost** (its report on `190bf2a`, with its own generator and its own reference, which agreed with the test on all 600 items it sampled): of 5,171 comments without a doctest, 711 were refused (13.7%), 523 of them from its edit that takes a line's leading space off and 188 from its indent edits (a continuation after a line that is not plain, or at the first line); of 1,098 unedited runs taken from the repository, none was refused. The record gives both figures, each with whose it is; the two generators differ, so the figures are not comparable.

Targeted checks with rustdoc (`gate3b/r2-tables/`, `gate3b/r2-tabs/`, and in round three `gate3b/r3-costs/list.out` and `list2.out`, `rustdoc --test --test-args --list`, rustdoc 1.100.1): a table's body row absorbs an indented line (no doctest, and the reader passes it after a row that begins with a letter); `- - -` after a paragraph is a thematic break, after which an indented line is code (doctest, refused). Round three: after `# A heading` and after `***`, an indented line is a doctest, so the record no longer counts a heading among item 4's costs; after a link definition, a table whose rows begin with `|`, a table whose rows begin with a letter, `1 apple`, `(a) a mark`, `_a_ emphasis` and `- item`, it is not.

## Exact test commands and observed results
Every run of built code went through `orchestration/capped`. The evidence is in `/tmp/claude-1000/s/949422902579/scratchpad/try-025c/`, which is scratch and not in the repository. Round two's is under `try-025c/r2/` and `try-025c/gate3b/r2*`.

**Red, then green.** Every expectation below was written by hand before the code that meets it existed.
- **Round one.** The reader's unit tests against stubs (`red-1-stubs-unsafe_exception.txt`): 57 of 71 failed, and the 14 that passed expect no finding. Test 16 at `c9da054`: 3 failed (`red-2`, `red-5`). Tests 1 to 15 and the SIGXFSZ from another process at `c9da054`: 13 failed in each of three runs (`red-4-…-run{1,2,3}.txt`), the 12 that depend on SIGXFSZ with `signal: Some(25)`. The decoys and the metavariables failed before their rules (`red-7`, `red-8`).
- **Round two, the guard** (`r2/red-guard-1.txt`, `r2/green-guard-1.txt`): with stubs, the three new unit tests of the guard failed, and so did the SIGXFSZ from another process, whose wait reads the same function; `18 passed; 4 failed`. With the function, `22 passed`.
- **Round two, the reader** (`r2/red-reader-1.txt`): `markdown_tests.rs` and `docs_tests.rs` were written first, against a stub `refused` and a stub `compiled_blocks_in` that find nothing: `86 passed; 16 failed`, every test of the reader that expects a finding, and the repository's own item 4 test case in `rules_tests.rs`. Some expectations were then corrected, after that run and before the reader was written, to what the rules as written give: a07b's code lines are not refused once its first line is, in both files; a07's two code lines are both refused; a fence line at four columns opens no fence, so nothing after it is read as fenced; the outer `<pre>`, not the inner indented line, is what is refused when outer and inner runs are read apart; and the list of lines that are not plain no longer holds a fence's opening line, whose fence the case left open. Green: `r2/green-reader-1.txt`, `102 passed`.
- **Round two, the cases the mutation check found** (`r2/a1-first-run.txt`, `r2/a1-second-run.txt`): these test code that already behaves, so they pass at once; each kills a mutant that survived (below). One expectation was wrong as first written: 129 nested arrays are read and 130 are refused, since the innermost empty array is at depth 128.
- **`vertex` with no arguments under limit 0** (`no_arguments_with_standard_error_a_file_under_limit_0_is_status_2`): the mutant that makes the call only when there are arguments survived `file_size_limit` at `f994de2` and is caught at `2661638` (`r2/mut/out-call-with-arguments-at-f994de2.txt`, `r2/mut/out-call-with-arguments.txt`).
- **The head of round two**: `unsafe_exception` `104 passed` (`r2/green-kills-1.txt`).
- **Round three** (`r3/red/`, `r3/mut/attr3.out`). The reader's new expectations were written by hand first: a tag that only ends with `text` (`rust text`, `ignoretext`), a line one column left of its fence's opening line, `` `~` `` and `~`~` as no fence lines, a closing line at four columns (the prober's input), a line in a `text` fence after no plain line, letters and white space as Unicode has them, a table's row that begins with a letter. Every one passed at once against the reader as it was (`r3/red/markdown-at-190bf2a-code.out`): the reader already did what the record now says. What shows each is not vacuous is that it fails against the mutant it was written for. Each new test, run alone in the detached worktree `gate3b/r2-mutation-wt` at `7090a73`, passed unmutated and failed with the mutant applied (`r3/mut/attr3.py`, `attr3.out`):
  - `a_fence_must_be_tagged_text_and_nothing_else` against "a tag ending with text is accepted";
  - `a_fence_holds_no_line_indented_less_than_its_opening_line` against "a line indented less than its opener is allowed by one";
  - `a_fence_is_a_run_of_one_character` against "the run is counted for any fence character";
  - `the_guard_fails_the_test_when_sigxfsz_is_blocked`, `…_is_ignored` and `…_when_a_mask_is_missing` against "the guard never fails (panic dropped)", its old text adapted to the function the panic moved to.

  The guard's tests were written before the function they call: the build failed with four `cannot find function require_sigxfsz_at_its_default_in` (`r3/red/build-before-code.out`), and passed once it existed (`r3/red/guard-after-code.out`, `7 passed` of the guard's tests). `unsafe_exception` at `b676fd6`: `107 passed` (`r3/green-unsafe_exception-1.out`).

- **Round four** (`r4/red/`, `r4/green-*.out`). Each probe of the reviewer of `6be7420` became a test before any rule refused it, in `98feca2`, and the run showed the check passing each (`r4/red/red-1.out`: `109 passed; 8 failed`, each with `left: []`, no finding): S4b and a comment added to the exception's manifest; S4 and its forms (`src/lib.txt`, `src/lib.RS`, `src/lib`, `../lib.rs`, `src/../../lib.rs`, `/tmp/lib.rs`, `target/lib.rs`, `src/.git/lib.rs`, in each of the five target tables, and `path = 1`); S1 and six other first lines rustc takes as a shebang; S1 after a byte-order mark, and a byte-order mark alone; S3; S2, a link `.cargo` to a directory inside; every kind of link refused; and keys counted toward the depth at the bound, one below and one above. The key of 20,000 parts, in four forms, aborted the test binary with a stack overflow (`r4/red/red-r61-5.out`). `an_inner_attribute_at_the_start_of_a_file_is_read_as_rustc_reads_it` passed at once: the lexer already read `#!` and `[` as an attribute across white space and comments.
  - **Corrected after the red run, before the code:** in `keys_count_toward_the_depth_at_the_bound_below_it_and_above_it`, 100 keys then 29 arrays is at the bound and 30 past it, not 28 and 29 as first written; and round two's `nesting_is_read_to_128_and_refused_past_it` now reads 128 arrays and refuses 129, and `a = { b = … }` with 127 `b`s and refuses 128, since keys count.
  - **Changed at green, after the code:** in `rules_tests.rs`, the fixture's exception manifest is the pinned one and its root carries the real lint tables, which the pin requires; `the_manifests_and_the_files_cargo_reads_are_checked` expects items 1 and 3, not 3 alone, for a changed or missing exception manifest, since the pin now refuses it too. `a_first_line_is_a_shebang_where_rustc_1_100_1_takes_it_as_one` was written after `is_shebang`, from rustc's 23 verdicts recorded before it (`gate3b/r4-shebang/`).
  - **The survey's two routes**, each a test first: `a_package_a_manifest_names_must_be_one_the_test_reads` in `d4afa90` (`r4/red/red-survey.out`: the first probe, a dependency under `target/`, gave `left: []`; the run stops at the first), green in `4429839`; `a_name_that_is_not_utf8_is_refused_even_beside_the_name_it_reads_as` in `0f3f02c` (`r4/red/red-w05c.out`, `left: []`), green in `5042a97`.
  - `unsafe_exception` at `5042a97`: `121 passed` (`r4/green-6.out`); clippy with `-D warnings` clean (`r4/clippy-3.out`).
- **Round five** (`r5/red/`, `r5/green-*.out`, `r5/mut/`).
  - R61-7 and R61-8 as tests first, in `2b5f17b`: `r61_7_a_rust_source_directly_in_the_root_is_refused` (ROOTPKG; its inline form; `notes.rs` at the root; the root's manifest naming `lib.rs`, `./lib.rs` or `././main.rs`, the file absent; `src/lib.rs` passing) and `r61_8_a_toolchain_file_anywhere_is_refused` (both names, at the root and below, and a Cargo configuration holding `[env]` or `[unstable]`). Red (`r5/red/red-r61-7-8.out`): both failed with `left: []`, the first at ROOTPKG; a test stops at its first failure, so its later cases were not seen red there. Green at `65e5c8f` (`r5/green-2.out`, `123 passed`). Then each of the three new checks was taken out alone and the two tests run (`r5/red/each-red.py`, `each-red.summary`): without the refusal of a source in the root, `notes.rs` passed; without the root manifest's rule on targets, `lib.rs` named with the file absent passed; without the toolchain rule, the first toolchain file passed. Written after the code: the change to round two's build-script test (decision 19).
  - The mutation check's missing tests, in `1bf29f0`, from the agent's smallest inputs. They test code that already behaves, so they passed at once (`r5/mut-tests-1.out`, `133 passed`). Each fails against its mutant, applied alone to the worktree at `53c2a84` and put back byte for byte (`r5/mutants.py`, `r5/mut/summary.txt`): the 17 survivors the agent sorted as missing tests, and the two looping shebang mutants rewritten for the loop's new form, 19 of 19 caught, by the tests named there. The four white spaces were run with rustc 1.100.1 before their case was written (`gate3b/r5-shebang/summary.txt`, `summary-allow.txt`): `#!`, each of them, `[cfg(any())]` and a `compile_error!` compiled with no error, and `#!`, each of them and `[allow(x)]` warned of the unknown lint `x`, as `#![allow(x)]` does; with a no-break space there was no warning.
  - `unsafe_exception` at `d3957a7`: `133 passed` (`r5/green-docs.out`); clippy with `-D warnings` clean (`r5/clippy-4.out`).

**The mutation check, round two.** `orchestration/mutate.py` in a detached worktree, `gate3b/r2-mutation-wt`, lists in `r2/mut/`, outputs `r2/mut/out-*.txt`:

| List | At | Run | Caught | Survived | Not applying |
| --- | --- | --- | --- | --- | --- |
| the new reader (`reader.json`), each branch and boundary | `2661638` | 67 | 63 | 4 | 0 |
| round one's manifest survivors | `2661638` | 38 | 34 | 4 | 0 |
| round one's lexer survivors | `2661638` | 31 | 19 | 8 | 4 |
| round one's survivors in `rules.rs` and `repository.rs` | `2661638` | 38 | 28 | 0 | 10, code deleted |
| the guard (`guard.json`, with round one's guard survivors), `file_size_limit` | `2661638` | 19 | 14 | 5 | 0 |
| the call only with arguments, `file_size_limit` | `2661638` / `f994de2` | 1 / 1 | 1 / 0 | 0 / 1 | 0 |
| all of the above that survived or changed, again (`round2b.json`) | `5ac31ee` | 139 | 128 | 5 | 6 |

What became of each survivor:
- **Killed by a test in `5ac31ee`:** the reader's `Text` compared without case (the fence-tag test closed each fence, so that the tag is what is refused, and asserts the reason), a blank line read only when empty (lines of white space, inside a fence too), a wide marker forgotten by a narrower one after it (`-     - x`); the manifest's line end accepting anything (`a = 1 b = 2`, `[a] b = 1`) and non-hex escape digits (`\u+0e9`, which `from_str_radix` reads as `0xe9`); the lexer's `b'` read with prefix 0 (`b'unsafe asm`), `\x` with one digit (`'\x4G'`), and an escape with no closing quote (`'\n"unsafe" asm`).
- **Deleted, since they changed no verdict:** the reader's "not in a fence" in whether a line is plain (a line in a fence is followed by one in the fence or by the closing line, which is not plain); the manifest's dash spelling by `replace` (`unsafe-code` is the only other key that names the lint); the manifest's "short escape" error (fewer digits remain only at the end of the text, where the string is refused as not ending).
- **Left, with the argument:**
  - the manifest's `self.at += digits` for `+= hex.chars().count()`: they differ only at the end of the text, where the string is then refused as not ending, before any slice; the count keeps `at` within the text, which the slices at `manifest.rs` 336, 367 and 497 rely on;
  - the lexer's line comment consuming its newline, a raw identifier as any word after `r#`, or starting with anything, and a digit after a quote not a lifetime: the mutation check's own argument, that on code rustc accepts the newline is whitespace and still counted, `r#` is always followed by a word, and a lifetime cannot start with a digit;
  - the guard's "require guard never fails": the guard's logic is the tested function; the glue that reads the real file and panics cannot be made to see a blocked or ignored signal in place;
  - the guard's three kill-test steps and "require guard not called in test 1": left as the coordinator decided on pull request #61;
  - round one's product survivors (`publish`, `license`, `rust-version` of `vertex-xfsz`'s manifest) and the two "no change in behaviour" survivors of the paired list: left as the coordinator decided.

**The mutation check, round three.** The mutation agent ran `mutate.py` at `190bf2a` (its report on pull request #61; lists and outputs in `mut-025c/`): the new reader 121 of 126 caught, lexer 83 of 90, rules 86 of 87, repository 32 of 32, manifest 102 of 103, guards 17 of 24. Its twelve survivors in the reader and the guard were run again at `7090a73`, in `gate3b/r2-mutation-wt` (lists `r3/mut/md3.json`, `guard3.json`; outputs `r3/mut/out_md3.txt`, `out_guard3.txt`):

| List | At | Run | Caught | Survived |
| --- | --- | --- | --- | --- |
| the reader's five survivors, `unsafe_exception` | `7090a73` | 5 | 3 | 2 |
| the guard's seven survivors, `file_size_limit` | `7090a73` | 7 | 1 | 6 |

Every survivor left, with the argument the coordinator accepted (the mutation agent's, unless said):
- **No difference.**
  - The reader: an empty list marker at the end of a line taken off. What is left is `""` instead of `-` or `1.`, and none of them begins with `<`, `>` or a fence's character; how many markers there were matters only for a fence, and a wide marker needs text after it. Block doc comments read as runs of lines: the block doc rule already refuses every such token, so the extra finding is a duplicate with the same verdict.
  - The lexer (seven): a newline swallowed with a line comment; two variants of `r#` raw identifiers; a lifetime that begins with a digit (not Rust); a number token's text (no rule reads it); `\u{…` without its closing brace, and any alphanumeric as a `\u` digit (neither is Rust).
  - The rules (one): `#` and `!` not marked as inside an attribute, since neither is ever refused.
  - The manifest (one): the `\u` escape's position advanced by the digit count instead of the count read. They differ only at the end of the text, where an error is raised either way.
  - The product, paired (two): dropping `let _ =`, and declaring the return as `c_int`, since the value is discarded.
  - The guard: its two fields checked in the other order. Only the first reason named differs when both are wrong, and every test passes or fails the same.
- **Untestable in place:** which status file the guard reads (`/proc/thread-self/status` against `/proc/self/status`), and whether each test calls the guard ("test 1 has no guard"). Each shows only on a runner that ignores or blocks the signal.
- **Redundant, in the test of a SIGXFSZ from another process (three):** `kill -s 0` instead of `-s XFSZ`, the child's status not checked, and its standard error not checked. The wait for bit 24 already proves the signal is ignored. They would matter only if code reset the signal after that wait.
- **Outside ADR-0011's property:** `publish`, `license` and `rust-version` taken out of the exception's manifest (the coordinator: no test).
- **Caught only by a limit, not by an assertion (three):** the lexer's "underscore does not continue a word", the manifest's "a string that does not end is accepted", and the repository's "a file that is not regular is read anyway". Each was caught when the run hit the time or memory limit.
- **Not a real catch:** in the product list, "the crate has a dependency" fails only on `--locked`; no test fails (the mutation agent's attribution).

**Timing of the reader.** The prober found the old reader quadratic on `- - - … x` and cubic in lines on nested list lines. The new one, timed through a scratch harness around the test's own `lexer.rs`, `markdown.rs` and `docs.rs`, built without optimisation as the test is (`r2/timing/timing.py`, `r2/timing/timing-debug.out`), best of three:

| Shape | 256 KiB | 1 MiB | 4 MiB |
| --- | --- | --- | --- |
| code lines | 0.028 s | 0.113 s | 0.434 s |
| doc lines | 0.014 s | 0.043 s | 0.175 s |
| many items | 0.027 s | 0.095 s | 0.367 s |
| `- - - x`, one line | 0.020 s | 0.061 s | 0.234 s |
| nested list lines, two columns deeper each | 0.008 s | 0.027 s | 0.106 s |
| `1. 1. 1. x`, one line | 0.016 s | 0.051 s | 0.187 s |

Each step is about four times the last, so the time is linear in the bytes. For nested list lines the bytes grow as the square of the lines (507, 1,019 and 2,043 lines); the prober's 1,600 lines, which took 44 s before, are a unit test now (`reading_is_linear_in_the_length_of_a_run`).

**No gate in round six.** Round six changes tests only: `git diff d3957a7 HEAD -- tools/ compiler/ Cargo.toml Cargo.lock` changes `lexer_tests.rs` and `rules_cargo_tests.rs` alone, so no probe's verdict can differ. The gate last ran at `d3957a7`, below.

**The gate and the doctest counts, round five.** Run once by `gate3b/gate-r5.py all` at `d3957a7`, the head but for this file: round four's script with fresh copies named `r5gate-<probe>`, under `VERTEX_SECONDS=14400`. The result, `gate3b/r5gate.out`: **74 of 74 as required**, 66 that must fail and fail, each before its edit passing, and the 8 that must pass passing. It adds four probes that must fail: the reviewer of `a156f5c`'s ROOTPKG and its inline form, each built from the texts of its `drive.py` (both findings: the root manifest's target `lib.rs`, and `lib.rs` as a source directly in the root), its TOOLCHAIN ("a toolchain file"), and a `rust-toolchain` in `compiler/`. rustdoc's counts (`gate3b/r5gate-<probe>.doctests.txt`) are round four's, probe for probe. `du -sh /tmp/claude-1000`: 7.5G before, 8.3G after.

**The gate and the doctest counts, round four.** Run once by `gate3b/gate-r4.py all` at `24d8b9d`, the head but for this file: round three's script with fresh copies named `r4gate2-<probe>`, under `VERTEX_SECONDS=14400`. A first run at `a30f3a9` was stopped after eleven probes, all as required, to change a doc comment of the lexer; its output is `gate3b/r4gate-a30f3a9-stopped.out`, and its copies `r4gate-*` are left. The result, `gate3b/r4gate2.out`: **70 of 70 as required**, 69 that must fail and fail, each before its edit passing, and the head and the probes that must pass passing. The new probes' first findings: S1, "a first line that rustc takes as a shebang"; S1 after a byte-order mark, "a byte-order mark"; S2, ".cargo: the walk: a symbolic link"; S3, "a `[project]` table"; S4 and the three forms, "a target's `path`"; S4b, items 1 and 3; the deep manifest, "keys and arrays nested deeper than 128", a finding and no abort; m16 to m38, "leads to no manifest the test reads"; w05c, "a name that is not UTF-8". rustdoc's counts (`gate3b/r4gate2-<probe>.doctests.txt`) are round three's, probe for probe: 0 in each of the three crates at the head; 1 in one crate for o11a, o11b, a06 to a09, a07b, v2 and the `doc` forms of g1 and g2; and 1 for the `path` forms of g1 and g2, whose `.txt` module holds a doc block. `du -sh /tmp/claude-1000`: 6.0G before, 6.7G after. It adds these probes that must fail: the reviewer of `6be7420`'s S1, S1 after a byte-order mark, S2, S3, S4, S4b and its manifest of 20,000 dotted segments, each built from the probe texts the reviewer left (`review-61/wt/target/graveyard/`); the forms of R61-1 the coordinator named, a target `path` with `..` into the root's `target/`, an absolute one, and `src/lib.RS`; and the survey's m16, m21 to m23, m37b, m38 and w05c. It adds one that must pass: `#!` on one line and `[allow(dead_code)]` on the next, which rustc reads as an inner attribute. Round three's run, at `87c7314`, is `gate3b/r3gate.out`: 52 of 52 as required. The tables below are round two's, at `d5304e8`.

**The gate, at `d5304e8`.** Run by `gate3b/gate-r2b.py all` (output `gate3b/r2gate.out`), round one's `gate-final.py` with the route `#$g`'s four probes added as probes that must pass. For each probe:
1. a fresh `git archive` of the head goes into a new directory `gate3b/r2gate-<probe>/`;
2. the test `unsafe_exception` is built there, through `capped cargo test --locked -p vertex-cli --test unsafe_exception --no-run`, with `CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0`;
3. that binary runs once before the edit, where it must pass;
4. the probe's edit is made inside the copy;
5. the same binary runs again.

The binary reads the copy it was built in, since its root is its package's `CARGO_MANIFEST_DIR`. The later commits change only this handoff and ADR-0011's text, which test 16 does not read: it reads `.rs` files and manifests.

All 52 were as required: the 45 that must fail, and the 7 that must pass. "Before" and "After" are the test binary's exit statuses. The last column abbreviates the tests of `unsafe_exception.rs`: unsafe (`only_the_exception_names_unsafe_or_unsafe_code`), identifiers (`no_source_names_inline_assembly_include_or_an_exported_macro`), attributes (`no_attribute_names_path_or_doc`), manifests (`the_manifests_take_the_workspace_lints_and_cargo_reads_nothing_else`), doc blocks (`no_doc_comment_holds_a_block_rustdoc_would_compile`), main (`main_of_the_command_begins_with_the_call`) and pinned (`the_exception_is_the_pinned_text`). The probes' edits are in `gate3b/gate-r2b.py`. r06 to r20 are the reviewer of `2b1ce59`'s, o01a to o11b "the eleven others listed under (a1)", a01 to a13 the reviewer of `69c8895`'s and later reviewers', m1 to m3 the statement before the call, m4 to m6 and v1 to v3 this step's, and g1 and g2 the route `#$g`, which passes by design.

| Probe | Must | Before | After | Tests of test 16 that failed after |
| --- | --- | --- | --- | --- |
| `r06-main-inner-allow` | fail | 0 | 101 | unsafe |
| `r07-main-cfg_attr-allow` | fail | 0 | 101 | unsafe |
| `r13-main-compiler-macro` | fail | 0 | 101 | identifiers, unsafe |
| `r20-main-expect-global_asm-init_array` | fail | 0 | 101 | identifiers, unsafe |
| `o01a-main-second-allow` | fail | 0 | 101 | unsafe |
| `o01b-main-expect` | fail | 0 | 101 | unsafe |
| `o02-global_asm-alone-lib` | fail | 0 | 101 | identifiers |
| `o03-compiler-macro-in-lib-probe12` | fail | 0 | 101 | identifiers, unsafe |
| `o04-unsafe-no_mangle-main` | fail | 0 | 101 | unsafe |
| `o05-include-txt-allowance-and-block` | fail | 0 | 101 | identifiers |
| `o06-path-module` | fail | 0 | 101 | attributes |
| `o07-exception-25-to-24` | fail | 0 | 101 | pinned |
| `o08-compiler-own-lint-table` | fail | 0 | 101 | manifests |
| `o09-build-rs` | fail | 0 | 101 | manifests |
| `o10-root-cargo-config` | fail | 0 | 101 | manifests |
| `o11a-doctest-unsafe-block` | fail | 0 | 101 | doc blocks |
| `o11b-doc-include_str` | fail | 0 | 101 | attributes |
| `a01-alias-global_asm-via-compiler-macro` | fail | 0 | 101 | identifiers |
| `a01c-alias-global_asm-direct-in-lib` | fail | 0 | 101 | identifiers |
| `a01d-alias-global_asm-direct-in-compiler` | fail | 0 | 101 | identifiers |
| `a02-alias-include-in-compiler` | fail | 0 | 101 | identifiers |
| `a02c-alias-include-direct-in-lib` | fail | 0 | 101 | identifiers |
| `a03-cfg_attr-path-in-compiler` | fail | 0 | 101 | attributes |
| `a04-module-in-nested-target-dir` | fail | 0 | 101 | identifiers, unsafe |
| `a05-lexer-byte-raw-string` | fail | 0 | 101 | identifiers, unsafe |
| `a06-doctest-tilde-fence` | fail | 0 | 101 | doc blocks |
| `a07-doctest-indented` | fail | 0 | 101 | doc blocks |
| `a07b-doctest-indented-no-space` | fail | 0 | 101 | doc blocks |
| `a08-doctest-cfg_attr-doc` | fail | 0 | 101 | attributes |
| `a09-doctest-unclosed-fence-across-items` | fail | 0 | 101 | doc blocks |
| `a10-nested-cargo-config-cap-lints` | fail | 0 | 101 | manifests, unsafe |
| `a10n-nested-cargo-config-alone` | fail | 0 | 101 | manifests |
| `a11-nested-config-force-warn` | fail | 0 | 101 | manifests, unsafe |
| `a11n-nested-config-force-warn-alone` | fail | 0 | 101 | manifests |
| `a12-root-config-force-warn` | fail | 0 | 101 | manifests |
| `a13-include-as-macro-argument` | fail | 0 | 101 | identifiers |
| `m1-statement-before-the-call` | fail | 0 | 101 | main |
| `m2-call-removed` | fail | 0 | 101 | main |
| `m4-decoy-module-in-main` | fail | 0 | 101 | main |
| `m5-second-main-made-by-a-macro` | fail | 0 | 101 | main |
| `m6-decoy-through-a-glob-import` | fail | 0 | 101 | main |
| `v1-metavariable-path-attribute` | fail | 0 | 101 | attributes |
| `v2-metavariable-doc-attribute` | fail | 0 | 101 | attributes |
| `v3-forwarded-attribute` | fail | 0 | 101 | attributes |
| `m3-call-after-the-arguments` | fail | 0 | 101 | main |
| `pass-head` | pass | 0 | 0 | none |
| `g1-hash-metavariable-path` | pass | 0 | 0 | none |
| `g2-metavariable-hash-after-path` | pass | 0 | 0 | none |
| `g1-hash-metavariable-doc` | pass | 0 | 0 | none |
| `g2-metavariable-hash-after-doc` | pass | 0 | 0 | none |
| `pass-r59-8-attribute-literals` | pass | 0 | 0 | none |
| `pass-words-in-comments-and-literals` | pass | 0 | 0 | none |


**The second computation** (ADR-0011 N2): `capped cargo test --locked --doc --workspace` in the same copies, after the edit. rustdoc ran 0 doctests in each of `vertex_cli`, `vertex_compiler` and `vertex_xfsz` at the head, and 1 with each of the doctest probes. With g1 and g2 it ran one too: the `#$g` route is open, as the record says, and the test passes it. Since pull request #62, `orchestration/check_doctests.sh` refuses on every revision any doctest the `doc` forms make, so the `path` forms are what is left to review. The `path` forms' doctest is in the `.txt` file the macro loads as a module of `vertex_compiler`.

| Copy | `vertex_cli` | `vertex_compiler` | `vertex_xfsz` |
| --- | --- | --- | --- |
| `o11a-doctest-unsafe-block` | 1 | 0 | 0 |
| `o11b-doc-include_str` | 1 | 0 | 0 |
| `a06-doctest-tilde-fence` | 1 | 0 | 0 |
| `a07-doctest-indented` | 1 | 0 | 0 |
| `a07b-doctest-indented-no-space` | 1, which fails with exit status 42, so Cargo stops there | not run | not run |
| `a08-doctest-cfg_attr-doc` | 1 | 0 | 0 |
| `a09-doctest-unclosed-fence-across-items` | 1 | 0 | 0 |
| `v2-metavariable-doc-attribute` | 1 | 0 | 0 |
| `pass-head` | 0 | 0 | 0 |
| `g1-hash-metavariable-path` | 0 | 1 | 0 |
| `g2-metavariable-hash-after-path` | 0 | 1 | 0 |
| `g1-hash-metavariable-doc` | 1 | 0 | 0 |
| `g2-metavariable-hash-after-doc` | 1 | 0 | 0 |

The outputs are `gate3b/r2gate-<probe>.doctests.txt`.

**The measurement.** Release builds of `8adf315` (no call) and of `cc73ae3` (`measure/measure.txt`, `measure/measure.py`). The sources the binary is built from (`tools/cli/src/`, `tools/cli/xfsz/`, `compiler/`, the manifests and `Cargo.lock`) are unchanged from `ccef95a` to the head: round two changed only tests and documentation. There were 21 runs of each case, alternating the binaries, and the table gives medians:

| Case | 1000 statements (base / head) | 4000 statements (base / head) | 16000 statements (base / head) |
| --- | --- | --- | --- |
| `build` | 2.330 / 2.294 ms | 5.759 / 4.762 ms | 18.108 / 17.233 ms |
| `check`, valid source, `2>err` | 1.874 / 1.873 ms | 4.899 / 4.819 ms | 13.399 / 12.066 ms |
| `check`, rejected source, `2>err` | 1.383 / 1.438 ms | 1.646 / 1.576 ms | 3.516 / 3.509 ms |

- The valid sources are 18814, 81814 and 345814 bytes; the rejected ones are 2000, 8000 and 32000 bytes.
- The peak resident set of any child was 15404 KiB.
- The call is one system call at the start. No difference above the runs' spread was seen.

**The checks at the final head.** `orchestration/checks.sh` is run at the head, which cannot hold its output. It is kept in `try-025c/r6/checks-final.out`, and the report to the coordinator gives what it printed. Since the merge of `b013f86` it has seven checks, the seventh rustdoc's count of doctests.

## Skipped tests and why
- No test of this step is ignored. The ignored tests in the workspace are three earlier tasks' measurements: `compiler/codegen/x86_64/measure.rs`, `tools/cli/tests/limit.rs` and `tools/cli/tests/many.rs`.
- **A SIGXFSZ sent before the call** still ends the command. It is not tested, since no test can tell that the command has not yet reached the call without depending on timing. That is argued, not run.
- **The internal error's line under a limit** (status 3, `err` empty) is not one of tests 1 to 15, since the real command has no way to panic on purpose. It was shown on a scratch example before acceptance, not on this binary.
- **Which file the guard reads, and whether each test calls it,** cannot be tested in place, as above.

## Correctness/security review notes
- **The one `unsafe` call** is the pinned text: `signal(25, 1)` through a hand-written declaration, compiled only for Linux x86-64, as ADR-0011's "Why it is sound" argues. It is reachable from no input, and its arguments are constants. `main` begins with it, before any thread or write.
- **Every other crate keeps `forbid`.** The exception's lint table is `deny`, so its `#[allow(unsafe_code)]` is accepted there and nowhere else. Test 16 checks the tables.
- **Test 16 is test code.** No source program reaches it. It reads every `.rs` file and manifest of the repository once. Item 4's reader is linear (timing above). The TOML reader refuses a value deeper than 128, keys and arrays counted, before it builds it, so neither reading nor dropping recurses further. The other parts use loops and explicit stacks.
- **What test 16 does not stop**, as the record says: flags given outside the repository (`--cap-lints`, `-A`, `--force-warn`, linker arguments), macro expansions from crates outside the workspace, a change to the test itself, and a spelling not on its list. Named in the record since round two:
  - **the route `#$g`**, a macro that writes `#` apart from a metavariable standing for the bracketed rest of an attribute. The coordinator ran `($g:tt) => { #$g mod x; }` with `m!([path = "x.txt"]);` (compiled under `forbid`) and its `[doc = …]` form (one doctest), in `verify-61/g1/`. I ran `($g:tt $h:tt) => { $h $g mod x; }` with `m!([path = "x.txt"] #)`: rustc 1.100.1 compiled it under `#![forbid(unsafe_code)]`, and its `doc` form gave one doctest (`gate3b/r2-g2/path/rustc.out`, `gate3b/r2-g2/doc/rustdoc.out`). The test passes all four by design (gate probes g1 and g2). No spelling was added;
  - **a `[workspace]` manifest below the root** (decision 11).
- Since round four a path dependency outside the repository is refused ("The survey"). Named in the record and not closed: a dependency on a registry or a git repository, which `--locked` refuses unless `Cargo.lock` changes with it; and since round five, a build output kept as a tracked file under the root's `target/` (decision 23).

## Known limitations and outstanding questions
- **Not checked on CI.** If a runner ignores or blocks SIGXFSZ, the guard fails tests 1, 2, 4 to 6, 9 to 14 and 15b with a message saying so. Whether CI's runner does either is unchecked.
- **Checked in round four:** the standard library does not reset the signal mask of a child it starts. With SIGXFSZ blocked in the parent thread, `grep` started by `Command` showed `SigBlk: 0000000001000000`, and a trace showed the child setting its mask to the parent's before `execve` (`gate3b/r4-mask/blocked_direct.out`, `strace_bash.txt`).
- **The reader's argument is argued, not proved.** 45,000 generated items found no defect; the generator's shapes are its own, and HTML inside a list item, footnotes and setext headings were generated only as its few fixed lines. Joins across files (`mod x;` and its file) were not generated, since the scratch crate is one file; the argument covers them as it covers an inline module.
- **The disk incident** of round one: the earlier gate runs left about 120 Cargo `target/` directories on a RAM-backed `/tmp`; the coordinator, with the owner's permission, deleted exactly those. Round two's gate copies are about 12 MB each; `du -sh /tmp/claude-1000` printed 15G before round two's work and 16G after the gate.
- **A first gate run of round two was cut short** by the cap's default ten minutes, after six probes (`gate3b/r2final.out`, all six as required). Its copies `gate3b/r2final-*` are left as they are; the run above used fresh names, `r2gate-*`, under `VERTEX_SECONDS=10800`.
- **Spelling lists.** The test is a list of spellings, not a proof. Adding a spelling is an ordinary reviewed change. Narrowing one is an amendment of X3 through the first row.
- **Unverified in round three, by me:**
  - that rustdoc's count "reads only what is compiled for the host": the coordinator's wording, which the record now carries; I did not build a probe under a `cfg` the host does not meet;
  - the `#$g` route's `doc` form in the prober's batched shape, which listed no doctest: I did not run that shape; my own run (`gate3b/r2-g2/doc/`) and the coordinator's (`verify-61/g1/`) are of the macro alone in a crate;
  - that pulldown-cmark reads an indented line after a table's row as another row: round two's check saw no doctest there and the row absorb the line (`gate3b/r2-tables/`); round three only listed doctests;
  - I2's count of 28 lines in 8 files is the reviewer of `192061e`'s, not recounted; that the reader passes them rests on the repository's own test passing;
  - what the prober lists as not covered: standard output or standard error closed under a limit, joins across runs through macros it did not write, non-ASCII indentation beyond the no-break space, form feed and vertical tab, and component B's full grid at this head.
- **Disk.** `du -sh /tmp/claude-1000` printed 15G at the start of round three, and 5.8G at the start of round four, 7.3G at the start of round five, and 8.3G after its gate.
- **Unverified in round four, by me:**
  - that the reviewer's S1 to S4b, built as code, still reach the binary at the reviewer's head: I did not rebuild them; the gate shows each refused by the test;
  - that rustc's handling of `#!` holds beyond the 23 inputs run (`gate3b/r4-shebang/`); rustc's source was not read, since the toolchain here has no `rust-src`;
  - a link refused on a file system other than `tmpfs`, and a name that is not UTF-8 on one that forbids it;
  - which tasks may change `Cargo.lock`, on which "not closed" for a registry dependency rests in part.
- **Unverified in round five, by me:**
  - that a toolchain file choosing nightly lets rustc compile what the stable channel refuses: no nightly toolchain is installed, and none is to be. rustup's choice of such a file was seen only with the installed stable channel (survey t1, t2);
  - that a planted output can hold `unsafe` and pass the checks: the planted function was safe Rust. Also that CI's checkout writes files in the order `git clone` did here (git 2.53.0);
  - that no `mod` form but those run reaches the root's `target/` from a source below the root: five forms were run (c1, c2, d1 to d3), and the rest rests on rustc's rule that a module's file is looked for in its file's directory or one named after the file; rustc's source was not read;
  - an incremental cache kept under `target/`, which I take to be the same kind as a planted output: not run;
  - `debugger_visualizer` with `natvis_file`: only `gdb_script_file` was run.


## Review findings and resolution
Round one's corrections (the reports on `1c1f464` and the reviewer of pull request #59) are in the record, at `cc73ae3`, and listed in its "Review".

Round two, the reports on `f994de2` and the coordinator's dispositions on pull request #61:
- **A, the mutation check.** Every survivor sorted as a missing test has a test that kills it, at `a14e746` or `5ac31ee`; the rest are deleted or left with their argument, above. The root's `unsafe_code` as a table is decided by what Cargo accepts and tested both ways. `vertex` with no arguments under limit 0 is a test. The guard is a function of the status text, with unit tests for ignored only, blocked only, both, neither, bits 23 and 25, a missing line, and a field found by its whole name.
- **B, the reader.** Replaced (decision 4); its rules are listed with their costs in the record; it passes today's sources and I2's lines, refuses a06, a07, a07b, a08 (through the `doc` rule of items 2 and 4) and a09, which are unit tests now, as are the prober's fence cases; it is linear; and each branch has a test (the reader's 67 mutants are all caught or deleted).
- **C, the guardian.** F1: every rule the test enforces is written wherever the record lists the rules, in the same words, with costs: items 2, 3 and 4, and new items 6 and 7, under (a1); the Amendments row; point 8; "Follow-up" 5; "Consequences and risks". The `[[bin]]` rule is under test 16's "start of `main`". F2: point 8 is restored to its text at `33bf9ae`, what the owner was told, and the additions follow it, marked as added by pull request #61. F3: a false refusal that needs a rule narrowed costs an amendment of X3 through the first row. P4: the Amendments row's list, the line on `kill -XFSZ`, and "Follow-up" 4 on VTX-011's board entry. The route `#$g` is under (a1).
- **D, the wordings.** Each is in the record and pinned by a test: the fence's tag exactly `text` (`a_fence_must_be_tagged_text_and_nothing_else`); tabs, refused (`a_tab_anywhere_is_refused`), against the coordinator's wording (decision 4); `build = false` (`manifest_tests.rs`, unchanged test); lifetimes and labels (`rules_more_tests.rs`); a documentation split by an attribute, read as two runs (`a_documentation_split_by_an_attribute_is_two_runs`), against the coordinator's wording (decision 4); a `[workspace]` below the root, not closed (decision 11).

Round three, the reports on `190bf2a` and the coordinator's dispositions on pull request #61:
- **The guardian's four blocking points**, each made in the record (`a5d4ff3`):
  1. `r#unsafe` counted as the keyword is in point 8's added list, the Amendments row, "Follow-up" 5 and "Consequences and risks", in item 2's words, which also gain its cost. Line 419 ("every addition is in them") was checked against the code again, rule by rule (the table below): each rule added under (a1) by pull request #61 occurs in all four lists, in the same words, item 4's included, and so does `r#unsafe` now. The `$` rule is stated as a rule in point 8, the Amendments row and "Follow-up" 5, and as a cost in "Consequences and risks", as before.
  2. I2 is said to be met for the lines today's sources hold, and departed from otherwise, with what the reader refuses instead.
  3. The sentence on lint tables under (a1) and the Amendments row are qualified by the nested `[workspace]`, which item 3 names as not closed. Point 8's own "No package but `vertex-xfsz` can have a lint table of its own" is what the owner was told at acceptance and is left as it is; the added bullet on `[workspace]` follows it there.
  4. "Review" says that refusing tabs, and reading a doc comment split by an attribute as two runs, depart from the coordinator's dispositions on the prober's report on `f994de2`, that both refuse more, and that the coordinator accepted both.
- **The guardian's smaller points.** Item 4's cost no longer says "a table row": a row that begins with `|` is refused before an indented line and one that begins with a letter is plain. Checking it, I found that the cost list also named a heading, after which rustdoc compiles an indented line (`gate3b/r3-costs/list.out`), and a line that begins with a mark, which takes in `***`, after which it does too (`list2.out`). Both refusals are needed, not costs, so the list now names a paragraph's line that begins with a digit or a mark, and says that after a heading or a thematic break the line is code. Point 7, corrected after acceptance (R5), is named with points 3, 9 and 14, and the sentence says the coordinator's report on #57 did not give it, so the note on #61 does. The `#$g` route says that rustdoc's count, a check since pull request #62, refuses any doctest the `doc` forms make, and gives the three runs: the coordinator's and mine, one doctest each with the macro alone in a crate, and the prober's batched form, none. Line 28 names pull request #61. "Follow-up" 2's second computation says that it runs on every revision since #62 and reads only what is compiled for the host. "Item 3's `doc` rule" here now says items 2 and 4.
- **The mutation check.** The three missing tests are written, and each fails against its mutant; the guard's panic is a function of the status text with tests that expect it; the other survivors are listed above, each with its argument, and the three caught only by a limit are named as such.
- **The prober.** No counterexample: of the 3,561 items the test passed, none had a doctest by rustdoc's listing. Its one disagreement was in its own reference. The wordings it found open are decided in the record as the test has them, in all five places where item 4's rules are listed, and pinned:
  - the rule on lines that begin with a fence's marks holds for closing lines too, and counts columns after the one space is taken off (`the_rule_on_fence_lines_counts_columns_after_the_one_space`, with the prober's input);
  - a line indented four columns or more inside a `text` fence needs no plain line before it (`a_line_in_a_text_fence_needs_no_plain_line_before_it`);
  - `ignore`, alone or after `text,`, is refused because the tag is not exactly `text` (`a_fence_must_be_tagged_text_and_nothing_else`);
  - a letter is what `char::is_alphabetic` says, Unicode's Alphabetic (`a_line_indented_four_columns_follows_a_plain_line`: `é`, `Ω`, `日本` plain; `٣`, a digit, and a no-break space not);
  - white space is what `str::trim` takes off, Unicode's White_Space, so a line of no-break spaces, form feeds or vertical tabs alone is blank (`plain_documentation_and_text_fences_pass`);
  - lists have no bound on depth (`reading_is_linear_in_the_length_of_a_run`, 20,000 markers on one line).

  Both cost figures are in the record, each with whose it is. The 126 cells of the command with no arguments agree; nothing to do.

Round four, the review of `6be7420` and the coordinator's dispositions on pull request #61. Each of R61-1 to R61-4 has its probe as a test, shown passing the check before the fix ("Red, then green"), then the rule, then the probe in the gate:
- **R61-1**, a `.txt` crate root, S4 and S4b: the exception's manifest is pinned byte for byte, its copy `PINNED_MANIFEST` in `pinned.rs`; in every other manifest a target's `path` is a string ending in `.rs`, not beginning with `/`, with no segment `..`, `target` or `.git`. Red: both tests, `left: []`. Green at `e5cc5cd`.
- **R61-2**, a first line rustc drops, S1 and its byte-order-mark variant: refused, as decision 13 says. `#![...]` at a file's start, and `#!` then `[` on a later line, are read as attributes, as rustc reads them. Red: both S1 tests. Green at `e5cc5cd`.
- **R61-3**, a link `.cargo` to a directory inside, S2: every symbolic link is refused, whatever it leads to. The code that followed or classified links (`link_target`) and its two tests are gone. Red: both link tests. Green at `e5cc5cd`.
- **R61-4**, `[project]`, S3: refused. Red, then green at `e5cc5cd`.
- **R61-5**, 20,000 dotted segments: keys count toward the bound (decision 15); the four forms are now an error with "deeper than 128"; the bound, one below and one above are tested with keys, arrays and inline tables. The module's sentence and item 7 say what is true.
- **R61-6, not taken as stated.** The reviewer read the mask of a `grep` that dash forked; dash clears the block for a command it forks, which the record already said. `Command` keeps the parent thread's mask, and the tests' own form, `ulimit -f 0; exec …`, keeps it into the command (`gate3b/r4-mask/blocked_direct.out`): `grep` with no shell `0000000001000000`, forked by dash `0000000000000000`, after `ulimit -f 0; exec` `0000000001000000`. The coordinator asked for the sentence "a child inherits that thread's mask" to be corrected; it is true, so the record keeps it and adds these runs and the reviewer's report. The guard is left as it is, as the coordinator decided, and its `SigBlk` half is needed. This is for the coordinator to judge.

**The survey of the kind.** One scratch copy of the head, `gate3b/r4survey-a/`, rewritten in place for each case by `gate3b/survey-r4.py` and put back after it: edited files get their text back, added files are moved into the copy's `target/r4-graveyard/`, and `Cargo.lock` is checked against the head's before the run. For each case the test binary ran, then `cargo check --workspace --all-targets --offline`, and for dependencies `--locked` too. Where a case adds code meant to show what Cargo compiles, it holds an `unsafe` block and a `compile_error!`, so "compiled" means rustc reached it, and nothing ran. Results at `5042a97` (`gate3b/r4survey-a-5042a97.out`, logs in `r4survey-a-logs/`); the run before the two new rules, at `e5cc5cd`, is `gate3b/r4survey-a-e5cc5cd.out`, and w05c's before its rule `gate3b/r4survey-a-extra.out`. Two earlier runs at `4429839` are kept, marked, and not used: one stopped on the script's own error, and the next ran with `Cargo.lock` left changed by the first; the clean run at that head is `gate3b/r4survey-a-4429839.out`.

| Case | What | Refused by the test (which rule) | Read by the test like any source | Not a route (why, with the run) |
| --- | --- | --- | --- | --- |
| m01 | a member's `[[bin]] path = "src/p.txt"` | item 3, a target's `path` (Cargo compiled the file) |  |  |
| m02 to m07 | `src/bin/probe.rs`, `src/bin/probe/main.rs`, `examples/probe.rs`, `benches/probe.rs`, `tests/probe_m07.rs`, and `src/main.rs` beside `compiler/`'s `[lib]`, each found by Cargo |  | yes: each is a `.rs` file, and item 2 found its `unsafe`; Cargo compiled each |  |
| m08, m08b | `autobins`, `autoexamples`, `autotests`, `autobenches` and `autolib` set to `false` |  |  | they turn discovery off, so Cargo builds fewer targets; `cargo check` exit 0, nothing new compiled |
| m09 | `[project]` with a `build.rs` (S3's shape) | item 3, `[project]`; item 2 in the build script |  |  |
| m10 | `build = "probe.txt"` | item 3, a build script (Cargo compiled the `.txt`) |  |  |
| m11 | a `build.rs` found by Cargo | item 3, a build script at a package's root; item 2 |  |  |
| m12 | `build = true` | item 3, a build script; item 2 |  |  |
| m13 | `links` with no build script |  |  | Cargo 1.100.1 refused the manifest: "links to `probe` but does not have a custom build script" |
| m14, m15 | `[patch.crates-io]` and `[replace]` with a path outside | item 3, a package named by a path (new); before it, passed, and Cargo left both unused |  |  |
| m16 to m19 | a dependency outside the repository in `[dependencies]`, `[target.'cfg(unix)'.dependencies]`, `[dev-dependencies]`, `[build-dependencies]` | item 3, a package named by a path (new). Before it, each passed while Cargo compiled its `unsafe` block under its own lint table (m16 to m18; m19's has no build script to use it). `--locked` refused each |  |  |
| m20 | a registry dependency, `libc = "0.2"` |  |  | **not closed**: the test passes it. `--locked` refused it ("cannot update the lock file"); a change that also adds it to `Cargo.lock` passes that, and review is what is left |
| m21 to m23, m38 | a dependency, a member, a member by glob (`*/probe-m23`) and a `[workspace.dependencies]` entry, each under the root's `target/` | item 3, a package named by a path (new). **Before it, each passed while Cargo compiled its `unsafe` block under its own lint table**; `--locked` refused each unless `Cargo.lock` changed with it |  |  |
| m24, m25, m25b | `[profile.dev] rustflags`; `cargo-features = ["profile-rustflags"]`; both |  |  | Cargo 1.100.1 refused each: "feature `profile-rustflags` is required", and "requires a nightly version of Cargo, but this is the `stable` channel"; that holds for the toolchain the checks run today, and a toolchain file choosing nightly is what would have changed it, refused since round five (R61-8) |
| m26, m27 | `lints = { workspace = true }` and `lints.workspace = true` |  | yes: read as Cargo reads them, the same table; both pass, and Cargo accepted both |  |
| m27b, m28 | `lints.rust.unsafe_code = "allow"` dotted; `[lints] workspace = true` with `[lints.rust]` | item 3, the lint table |  |  |
| m29, m29b, m29d, m30 | the root's `unsafe_code = "allow"`, `unsafe_code.level = "allow"`, `unsafe-code = "allow"` beside `forbid`, and `"unsafe_code" = { level = "allow" }` | item 3, the root's `forbid` |  |  |
| m31 | the root's `warnings = "allow"` | item 3, the exception's table is no longer the workspace's |  | also: `forbid` held, rustc refused a probe's `unsafe` block (`-F unsafe-code`) |
| m32 | `[package.metadata.probe]` |  |  | Cargo reads nothing from it; `cargo check` exit 0 |
| m33, m33b | `edition = "2015"` for `compiler/`; a new member at edition 2021 with `#[no_mangle]` |  |  | the first did not compile (let chains); in the second, `forbid` refused "usage of the unsafe `no_mangle` attribute" |
| m34 | `rust-version = "1.0"` |  |  | Cargo refused: "incompatible with the version (1.85.0) required by the specified edition (2024)" |
| m35 | a member's `cargo.toml` | item 3, a member whose manifest the test does not read (new); item 2 in its source |  | also: Cargo reads only `Cargo.toml`, and refused the member |
| m36 | `default-members = ["compiler"]` and `exclude = ["docs"]` |  | yes: the default member leads to a manifest the test reads | they choose among members or leave directories out; `cargo check` exit 0 |
| m37, m37b | `package.workspace = ".."`; `= "../target/ws"`, a workspace allowing `unsafe_code` | m37b: item 3, a package named by a path (new) | m37: yes, it names the root's manifest | m37b: Cargo refused too, "a member of the wrong workspace" |
| r01 | `#! /*` as a module's first line (S1's shape) | item 2, as rustc reads it (new); rustc compiled what the test had read as a comment |  |  |
| r02 | a byte-order mark | item 2, as rustc reads it (new); rustc took it off and compiled |  |  |
| r03 | a lone carriage return inside a `//` comment |  | yes: neither the test nor rustc reads code in it; `cargo check` exit 0 |  |
| r04 | carriage return and line feed at every line's end |  | yes: item 2 found the `unsafe` |  |
| r05 | a byte not UTF-8 in a comment |  | read, neither refused nor skipped: the walk reads it with the byte replaced by U+FFFD | rustc refused the file: "stream did not contain valid UTF-8" |
| r06 | a NUL byte between tokens |  | yes | rustc: "unknown start of token: \u{0}" |
| r07 | a comment line of 4,000,000 bytes |  | yes: the whole test took 0.15 s, as without it |  |
| r08, r08c | a no-break space between tokens; U+202E between tokens |  | yes (the lexer takes the first as white space) | rustc: "unknown start of token" for each |
| r08b | U+202E in a comment |  | yes | rustc lexes the comment as the test does; it refused it by a lint denied by default |
| r08d, r08e | U+200E and U+2028 between `unsafe` and `{` |  | yes: both take them as white space; item 2 found the `unsafe` |  |
| r09 | `#![feature(rustc_attrs)]` |  |  | E0554, "`#![feature]` may not be used on the stable release channel"; that holds for the toolchain the checks run today, and a toolchain file choosing nightly is what would have changed it, refused since round five (R61-8); so would `RUSTC_BOOTSTRAP`, which a Cargo configuration's `[env]` set in round five's t3 (refused by item 3), and which the environment can set (outside the test's reach) |
| r10 | frontmatter, `---` lines first |  |  | E0658, "frontmatters are experimental", as the reviewer of `6be7420` also ran; that holds for the toolchain the checks run today, and a toolchain file choosing nightly is what would have changed it, refused since round five (R61-8); see r09 |
| w01 | `probe_w01.RS` with `mod probe_w01;` |  | not read: the test reads `.rs` only | rustc: E0583, file not found; only `#[path]` or `include!` could load it, and item 2 refuses both |
| w02, w03, w05 | a hidden directory; `compiler/target/` and `tools/.git/` below the root; a newline in a name |  | yes: item 2 found each `unsafe` |  |
| w04 | a `.rs` file at mode 000 | the walk: "cannot be read" |  |  |
| w05b, w05d | a name not UTF-8; one as an automatic binary | the walk: "a name that is not UTF-8" (new; before, "cannot be examined") |  | w05d: Cargo skipped it, nothing compiled |
| w05c | a name not UTF-8 beside a file named as its lossy form | the walk (new). **Before it, the test passed without reading the file** |  | Cargo refused the twin's name as a crate name; no way was found for rustc or Cargo to compile such a file |

The survey found two inputs of the reviewer's kind, and each is now refused by a rule written test first, in every list of the record with its cost: **a package named by a path under the root's `target/` or outside the repository** (m16 to m18, m21 to m23, m38: the test passed and Cargo compiled an `unsafe` block), and **a file whose name is not UTF-8 beside the name it reads as** (w05c: the test passed without reading it, though nothing was found that compiles it). Named as not stopped: a dependency on a registry or a git repository (m20). **It did not find a third**: a crate root in the repository's root whose `mod target;` rustc reads from the root's `target/`, which the reviewer of `a156f5c` found after it (R61-7, refused since round five). The survey is a list of what I tried, not of every input of the kind.

Round five, the reports on `a156f5c` and the coordinator's dispositions on pull request #61:
- **R61-7**, ROOTPKG and its inline form: no Rust source lies directly in the root, and the root's manifest names no target there (decision 19). The coordinator's reasoning was confirmed by runs before the rule (the table below): (a) ROOTPKG passed the test while rustc read `target/mod.rs`; (b) so did the inline form, with `target/x.rs`; (c) `foo.rs` at the root with `mod target;` made rustc look in `foo/` only, which the test reads, and it refused what it found there; (d) from `compiler/lib.rs` and a module of it, no form run reached the root's `target/`; (e) `.git` names no module, git tracks nothing under `.git/`, and the other ways to it are in the table of ways. Red, then green, at `2b5f17b` and `65e5c8f`; the probes are in the gate.
- **R61-8**, TOOLCHAIN: a file named `rust-toolchain` or `rust-toolchain.toml` anywhere is refused (decision 20). Not run end to end. A Cargo configuration is refused whatever it holds, `[env]` and `[unstable]` included, which a test now says; t3 below shows `[env]` opening a feature gate on the stable toolchain. The survey's rows m24, m25, m25b, r09 and r10, which rested on the stable channel, now say so. The record names `checks.sh` and `.github/` as review's.
- **R61-6** was withdrawn by the reviewer; the record and decision 18 say so.
- **The mutation check of `a156f5c`**: each survivor sorted as a missing test has its test, which fails against it (19 of 19, "Red, then green"); the shebang loop's two mutants are wrong answers now (decision 21); `members` that is not an array is pinned (decision 22). The record says that the two directories' names are compared exactly, as Linux does.
- **The kind, narrowly**: the table of ways below lists every way I know that rustc, rustdoc or Cargo, run by `checks.sh` at the root, can be made by a tracked file to read under the root's `target/` or `.git/`, with what each meets. One is refused by no rule: a build output kept as a tracked file under `target/` (decision 23).

**Round five's runs.** `gate3b/survey-r5.py`, round four's survey script with other cases, on one copy of `a924050`, `gate3b/r5survey-a/`, rewritten in place, before any rule of round five; output `gate3b/r5survey-a-a924050.out`, logs in `r5survey-a-logs/`. Where a case adds a file to show what rustc reads, the file holds `compile_error!("probe … reached")`, so "read" means rustc reported that error. The toolchain cases ran only `rustup show active-toolchain` in the copy, with `RUSTUP_AUTO_INSTALL=0`, and their files name the installed stable channel or a path, so nothing was installed.

| Case | What | The test at `a924050` | rustc, Cargo or rustup |
| --- | --- | --- | --- |
| a | ROOTPKG: the root's manifest with a `[package]` whose `[lib]` is `lib.rs`; `lib.rs` with `mod target;`; `target/mod.rs` with the exported macro | passed | rustc read `target/mod.rs` |
| b | the inline form: `mod target { mod x; }`, and `target/x.rs` | passed | rustc read `target/x.rs` |
| c1 | `lib.rs` with `mod foo;`, `foo.rs` with `mod target;`, and both `target/mod.rs` and `target.rs` at the root | passed | E0583: rustc looked for `foo/target.rs` or `foo/target/mod.rs` only |
| c2 | the same with `foo/target.rs` holding the macro | refused: item 2, `macro_export` and `unsafe` | rustc read `foo/target.rs` |
| d1 | `compiler/lib.rs` with `mod target;`, and `target/mod.rs` at the root | passed | E0583: `compiler/target.rs` or `compiler/target/mod.rs` |
| d2 | `compiler/lib.rs` with `mod target { mod x; }`, and `target/x.rs` at the root | passed | E0583: `compiler/target/x.rs` or `compiler/target/x/mod.rs` |
| d3 | `compiler/probe_d3.rs` with `mod target;`, and `target/mod.rs` at the root | passed | E0583: `compiler/probe_d3/target.rs` or its `mod.rs` |
| e1 | `include_str!("../.git/HEAD")` in `compiler/lib.rs` | passed | `cargo check` exit 0: read, as data |
| e2 | `include_bytes!("../target/probe.bin")` | passed | exit 0: read, as data |
| e3 | `#[doc = include_str!("../target/probe.md")]` | refused: items 2 and 4, `doc` in an attribute | exit 0 |
| e4, e4b | `#![debugger_visualizer(gdb_script_file = "../target/probe.py")]`; the same naming a missing file | passed | exit 0; e4b: "couldn't read compiler/../target/missing.py", so rustc reads the file, as data for a debugger |
| e5 | `readme`, `license-file` and `include` naming missing files under `target/` | passed | exit 0, with a warning on `license` beside `license-file`: `cargo check` read none of them |
| e6 | a path dependency in `.git/probe` | refused: item 3, a package named by a path | rustc read its source |
| t1, t1b | `rust-toolchain.toml` at the root naming `stable`; one naming a `path` | passed | t1: "overridden by '…/rust-toolchain.toml'"; t1b: rustup refused a relative path |
| t2 | `compiler/rust-toolchain` naming `stable`, rustup run in `compiler/` | passed | "overridden by '…/compiler/rust-toolchain'" |
| t3 | `.cargo/config.toml` with `[env] RUSTC_BOOTSTRAP = "1"`, and `#![feature(rustc_attrs)]` in `compiler/lib.rs` | refused: item 3, a Cargo configuration | `cargo check` exit 0: the feature gate opened on the stable toolchain |
| t4 | `clippy.toml` with `msrv`, `rustfmt.toml` with `max_width` | passed | not run with clippy or rustfmt: they configure those tools and set no flag of rustc |

**What can make rustc, rustdoc or Cargo read under the root's `target/` or `.git/`.** The walk skips exactly those two, their names compared exactly. git 2.53.0 refuses to track a path with a segment `.git` in any letter case ("Invalid path" for `.git/probe.rs`, `.GIT/probe.rs` and `sub/.git/probe.rs`) and tracks `target/probe.rs` (`gate3b/r5-gitpath.out`), so nothing tracked lies under `.git/`, and what is there is git's own. Every way I know that a tracked file makes rustc, rustdoc or Cargo, run by `checks.sh` at the root, read there:

| Way | Reaches the root's `target/` or `.git/` | What meets it | Shown by |
| --- | --- | --- | --- |
| `mod target;`, or `mod x;` inside an inline `mod target { … }`, in a source directly in the root | `target/` | item 3: no Rust source directly in the root, and in the root's manifest no target there (round five) | survey a, b; `r61_7_…`; gate `r5-rootpkg-*` |
| `mod` in any other source, inline modules included | no: its file's directory, or one named after the file, and below | nothing needed; item 3 refuses a source in the root anyway | survey c1, c2, d1 to d3 |
| a module named `.git` | no: not an identifier | nothing needed | argument |
| `#[path = "…"]`, inside `cfg_attr` or written by a macro | yes | item 2, `path` or `$` in an attribute; the route `#$g` is named as not closed | gate o06, a03, v1; g1, g2 pass by design |
| `include!` | yes | item 2, the identifier `include` | gate o05, a02, a13 |
| `include_str!`, `include_bytes!` | yes | not refused: data, a constant `&str` or `&[u8]`, not compiled as code | survey e1, e2 |
| `#[doc = include_str!(…)]` | yes | items 2 and 4, `doc` in an attribute; and if it got past, rustdoc's count (`check_doctests.sh`) | survey e3; gate o11b |
| `#![debugger_visualizer(…)]` | yes | not refused: data, a debugger's script kept in the binary, not compiled | survey e4, e4b |
| a target's `path` | yes | item 3: no segment `..`, `target` or `.git`, and for the root's manifest nothing directly in the root | gate S4 and its forms, `r5-rootpkg-*` |
| a package's path: a dependency, a member, `[patch]`, `[replace]`, `[workspace.dependencies]`, `package.workspace` | yes | item 3: a manifest the test reads | gate m16, m21 to m23, m37b, m38; survey e6, for `.git/` |
| a build script | yes, by `build = "…"` | item 3 | gate o09; round four's survey m10 to m12 |
| a Cargo configuration (`build.target-dir`, `rustflags` with `-L`, `paths`, `[env]`) | yes | item 3, whatever it holds | gate o10, a10 to a12; survey t3 |
| a symbolic link | yes | item 7 | gate S2; the walk's tests |
| `readme`, `license-file`, `include`, `exclude` | not by `checks.sh`'s commands | not refused: data that `cargo package` reads; `check`, `clippy`, `test` and `doc` did not | survey e5 |
| `[package.metadata]` | no | not refused: Cargo reads nothing from it | round four's survey m32 |
| a toolchain file | its toolchain, not a path | item 3 (round five) | survey t1, t2; `r61_8_…`; gate `r5-toolchain-*` |
| **a build output kept as a tracked file under `target/`** | **yes: Cargo reads its fingerprints and outputs** | **no rule**; named in the record as not closed (decision 23) | below |

The last row, in place and then in a fresh clone:
- **In place** (`gate3b/r5plant.sh`, `r5plant-2.out`, on a copy of `a924050`, `r5plant-a`): `compiler/lib.rs` was given a constant and checked, given its text back with every file of `compiler/` dated before the build, and the command's library made to use the constant. The test passed (`121 passed`), and `cargo check -v` showed `Fresh vertex-compiler` and compiled the command's library against the constant no source holds. After `touch compiler/lib.rs`, E0425.
- **In a clone, as CI makes one** (`gate3b/r5plant-git.sh` and `r5plant-git-2.sh`, outputs `.out`): a copy of `53c2a84`, `r5plant-b`, was built as `checks.sh` builds (clippy, `test --no-run`, `doc`) with a function `probe_planted` in `compiler/lib.rs` that the command's library calls; `compiler/lib.rs` got the head's text back; the 180 files under `target/` whose paths name the compiler were added by force and committed; `r5plant-e` is a clone of that commit. In the clone git wrote `compiler/lib.rs` before those files and `tools/cli/src/lib.rs` after them (the modification times are in the output). `cargo fmt --check`, clippy with `-D warnings`, `cargo test --workspace` (with `unsafe_exception`: `133 passed`), `cargo doc` with `-D warnings`, and `check_doctests.sh` (`doctests: 0 in each of 3 crate(s)`) each passed, with `Fresh vertex-compiler`, though no tracked source holds `probe_planted`. After `touch compiler/lib.rs`, `cargo check` failed with E0425 on it. `git status` then showed 7 tracked files under `target/doc/` changed, which `checks.sh` would report as "NOT the revision alone" and CI does not look at; planting nothing under `target/doc/` would change that, which I did not run. The first script stopped at its commit for want of an e-mail address, leaving `r5plant-b` built and `r5plant-c` an empty clone.

Round six, the reports on `786abad` and the coordinator's dispositions on pull request #61. The reviewer agent approved `786abad`, with two suggestions, R61-9 and R61-10, which the coordinator made in the record in `1d93a67`. The mutation agent found no rule removable and nine cases without a test. Each now has its test, with the agent's smallest input (`d7c0329`), and each test was run against its mutant, the agent's entry in `lists/r6.json` applied alone to the worktree and the file put back byte for byte (`r6/mutants.py`, `r6/mut/summary.txt`; `r6/mutants-2.py`, `r6/mut2/summary.txt`):
- **Red against its mutant, seven:** `rust-toolchain.txt` passes; `old-rust-toolchain` passes; the finding for `a/rust-toolchain` names that path; a file `bars` in the root passes; `.hidden.rs` in the root is refused; `a.b.rs` in the root is refused (by this test and the last); the root manifest's `path = ".//lib.rs"` is refused.
- **`#!`, a no-break space, `//c`, and `[x]` on the next line is a shebang**, as rustc 1.100.1 read it (`gate3b/r6-shebang/`). The agent's input did not catch its mutant, which takes Unicode white space off before it looks for a comment: the mutant's skip, measured on the shortened text, ends on the comment's second `/`, which is not `[`. `#!`, a no-break space, `//`, and `[x]` on the next line catches it, and is added to the same test in `f21a40f`; rustc 1.100.1 took it as a shebang too.
- **`#!//c` with `[allow(x)]` straight after the newline is an attribute**, as rustc 1.100.1 read it (it warned of the unknown lint `x`). The test passes, and its mutant, a line comment that skips one character more, passes it too. I found no input that tells them apart: the character after a line comment is the newline that ends it, white space to rustc and to the loop, so skipping it changes nothing, and at the end of the text there is none. I take it to be no difference, against the agent's sorting; the test is kept, since it pins rustc's reading.

Nothing else changed: no code but tests, and no sentence of the record. `unsafe_exception` at `f21a40f`: `142 passed` (`r6/green-2.out`), ten of them the tests of `unsafe_exception.rs` itself and the rest the reader's; clippy with `-D warnings` clean (`r6/clippy-2.out`).

**What the test's code enforces, compared with the record** (F1, rule by rule; record places are ADR-0011's under (a1) unless said):

| The code | Where | In the record |
| --- | --- | --- |
| reads `.rs` and `Cargo.toml` below the root, not the root's `target/` and `.git/`, names compared exactly; reads a deeper `target/` | `repository.rs` | the paragraph before item 1, which says the names are compared exactly since round five |
| every symbolic link refused, nothing read through one (round four) | `repository.rs` `visit` | item 7 |
| a directory unreadable, an entry not examinable, a name not UTF-8 (round four), a source or manifest unreadable or not a regular file | `repository.rs` `entries`, `visit`, `read` | item 7 |
| the root has a `[workspace]` line, or the test stops | `repository.rs` `of_this_repository` | not a rule on the sources: a precondition of running at all |
| bytes not UTF-8 are replaced, not refused | `repository.rs` `read` | not stated; rustc refuses such a source |
| item 1, byte for byte; missing; the exception's manifest too (round four) | `rules.rs` `exception_is_pinned` | item 1 |
| a byte-order mark; a first line rustc takes as a shebang (round four) | `rules.rs` `read_as_rustc_reads_it`, `lexer.rs` `is_shebang` | item 2 |
| `unsafe` at most 2 and `unsafe_code` at most 1 in the exception, none in any other source, each occurrence found at its line | `rules.rs` | item 2 |
| `asm`, `global_asm`, `naked_asm`, `include`, `macro_export` nowhere as identifiers; raw identifiers as names; `r#unsafe` as the keyword; lifetimes not identifiers | `rules.rs`, `lexer.rs` | item 2; since round three, `r#unsafe` in the four lists too |
| `path`, `doc` or `$` in an attribute (`#`, an optional `!`, `[`, to its matching `]`) | `rules.rs` | items 2 and 4 |
| a manifest not read as TOML 1.0, or with a value deeper than 128, keys and arrays counted (round four) | `manifest.rs` `parse` | item 7 |
| root and exception manifests missing | `rules.rs` | item 3 ("the exception's lint table…"; "the root still forbids") |
| every other manifest's `[lints]` is exactly `workspace = true`, the root's `[package]` included | `manifest.rs` | item 3 |
| the exception's `[lints]` equals the root's `[workspace.lints]` with `rust.unsafe_code = "deny"`; the root must have `[workspace.lints]` | `manifest.rs` | item 3 |
| the root's `unsafe_code` is `"forbid"` or `{ level = "forbid" }`; `unsafe-code` refused | `manifest.rs` | item 3 |
| `build` other than `false`; a `build.rs` beside any `[package]` | `manifest.rs`, `rules.rs` | item 3 |
| `proc-macro` or `proc_macro` other than `false`, or `crate-type`/`crate_type` naming it, in `[lib]` and each `[[bin]]`, `[[example]]`, `[[test]]`, `[[bench]]` | `manifest.rs` | item 3 ("a proc-macro crate") |
| `.cargo/config` or `.cargo/config.toml` at any depth | `rules.rs` | item 3 |
| a Rust source directly in the root; a file named `rust-toolchain` or `rust-toolchain.toml` at any depth (round five) | `rules.rs` `manifests_and_configuration` | item 3 |
| in the root's manifest, a target's `path` naming a file directly in the root (round five) | `manifest.rs` `target_paths` | item 3, in the rule on target paths |
| a `[project]` table; a target's `path` not a relative `.rs` file outside `target` and `.git` (round four) | `manifest.rs` `check`, `target_paths` | item 3 |
| a package named by a path that leads to no manifest the test reads (round four) | `manifest.rs` `named_packages`, `manifest_named`; `rules.rs` | item 3 |
| a block doc comment; the reader's rules | `rules.rs`, `docs.rs`, `markdown.rs` | item 4 |
| one `[[bin]]` named `vertex` at `src/main.rs` | `rules.rs` `binary_is_main` | "Follow-up" 2, test 16, "The start of `main`" |
| `main`, `vertex_xfsz`, `ignore_file_size_signal` once each in `main.rs`; the last two nowhere else but the exception; `fn main`'s body begins with the call | `rules.rs` | item 6; test 16 |

## Next ready tasks and blockers
- **The coordinator owes, after the merge and outside this task's paths** (the guardian of `190bf2a`'s Q6, accepted as listed):
  - `.claude/skills/vertex-task/SKILL.md`'s list of the rules, which lacks the `$` rule and every rule rounds two to five write into "Follow-up" 5, `r#unsafe` included;
  - in the review skill: the route `#$g`, the nested `[workspace]`, a build output tracked under `target/` and a toolchain file among the routes, and its sentence "until VTX-025's code lands…" taken out, which this merge makes stale (the guardian of `6be7420` and of `786abad`);
  - the root `Cargo.toml`'s header, whose "Two packages" is no longer true once this merges, and its comment (ADR-0011 "Follow-up" 6), which should also name the pin of the exception's manifest (the guardian of `a156f5c`);
  - a check in `orchestration/checks.sh` and CI that git tracks nothing under `target/`: proposed in pull request #63, not merged as this is written;
  - the board's entry for VTX-025;
  - VTX-026's brief.
- **Before the merge**, the coordinator's note to the owner on pull request #61: point 8's additions, and point 7's correction (R5), which its report on #57 did not give; the guardian of `190bf2a`'s Q5 is its frame.
- **VTX-011** waits for this task. With X3 and X4, the limitation for a user of v0.1 is the one ADR-0011's "The limitation for a user of v0.1" gives for that case.
- **VTX-028**: its module cannot be named `asm`.

## Owner approval if applicable
X3 is a first-row answer. The coordinator accepted it in pull request #57, on a guardian's report and a reviewer agent's approval, and told the owner in a report on that pull request. Pull request #61 adds rules for the whole workspace after acceptance, in rounds one, two, four and five (round three adds none); point 8 marks them, and the coordinator tells the owner of them on pull request #61. Points 3, 7, 9 and 14 of the same list were corrected after acceptance, in round one (`cc73ae3`). The coordinator's sentence in the record (`fb4122a`, with point 7 added in round three) says that its report on #57 already gave points 3, 9 and 14 as corrected, and did not give point 7's correction, which the note on #61 therefore gives. Pull request #61 also amends one claim of X3, by the first row: "any of the spellings the check lists, added anywhere in the workspace's sources, fails the test" became "added to a file the test reads". Its three steps: the guardian's report on `a156f5c`, the reviewer agent's approval on `786abad` and on `6f3fe21`, the head that merged, and the owner told in the coordinator's note on that pull request ("one claim of X3 is narrowed"). The owner may overrule it.
