# Engineering handoff: VTX-036, the release's materials

Task ID: VTX-036
Primary: Claude (a session in the implementer's role)
Reviewer: a Claude reviewer agent, a same-vendor agent review; then a formal review on GitHub by `GOVERNANCE.md`, "Review and merge". Neither has seen this head. The reviewer agent approved `0e3fcb7`, with suggestions.
Branch: `feat/VTX-036-release-materials`
Base SHA: `02402ecb5ffd95e3bff0cb58721e3fe424ca6c3e`, `main` with pull request #138, merged in by `8e7251b`. Before it came `76f0a2e` (#135) by `4eceae2`, and `e9b0691`, with the first part (#136), by `7a0c882`. The branch was made from that part's branch, at `e47567e` since `dc2e35e`; what #136 changed after it is `NOTICE` and the first handoff alone.
Head SHA: the commit that adds this revision of the file, named in the report to the coordinator. Everything but the two handoffs and the board's entry is that of `848f527`.
Status: second part. A candidate now holds everything that a release is to publish, but for the signatures. Nothing was published, signed or uploaded. The task is not done: see "Next".

The first part has a handoff of its own, `VTX-036-release-package.md`. What stands there is not said again here.

## Scope and acceptance criteria
| The acceptance asks | Here |
| --- | --- |
| glibc's exact corresponding sources and any patches | `sources.py` fetches them, and `candidate.py` puts them beside the archive, each by the SHA-256 on record. They are for the version that was linked, or there is no candidate |
| Vertex's complete source or linkable objects | both: the commit's files, and a pack of all that the linker read |
| Build and relink instructions sufficient to use a modified glibc | `RELINK.md`, also in the archive. Shown on a real candidate: "Relinking, shown" |
| Each release names its C library's exact version, source and patch digest | `docs/release/c-library.json`, and `c_library` in the manifest |
| An affected release is gated on the fix, or on the owner's explicit acceptance of the risk | `c_library.py` asks OSV and stops at an entry that is not on record, not accepted, or fixed by now, and at one on record that OSV does not return. **No entry is accepted: that is the owner's** |
| The release's text says which memory-protection tests exist; it quotes its record | `docs/release/release-notes.md`, filled from the manifest |
| How to verify | `VERIFY.md`, also in the archive. The commands on signatures have not been run on a release of Vertex |
| The release workflow and the daily look | not on this branch. Each comes in a pull request of its own that the owner approves |

## Specification and ADR references
- ADR-0015, conditions 2 and 5, and "The answers" of 2026-12-22.
- RFC-0004, "The evidence record": its fields are in the manifest and in the release's text. The text says "Tier 1 (provisional)".
- LGPL 2.1, section 6. **No legal clearance is claimed.**

## What the approval of the first part asks of this one
ChatGPT approved pull request #136 at `147f274`. By the coordinator's message, the approval says two things that this part has to answer: nothing may be published before a clean rebuild and its regression test exist; and R136-7 to R136-10, "the stale/foreign package-policy and git cleanliness hardening", must be verified here. The tests are in `orchestration/release/`.

| Asked | Here | Shown by |
| --- | --- | --- |
| A clean rebuild, and its regression test (MT-10) | Both are there. The recipe itself removes what earlier builds left for its target and profile, since `02402ec` (pull request #138, VTX-050, another session's work). A candidate removes it before the recipe starts, as a second safeguard, and what its `--test` would take too | In the recipe: `tools/cli/tests/release_recipe.rs`, `a_build_starts_without_what_earlier_ones_left_for_its_target_and_profile` and `nothing_is_removed_through_a_symbolic_link`. In a candidate: `test_candidate.py`, `test_what_earlier_builds_left_is_gone_when_the_recipe_starts`, `test_a_build_directory_that_is_a_link`. And by hand, the reviewer agent's sequence: the table of commands |
| R136-7: lists that are old, and a pocket that stands still | At most four days, by the date that the archive signed; past that there is no candidate, and the message names the quiet pocket | `test_packages.py`: `test_a_pocket_that_stood_still_for_as_long_as_any_was_seen_to`, `test_an_old_list_may_be_the_newest_there_is`, `test_lists_that_are_old` |
| R136-8: a stale version | Refused when apt knows a newer one, also one that it is told to leave | `test_packages.py`: `test_a_newer_version_that_apt_is_told_to_leave`, `test_an_older_version_that_apt_would_install`, `test_dpkg_does_not_say_which_version_is_newer` |
| R136-8: a stale or foreign package that dpkg and apt let pass, the C library's or GCC's | Refused by the record. Each file that the linker took from a package must have the SHA-256 on record for that version of the package: glibc's start files, `libc.a`, `libm.a` and the archives beside them, and GCC's `libgcc.a`, `libgcc_eh.a`, `crtbeginS.o` and `crtendS.o`. The digests were read from the archive's own packages, by the signed index. The message names the file, its package and the version found | `test_candidate.py`: `test_a_file_of_a_package_that_is_not_the_one_on_record`, with a foreign file under the right name and version, an old one, and one without a digest; `test_a_c_library_that_is_replaced_by_another_one_on_record`. `test_sources.py`: `test_every_file_that_may_be_linked_from_a_package_has_its_digest` |
| R136-9: git is told not to look | `core.fsmonitor` is off for every call. Since then also: the bytes of the checkout and of the source archive are compared with the commit's (`3d2ea9f`), and no commit is shown in the place of another (MT-11) | `test_candidate.py`: `test_a_program_that_tells_git_what_has_changed`, `test_a_file_that_git_is_told_not_to_look_at`, `test_an_untracked_file_that_git_is_told_to_hide`, `test_a_file_that_is_not_as_the_commit_has_it`, `test_a_commit_that_git_is_told_to_replace`, `test_a_source_archive_with_other_bytes_than_the_commit` |
| R136-10: the search above the checkout, and the member with 2.43's text | Every directory from the checkout upwards is searched; the member is on record by its own name | `test_components.py`: `test_every_directory_from_the_checkout_upwards`, and the four members in `test_a_text_that_differs_by_version_is_there_for_each` |

## Implementation and files changed
All commands are `python3 -I orchestration/release/NAME`.

| File | What |
| --- | --- |
| `docs/release/c-library.json` | for 2.39-0ubuntu8.14 and for the development host's 2.43-2ubuntu2.9: the package `libc6-dev` with the SHA-256 of each file that may be linked from it, the four source files, and the entries on its security that have no fix |
| `docs/release/gcc.json` | the same of GCC's packages, `libgcc-13-dev` and the development host's `libgcc-15-dev`, without sources and entries; and what to do for a new version |
| `sources.py OUT` | fetches the source files of the installed version, by those digests |
| `c_library.py [--rehearsal] [VERSION]` | asks OSV about the version. 0 the entries on record, all accepted, and no other; 1 refused; 2 nothing can be said |
| `candidate.py OUT SOURCES` | as before, and with the materials |
| `materials.py`, `host.py`, `notes.py`, `protection.py` | the materials and what is asked of the link; the machine, for the record; the release's text; the executable's own segments |
| `docs/release/RELINK.md`, `VERIFY.md`, `release-notes.md`; one line in `NOTICE` | for the reader of a release. `release-notes.md` was written by another Claude session, on `feat/VTX-036-release-notes` |
| `test_*.py`, `stand_ins.py` | 165 tests, those of the first part among them |

A candidate, here of version 0.1.0, is a directory with these files, all but the last one listed in it:

- `vertex-v0.1.0-x86_64-linux.tar.gz`, `vertex-v0.1.0-source.tar.gz`, `vertex-v0.1.0-link-inputs.tar.xz`
- glibc's four: `.dsc`, `.orig.tar.xz`, `.orig.tar.xz.asc`, `.debian.tar.xz`
- `manifest.json`, `conformance.log`, `release-notes.md`, `SHA256SUMS`

**A candidate made on somebody's own machine stays there.** Its manifest and its text name the machine's system, kernel and processor, and the link's inputs its directories. None of that is in this file or in the repository.

## Relinking, shown
Done on the development host, on the candidates of `ba0516e`, `7e45e9a` and `b7ef158`, each with the page that is in its archive, and with the same results. Only the paths that the page asks its reader for were put in. At `b7ef158` the changed library lay in `usr/lib64`, as `make install` leaves it; with one in `usr/lib/x86_64-linux-gnu` and the page's commands as they stand, the second way stopped and built nothing. The script, the changed member's source and the output are in `vertex-evidence/VTX-036/relink/`.

The changed library is a copy of this host's `libc.a` in which one member, `xpg-strerror.o`, was replaced: it puts a mark before the text of an error.

| | SHA-256 of the executable | What it says of a file that is not there |
| --- | --- | --- |
| released | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622` | `No such file or directory (os error 2)` |
| from the link's inputs, unchanged | the same | |
| from the link's inputs, with the changed library | `cc2d0d1cc10f15665d38f5b8e367e33c1fd244b1845d02057f337514e9a12771` | `[changed C library] No such file or directory (os error 2)` |
| from Vertex's source, with the changed library | `cc2d0d1c…`, the same as the line above | the same as the line above |

Both relinked files pass the recipe's `--check`, and compile a program that runs. The reviewer agent did the same with a whole glibc 2.43 built from the candidate's source files, both ways, and with 2.39-0ubuntu8.14 built from the files on record, the first way; its report is the first one on MT below. The prober's own build is under "Second computation". **Not tried:** an LLD other than Rust's; any of this on Ubuntu 24.04.

## The three open entries
`c-library.json` has each with what Ubuntu says, what is known of it in the executable, and what must not be linked or called. **None is accepted.**

| Entry | A candidate is refused when | What that does not decide |
| --- | --- | --- |
| CVE-2016-20013 | `sha256-crypt.o` or `sha512-crypt.o` is linked, or something linked refers to `crypt` or `crypt_r` | |
| CVE-2026-121757 | `iconv_open.o`, `newlocale.o` or `uselocale.o` is linked, or something linked refers to one of these functions, to `setlocale`, `fopen`, `freopen` or `setmntent`, by any name that the library has for it and does not use itself: `fopen64`, `_IO_fopen`, `_IO_fopen64`, `__new_fopen`, `__fopen_internal` and `freopen64` too | That glibc's own members never open a file with `,ccs=`. They do it by a name that is not for others, `_IO_new_fopen`. This session read the 18 members of 2.39-0ubuntu8.14's `libc.a` that refer to it, in the source with Ubuntu's patches: 17 have a mode of their own without it, and the last is `setmntent`, which is on the list. Its other name, `__setmntent`, is not: two of glibc's own members call it, `fstab.o` and `pathconf.o`, with a mode of their own |
| CVE-2026-145112 | `regex.o` or `rpmatch.o` is linked, or something linked refers to `regcomp`, `regexec`, `re_search`, `re_match` or `rpmatch` | |

- Each name on record must be in that `libc.a`, a member's among its members and a function's among its functions, or the record says that it is not there: the linker says nothing of a name it does not know.
- The linker itself says what refers to a function (`--trace-symbol`), in a link of its own whose result is thrown away. It is asked of `__libc_start_main` too, which every static link refers to: without an answer on that one, its silence on the others counts for nothing.
- glibc has fixed the two of 2026 on its 2.39 branch, on 4 and 15 December. Both commits were read on glibc's own server. Neither fix is among the patches of 2.39-0ubuntu8.14.
- The reviewer agent's report on the three is `vertex-evidence/coordinator/reviewer-036-open-cves.md`. It linked with 2.39-0ubuntu8.14; this session has not.

## Decisions (accepted vs proposed)
All are proposed; none changes an accepted decision.
1. **The digests of glibc's sources are in the repository**, taken from Ubuntu's signed index on 2026-12-31. So the address they come from needs no trust, and a new version of the C library needs a reviewed change.
2. **The address is Launchpad's.** Ubuntu's archive deletes superseded versions, and refuses Python's client. It was not disguised to get round that.
3. **`candidate.py` still uses no network.** The sources are fetched before it, by a command of their own.
4. **The link's inputs are LLD's own `--reproduce` pack.** Every candidate is linked again from the pack alone, and must be the same file. The pack is not the same twice: it holds a name that rustc makes up each time.
5. **OSV is asked a control question.** It answers "nothing" of a package it does not know, too. So it is asked about version 0 as well, which has entries; without them its answer counts for nothing. An answer with a field that is not known is none.
6. **An entry with a fix is refused, accepted or not.** What was accepted is that there was none. The daily look needs this: before, a fix for an accepted entry would have passed unseen.
7. **`--rehearsal` passes entries on record that nobody accepted**, and nothing else.
8. **The conformance suite's reader looks at the executable itself**, unchanged. Three of its findings are what a position-independent executable is, and are let on by their exact words; every other one refuses the candidate, before the file is run.
9. **The record says itself that the newest release's version stays in it** (`keep`), until a newer release is out. The daily look asks about that version, by the file on `main`. A test holds the sentence and the list of versions; which release is the newest it cannot know.
10. **An entry on record that OSV does not return is refused**, accepted or not, in a rehearsal too. An answer that lacks what is known is no good news. When OSV is right, a reviewed change takes the entry off the record. What this cannot see: an entry that OSV leaves out and that is not on record; and a fix that is withdrawn, after which the line is that of the first day again.
11. **A newer version than the installed one stops a candidate wherever apt's table has it**, with whatever priority: also one that a pin keeps back, or that Ubuntu gives to a part of the hosts at first (phased). Then the job has to install it by its version, or wait.
12. **An emulator is refused.** The record's execution mode is native, bare or under a hypervisor that is named, by `systemd-detect-virt`.
13. **A candidate starts without what earlier builds left.** `target/x86_64-unknown-linux-gnu/release`, where the recipe builds the command, and `target/debug`, where its `--test` builds the command's tests, are removed before the recipe starts. Somebody who makes a candidate in a checkout of their own loses what was built there, and no more. A directory that is reached by a link is refused, and nothing is removed through it. The recipe does the same with the first of the two since pull request #138; this stays as a second safeguard, and nothing else removes `target/debug`.
14. **Every linked file of a package is on record, by one rule** (the coordinator's decision on R136-8). Each version of a package stands in one place, `c-library.json` or `gcc.json`. When Ubuntu publishes a new GCC package, no candidate is made until somebody has fetched that package from the archive, compared it with the signed index, read the digests of its four files out of it, and added them to `gcc.json` in a reviewed change; `a_new_version` in that file has the command. Never from a machine where it is installed: that is what the record is there to check. All four packages on record were read that way on 2026-12-31. The development host's `libc.a` had been recorded from the installed file before; its digest came out the same.

## Exact test commands and observed results
All on the development host.

| Command | Observed |
| --- | --- |
| `orchestration/checks.sh` at `848f527` | exit 0; 16 of 16 checks pass, and the tree is clean after it |
| `orchestration/capped python3 -I -B -m unittest discover -s orchestration/release` at `848f527` | 165 tests, OK, as a part of the line above |
| `candidate.py OUT SOURCES` at `848f527`, with the real sources of 2.43-2ubuntu2.9 | status 0. The executable is `40118329…`, that of the first part's candidates; every file is in `SHA256SUMS` with its digest; 491 of 491 conformance fixtures, with those of #135 |
| the same in a clone of `4eceae2` whose records are wrong on purpose for two files that the linker takes here: another digest for `crtendS.o`, and none for `libm.a` (`notes/wrong-record.sh`) | status 1, and no `OUT`. Both files are named, each with its package, the version and the reason |
| `materials.as_on_record` on the files of the four packages on record, as the archive serves them, unpacked as data (`notes/as_on_record.py`) | all pass. With one byte more, or as of another version, they are refused. So the release's own digests, of Ubuntu 24.04, have been seen to fit its packages; nothing was linked with them |
| the reviewer agent's sequence for MT-10 (`notes/mt10.sh`), in a scratch clone at `0e3fcb7`: a word of `compiler/lexer/scanner.rs` changed, the recipe run, the file put back with its time, `git diff HEAD` empty, `candidate.py` | status 0, and the executable is `9ee002c3a51381bd96768b71c5f7e23a61250b0d3c0d8bf15a1bdf6ab1512469`: it has the changed words, and the manifest names `0e3fcb7` |
| the same at `b7ef158`, and at `848f527` with the recipe of #138 | both times: the changed build gives `9ee002c3…` again; then `candidate.py` ends with 0, and the executable is `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, without the changed words |
| `sources.py OUT` at `3d2ea9f` | status 0: the four files of 2.43-2ubuntu2.9, from Launchpad |
| `c_library.py 2.39-0ubuntu8.14` at `7e45e9a`, as the three lines after it | status 1: the three entries, not accepted |
| the same with `--rehearsal` | status 0: the three entries, and "Not accepted: 3" |
| `c_library.py 2.39-0ubuntu8.12` | status 1: no record of that version |
| `c_library.py`, on this host | status 2: the record names no place to ask about 2.43-2ubuntu2.9 |
| the checks of `SHA256SUMS` in `VERIFY.md`, on the candidates of `ba0516e`, `8122362`, `702be13`, `b064397`, `7e45e9a`, `b7ef158`, `2184919`, `4eceae2` and `848f527` | every line `OK`, the executable's among them |
| "Building it again" in `VERIFY.md`, as it stands, on the candidates of `7e45e9a`, `b7ef158` and, with the recipe of #138, `848f527` (`notes/building-again-7e45e9a.txt`, `relink/again-b7ef158.txt`, `relink/again-848f527.txt`) | the recipe ends with 0 and names `40118329…`, the released executable's |
| both ways of `RELINK.md`, as they stand, on the same three (`relink/run2-7e45e9a.txt`, `relink/run3-b7ef158.txt`, `relink/run4-848f527.txt`) | as under "Relinking, shown" |
| the commands and claims of `release-notes.md`, on the same nine (`vertex-evidence/VTX-036/notes/check_notes.py`) | all as the page says |

- **Tests first**, but for `c_library.py`: its first version was written before its tests. The planted defects are what checks them.
- **Planted defects:** 348 of one or a few lines each, and 343 were noticed. Three controls with nothing planted passed every test, as they must. Each counts as last run, at a commit since which its lines have not changed: 79 at `df25710`; 8 on `sources.py` at `702be13`; 79 on `candidate.py` at `3d2ea9f`, and two controls; 33 on `c_library.py` at `b064397`; 113 on `materials.py`, `recipe.py`, `notes.py`, the pages and the record at `b7ef158`; 6 on the two build directories at `1cadb0e`; 30 on the digests of linked files and the third control at `9689a9d`, one of them at `0e92ba9`. `planted/final/count.py` counts all but those 30 from the logs, and `planted/final/apply.py` found that one row of the older ones no longer applies: the comparison of `libc.a` alone, whose place the new rule took. It is not counted.
  - Of the 30, one was not noticed at first: only the first version in a record was read. `0e92ba9` has a test for it.
  - 34 are in what MT-10 to MT-13 and SC-1 to SC-5 changed, the reviewer agent's four of MT-13 among them. One was not noticed at first: with the second build directory reached by a link, the first was removed before the refusal. `1cadb0e` holds that.
  - 5 were not noticed, and none can change a result. Four are the first handoff's: the tested file is a copy and not unpacked; the second link has another revision's profile; the archive's digest in the manifest, and the log, are not looked at once more at the end. The fifth reads the text of a release from the directory and not from the commit: since `3d2ea9f` the two are the same bytes, or there is no candidate. Only a change made and undone between two calls of git would show it.
  - In its first run, on `f5e1353`, the list for this part had nine that no test noticed. Eight got a test. The ninth was the one on the release's text, and led to the last finding in the table below. Later one row of that list turned out to be wrong: it was to let a source archive pass that has more files than the commit, and switched the whole comparison off. Restated, it was not noticed until `e2ef00a`, which has a test for it. Nothing is known that makes git write such an archive.
  - The program, the lists and the logs are in `vertex-evidence/VTX-036/planted/final/` and `planted/part2/`. One run was stopped after ten rows and begun again (`final/run1-stopped.log`).
- **One run without the limits:** at 17:14 on 2026-12-31 this session started `check_notes.py` on the candidate of `df25710` without `orchestration/capped`, against rule 6 of `CLAUDE.md`. It ran the built `vertex` and the small program that the page has it compile, and ended normally. It was repeated under `capped`, with the same result, and that is the run in the table.
- **On CI's runner:** nothing of this part has run there. The first part's checks passed there on `0aa4c69` and `e47567e`; the first handoff has the numbers, "Inventory by build host".

### Second computation
`GOVERNANCE.md` ("Review and merge") asks for one. A prober, a Claude agent, made it at `0e3fcb7`. Its report is `vertex-evidence/VTX-036/second-computation-0e3fcb7/report.md`, and what follows is that report's.

**What it had read before its checks:** `AGENTS.md`, `CLAUDE.md`, both skills, `VERIFY.md` and `RELINK.md`, `NOTICE`, the board's entry, parts of `GOVERNANCE.md` and of the specification, `capped` and `release-build.sh`. Of the changed files and the evidence folder it saw names only, and two commit subjects that name earlier findings. It opened `orchestration/release/` and `c-library.json` after the checks, `candidate.py` by grep, and the handoffs and the earlier evidence never.

It made one candidate, marked as not for a release, and agrees on all eight points, on one of them but for a wording:

| Point | By which means |
| --- | --- |
| `VERIFY.md` | All checksums OK. A stand-in for `gh` got 14 arguments, the commit among them; status 0. With a file left out: without the archive, `tar` has errors but the commands end with 0, as the page warns; without the list they fail; without the manifest the last line is `1` and `gh` is not called; without either signature bundle, nothing that it could run notices |
| Building it again | the same bytes, `40118329…` |
| `RELINK.md` | Unchanged: the same bytes. It built glibc from the release's sources with a message added to `open64.c`; both ways, the new `vertex` prints it, and builds `factorial`, which gives 120 |
| Vertex's source archive | 1173 files match `git ls-tree`, in their bytes and execute bits |
| The library's sources | They agree with the `.dsc`, the signed index and the distribution's `libc.a`. The signatures of the `.dsc` and the `.asc` were not checked |
| The link's inputs | The pack and LLD, with the host's libraries hidden: the same bytes. Without any one of 41 members the link breaks. `version.txt` is for information |
| The release's text and the manifest | They agree but for one wording, SC-5 below. Checked: sizes, digests, 440 and 16 tests, protections, statuses, the limits of 128 and 16 MiB |
| The entries on security | The candidate names none. OSV has two for its library, and the vulnerable code of neither is linked. For the release host's library, 2.39, OSV has the record's three; linked with that `libc.a`, what the record says is absent or not referred to is so |

It damaged 18 copies and noticed each; two controls passed.

**Not checked, in its words:** "`cosign`, `gh`; seccomp, descriptor, signal and memory limitations; conformance-runner claims in the protection table; language feature lists; `toolchain.flags`; `host.execution` beyond a virtualisation check; most crate versions (5 confirmed in the executable, others only agree across texts). I raised time limits (1800 s candidate, 3000 s glibc)."

What it found is SC-1 to SC-5 below. They were fixed after it, so it has not seen this head's pages.

## Skipped tests and why
None are skipped. Not covered: a host without `systemd-detect-virt`, where a candidate is refused; a source file so large that memory runs out.

## Correctness/security review notes
- The downloaded files are data: hashed, compared with the `.dsc`, copied. These programs unpack none and run none. The signature on the `.dsc` is not checked; its SHA-256 is Ubuntu's signed index's.
- `c_library.py` sends a version, a package's name and the release's name to OSV, and nothing else.
- The pack is unpacked by Python's `data` filter, into a scratch directory, and compared with the files that the linker opened.
- A field of the release's text that the manifest lacks, or that is empty, stops the candidate. So do braces that belong to no field.
- **Could a digest in these two files have met MT-10?** No. The defects were planted in copies, in a scratch directory, of `orchestration/release/`, `docs/release/`, `tests/conformance/` and `.github/workflows/`: no Rust source among them, and nothing was built from them. This branch changes no Rust source, manifest or recipe against `main`. And the digest that stands here, `40118329…`, is the one that the reviewer agent had in a fresh clone.
- The text and the pages in the archive are the commit's, and not the directory's. Each file of the checkout, and of the source archive, has the bytes that the commit has: both are compared with git's own names for them.

## Known limitations and outstanding questions
- **For the owner:** whether each of the three entries is accepted for a release. Nothing here presumes it.
- **[OWNER/LAWYER]** What the first part marks stays open. Of this part: whether these files beside the archive are enough for section 6; and for how long they are to be offered.
- Whether the executable of the runner's updated packages is the one that the reviewer agent linked, `38c3d2b9…`, is seen at the first rehearsal.
- When neither pocket gets anything for four days, there is no release until one does.
- When Ubuntu publishes another glibc, a release needs a new entry in `c-library.json`, by hand: its digests, and what is open. For another GCC package it needs one in `gcc.json`: decision 14. A candidate is refused until then. Nothing tells of a new GCC package before a candidate is tried: the daily look asks about the C library alone.
- What a candidate does not remove: the rest of `target/`, in which Cargo keeps what `rustc` said of itself (`.rustc_info.json`), and Cargo's home. The recipe's `--test`, run by hand, still takes the tests that earlier builds left in `target/debug`; the file it tests is the one it is given.
- `README.md` does not name the download yet: there is none.

## Review findings and resolution
The reviewer agent approved this part at `0e3fcb7`, with suggestions: MT-10 to MT-13. This head is not reviewed. The findings came from reviews of the first part at `e47567e` (R136), of the daily look (CW), and of this part at `702be13` without `c_library.py` and at `0e3fcb7` (MT), same-vendor agent reviews all, and from the second computation (SC). The reports are `reviewer-036package-e47567e-session.md`, `reviewer-036watch-e8cd8d1-session.md`, `reviewer-036watch-4b2a9f3-session.md`, `reviewer-036materials-702be13-session.md` and `reviewer-036materials-0e3fcb7-session.md` in `vertex-evidence/coordinator/`, and the one named under "Second computation". Each finding that changed a program had its tests before the change. The two after SC-5 and R136-6 are the coordinator's, who read the code and the texts at `df25710`. The last one is this session's own.

| Finding | Resolution |
| --- | --- |
| R136-7: the limit of two days has less room than the handoff said | Fixed: four days. The comment and the first handoff have the numbers of spring 2026, which this session read in Ubuntu's snapshots again (`vertex-evidence/VTX-036/pockets/`). The message names a quiet pocket as a possible cause |
| R136-8: an old version passes when a pin holds a newer one back | Fixed: decision 11. What apt does not show is a package from somebody else's repository under the archive's own names, and an old one when the two pockets' lists do not have that package at all. Both are refused by the record since `9689a9d`: decision 14. Before it, the same tests got a candidate with status 0 from a foreign, an old and an unrecorded `libgcc.a` |
| R136-9: a program named by `core.fsmonitor` can hide a change from git | Fixed for every call of git in `candidate.py` and `materials.py` |
| R136-10: the search above the checkout; the member that holds 2.43's text | Tests that every directory above and the checkout itself are searched. The member is `COPYING.LESSERv2`; the text was the right one |
| CW-1: an answer of OSV's that lacks entries on record gave status 0 | Fixed: decision 10. An empty answer, an empty list, a part, a last page that is empty and one that is not named each have a case, with accepted entries and without, in a rehearsal and not |
| CW-7: the line of an entry that is not on record was the same with a fix and without, so on the day of the fix the owner would not have been told | Fixed at `b064397`: it names the versions with a fix, as the line of one on record does. A test goes through four days: the entry, a fix, a second one, none. The daily look knows three kinds of line by how they begin, and the program's header says so; so a name or a version of OSV's that is not one word is no answer |
| MT-1: the release's text did not name `manifest.json` among the files to download, and `gh` does not compare an empty commit | Fixed: both texts name it, and without a commit `gh` is not asked and the last line is `1`. `test_pages.py` downloads the files that the release's text names and runs the commands on them |
| MT-2: "Building it again" stopped, for want of a Git repository | Fixed: it has the commands, Git's line among them. They are in that test too, and were run by hand on the real candidate |
| MT-3: a misspelt name on the record switched its check off | Fixed: a name that this version's `libc.a` does not have is refused, unless the entry says so in `not_in_libc_a`, as for `crypt`; and what it says there must be so |
| MT-4: the archive did not say where the release is | Fixed: `NOTICE` and `RELINK.md` have the address |
| MT-5: the way by `,ccs=` can be decided by the link | Fixed: `fopen`, `fopen64`, `freopen` and `freopen64` are on record, and `setmntent`, which the report does not have. See "The three open entries" |
| MT-6: what `RELINK.md` says was tried, and `libm.a` after a `make install` | Fixed. That the link stops for the two archives, and goes on once they are in the pack's `usr/lib64`, was tried here with this host's own |
| MT-7: the archive was unpacked before the signature was checked | Fixed: the signature comes first, and the test looks at the order |
| MT-8: nothing in a candidate says that the release workflow did not make it | **Declined** by the coordinator: the workflow publishes only what its own run has built, `candidate.py`'s text says that a candidate from somebody's own machine never leaves it, and its signatures would be missing |
| MT-9: no test noticed a text read from the directory, or a wrong command in the pages | The first is closed by `3d2ea9f`: the directory's bytes are the commit's, or there is no candidate. For the second there are `test_pages.py`, on stand-ins, and the first way of `RELINK.md` on this host's real link, in `test_materials.py`. Its second way runs there up to the build, which is asked only which `libc.a` it takes; the whole was run by hand on 31 December 2026 |
| The coordinator, by a measurement of the verification engineer's (`vertex-evidence/verification/stack/`): the release's text named very deep recursion alone as what uses up a stack | It says that the longer a function is, the fewer calls deep it can go, and what sets the size of the stack; no number, since section 5.4 leaves it open. Tried on a candidate's `vertex` with two functions, two depths and two sizes (`notes/check_stack.sh`): only the long one, deep, ended by the signal, and not with the larger stack |
| MT-10: a candidate can hold code that its commit does not have, when a source file was changed, built, and put back with its old time | Fixed: decision 13. Seen here first, with the reviewer agent's sequence: both digests are in the table of commands. The tests hold that nothing of an earlier build is there at each start of the recipe, its `--test` among them. The recipe has its own fix since pull request #138. The first handoff's statement was too strong, and says so now |
| MT-11: git shows another commit in the place of this one, when `git replace` told it to | Fixed for every call of git in these programs. The test has a checkout with another licence, which git calls clean |
| MT-12: a member's name passed among the functions, and a function's among the members, where the linker knows nothing of it; `fopen` has more names | Fixed. Of the more names, `_IO_fopen` and `_IO_fopen64` are the report's, and `__new_fopen` and `__fopen_internal` were found beside them, in the same member |
| MT-13: no test held who must have signed | Every word of the two commands is held now, as the page has them. That they are also `release.yml`'s is still to be tested: "Next" |
| SC-1: with a glibc in `lib64`, the second way of `RELINK.md` took the host's own library, and gave the released bytes | Fixed: the directory is named before the commands, with `usr/lib64` in it, and the build does not start when it has no `libc.a`. A test for each of the two, and by hand |
| SC-2: `RELINK.md` did not say to check the downloads; `VERIFY.md`'s list left out the source archive | Fixed. A test holds that each page's list names every file that its commands read |
| SC-3, SC-4: "in this order:" before files; "needs no Rust compiler", while the only LLD that was tried comes with Rust | Reworded: both pages say what is meant |
| SC-5: the release's text for a version that nobody asked about | Fixed: the text has a passage of its own for no answer, for no entries and for some |
| The prober's last one: the pack, the log and the manifest of a local candidate have the builder's paths or machine | As before: such a candidate is never published. See "Implementation and files changed" |
| R136-6, one reason was inexact | Corrected in the first handoff |
| The coordinator, on `VERIFY.md`: it said that the tag shows a release, and "nothing has been published yet", which is false for whoever reads it in a release | It says what the signature shows of a tag, and that who may make one is the project's rule on GitHub. It says how things stood when it was written. It and `RELINK.md` say that another release has its own version in the names |
| The coordinator, on `sources.py`: a connection that breaks off in the middle of an answer ended in a traceback | Fixed at `702be13`: it is a reason like the others, and the next address is asked. So is an answer that is no HTTP |
| Found by the last planted defects: the text of a release read from the directory, and not from the commit, passed. Behind it was a real gap. git calls a checkout clean when `core.autocrlf`, or an attribute set on this machine, has given its files other line ends; and `git archive` then writes other bytes too. Only the names in the source archive were compared | Fixed at `3d2ea9f`: the bytes of both are compared, and `tar.umask` no longer changes the archive's modes. Four tests, each seen to fail but the one on another repository in the commit, which came with the change |

## Next ready tasks and blockers
- The workflow of the release and the daily look are in work in another session. They call the three commands above.
- Once `VERIFY.md` and `release.yml` are on one branch, a test that they have the same commands.
- The rehearsal on GitHub's runner, which the owner starts.
- The owner's: the three entries, the three answers that ADR-0015 leaves to be adopted, the repository's settings, and the release itself.

## Owner approval if applicable
None is asked for by this part.
