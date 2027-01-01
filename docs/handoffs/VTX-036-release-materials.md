# Engineering handoff: VTX-036, the release's materials

Task ID: VTX-036
Primary: Claude (a session in the implementer's role)
Reviewer: a Claude reviewer agent, a same-vendor agent review; then a formal review on GitHub by `GOVERNANCE.md`, "Review and merge". Neither has seen this head.
Branch: `feat/VTX-036-release-materials`
Base SHA: `e47567e31cfd9bc71cf148e75c8908d19e2002e3`, the head of `feat/VTX-036-release-package` (pull request #136), merged in by `dc2e35e`. It is to merge after that one.
Head SHA: the commit that adds this revision of the file, named in the report to the coordinator. The code is that of `e2ef00a`.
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

## Implementation and files changed
All commands are `python3 -I orchestration/release/NAME`.

| File | What |
| --- | --- |
| `docs/release/c-library.json` | for 2.39-0ubuntu8.14 and for the development host's 2.43-2ubuntu2.9: the SHA-256 of `libc.a` and of the four source files, and the entries on its security that have no fix |
| `sources.py OUT` | fetches the source files of the installed version, by those digests |
| `c_library.py [--rehearsal] [VERSION]` | asks OSV about the version. 0 the entries on record, all accepted, and no other; 1 refused; 2 nothing can be said |
| `candidate.py OUT SOURCES` | as before, and with the materials |
| `materials.py`, `host.py`, `notes.py`, `protection.py` | the materials and what is asked of the link; the machine, for the record; the release's text; the executable's own segments |
| `docs/release/RELINK.md`, `VERIFY.md`, `release-notes.md`; one line in `NOTICE` | for the reader of a release. `release-notes.md` was written by another Claude session, on `feat/VTX-036-release-notes` |
| `test_*.py`, `stand_ins.py` | 154 tests, those of the first part among them |

A candidate, here of version 0.1.0, is a directory with these files, all but the last one listed in it:

- `vertex-v0.1.0-x86_64-linux.tar.gz`, `vertex-v0.1.0-source.tar.gz`, `vertex-v0.1.0-link-inputs.tar.xz`
- glibc's four: `.dsc`, `.orig.tar.xz`, `.orig.tar.xz.asc`, `.debian.tar.xz`
- `manifest.json`, `conformance.log`, `release-notes.md`, `SHA256SUMS`

**A candidate made on somebody's own machine stays there.** Its manifest and its text name the machine's system, kernel and processor, and the link's inputs its directories. None of that is in this file or in the repository.

## Relinking, shown
Done on the development host, on the candidates of `ba0516e` and `7e45e9a`, each with the page that is in its archive, and with the same results. Only the two paths that the page asks its reader for were put in. The script, the changed member's source and the output are in `vertex-evidence/VTX-036/relink/`.

The changed library is a copy of this host's `libc.a` in which one member, `xpg-strerror.o`, was replaced: it puts a mark before the text of an error.

| | SHA-256 of the executable | What it says of a file that is not there |
| --- | --- | --- |
| released | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622` | `No such file or directory (os error 2)` |
| from the link's inputs, unchanged | the same | |
| from the link's inputs, with the changed library | `cc2d0d1cc10f15665d38f5b8e367e33c1fd244b1845d02057f337514e9a12771` | `[changed C library] No such file or directory (os error 2)` |
| from Vertex's source, with the changed library | `cc2d0d1c…`, the same as the line above | the same as the line above |

Both relinked files pass the recipe's `--check`, and compile a program that runs. The reviewer agent did the same with a whole glibc 2.43 built from the candidate's source files, both ways, and with 2.39-0ubuntu8.14 built from the files on record, the first way; its report is the one on MT below. **Not tried:** an LLD other than Rust's; any of this on Ubuntu 24.04.

## The three open entries
`c-library.json` has each with what Ubuntu says, what is known of it in the executable, and what must not be linked or called. **None is accepted.**

| Entry | A candidate is refused when | What that does not decide |
| --- | --- | --- |
| CVE-2016-20013 | `sha256-crypt.o` or `sha512-crypt.o` is linked, or something linked refers to `crypt` or `crypt_r` | |
| CVE-2026-121757 | `iconv_open.o`, `newlocale.o` or `uselocale.o` is linked, or something linked refers to one of these functions, to `setlocale`, `fopen`, `fopen64`, `freopen`, `freopen64` or `setmntent` | That glibc's own members never open a file with `,ccs=`. They do it by a name that is not for others, `_IO_new_fopen`. This session read the 18 members of 2.39-0ubuntu8.14's `libc.a` that refer to it, in the source with Ubuntu's patches: 17 have a mode of their own without it, and the last is `setmntent`, which is on the list |
| CVE-2026-145112 | `regex.o` or `rpmatch.o` is linked, or something linked refers to `regcomp`, `regexec`, `re_search`, `re_match` or `rpmatch` | |

- Each name on record must be in that `libc.a`, or the record says that it is not: the linker says nothing of a name it does not know.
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

## Exact test commands and observed results
All on the development host.

| Command | Observed |
| --- | --- |
| `orchestration/checks.sh` at `e2ef00a` | exit 0; 16 of 16 checks pass, and the tree is clean after it |
| `orchestration/capped python3 -I -B -m unittest discover -s orchestration/release` at `e2ef00a` | 154 tests, OK, as a part of the line above |
| `candidate.py OUT SOURCES` at `7e45e9a`, whose programs and pages are the same, with the real sources of 2.43-2ubuntu2.9 | status 0, in 55 s, with planted defects running beside it. The executable is `40118329…`, that of the first part's candidates; every file is in `SHA256SUMS` with its digest |
| `sources.py OUT` at `3d2ea9f` | status 0: the four files of 2.43-2ubuntu2.9, from Launchpad |
| `c_library.py 2.39-0ubuntu8.14` at `7e45e9a`, as the three lines after it | status 1: the three entries, not accepted |
| the same with `--rehearsal` | status 0: the three entries, and "Not accepted: 3" |
| `c_library.py 2.39-0ubuntu8.12` | status 1: no record of that version |
| `c_library.py`, on this host | status 2: the record names no place to ask about 2.43-2ubuntu2.9 |
| the checks of `SHA256SUMS` in `VERIFY.md`, on the candidates of `ba0516e`, `8122362`, `702be13`, `b064397` and `7e45e9a` | every line `OK`, the executable's among them |
| "Building it again" in `VERIFY.md`, as it stands, on the candidate of `7e45e9a` (`notes/building-again-7e45e9a.txt`) | the recipe ends with 0 and names `40118329…`, the released executable's |
| both ways of `RELINK.md`, as they stand, on the candidate of `7e45e9a` (`relink/show.py`, `run2-7e45e9a.txt`) | as under "Relinking, shown" |
| the commands and claims of `release-notes.md`, on the same five (`vertex-evidence/VTX-036/notes/check_notes.py`) | all as the page says |

- **Tests first**, but for `c_library.py`: its first version was written before its tests. The planted defects are what checks them.
- **Planted defects:** 287 of one or a few lines each, and 282 were noticed. Each counts as last run, at a commit since which its lines have not changed: 104 at `df25710`; 8 on `sources.py` at `702be13`; 112 on `materials.py` and `candidate.py` at `3d2ea9f`; 33 on `c_library.py` at `b064397`; 30 on the lines changed for MT-1 to MT-7, the pages' and the record's among them, at `7e45e9a`; 2 on the files in the source archive at `e2ef00a`. The numbers hold two controls with nothing planted, which passed every test, as they must.
  - 5 were not noticed, and none can change a result. Four are the first handoff's: the tested file is a copy and not unpacked; the second link has another revision's profile; the archive's digest in the manifest, and the log, are not looked at once more at the end. The fifth reads the text of a release from the directory and not from the commit: since `3d2ea9f` the two are the same bytes, or there is no candidate. Only a change made and undone between two calls of git would show it.
  - In its first run, on `f5e1353`, the list for this part had nine that no test noticed. Eight got a test. The ninth was the one on the release's text, and led to the last finding in the table below. Later one row of that list turned out to be wrong: it was to let a source archive pass that has more files than the commit, and switched the whole comparison off. Restated, it was not noticed until `e2ef00a`, which has a test for it. Nothing is known that makes git write such an archive.
  - The program, the lists and the logs are in `vertex-evidence/VTX-036/planted/final/` and `planted/part2/`. One run was stopped after ten rows and begun again (`final/run1-stopped.log`).
- **One run without the limits:** at 17:14 on 2026-12-31 this session started `check_notes.py` on the candidate of `df25710` without `orchestration/capped`, against rule 6 of `CLAUDE.md`. It ran the built `vertex` and the small program that the page has it compile, and ended normally. It was repeated under `capped`, with the same result, and that is the run in the table.
- **On CI's runner:** nothing of this part has run there. The first part's checks passed there on `0aa4c69` and `e47567e`; the first handoff has the numbers, "Inventory by build host".

### Second computation
`GOVERNANCE.md` ("Review and merge") asks for one, written from the specification by an agent that has not read the implementation. **Whether there is one for this part is the coordinator's to record:** a prober is to work from `RELINK.md` and `VERIFY.md` alone once this head is there. What there is so far is evidence and not that computation, since whoever made it had read the code:
- **The reviewer agent of the report on MT** built glibc 2.43 from a candidate's source files, with one message changed, and linked `vertex` with it both ways of `RELINK.md`; it did the first way with 2.39-0ubuntu8.14 too, built from the files on record. Each time `vertex` printed the changed message. It compared the record's source files and `libc.a` of 2.39-0ubuntu8.14 with Ubuntu's signed index, whose signature it checked.
- **This session** did what is under "Relinking, shown", and the rows of the table above on the two pages.

## Skipped tests and why
None are skipped. Not covered: a host without `systemd-detect-virt`, where a candidate is refused; a source file so large that memory runs out.

## Correctness/security review notes
- The downloaded files are data: hashed, compared with the `.dsc`, copied. These programs unpack none and run none. The signature on the `.dsc` is not checked; its SHA-256 is Ubuntu's signed index's.
- `c_library.py` sends a version, a package's name and the release's name to OSV, and nothing else.
- The pack is unpacked by Python's `data` filter, into a scratch directory, and compared with the files that the linker opened.
- A field of the release's text that the manifest lacks, or that is empty, stops the candidate. So do braces that belong to no field.
- The text and the pages in the archive are the commit's, and not the directory's. Each file of the checkout, and of the source archive, has the bytes that the commit has: both are compared with git's own names for them.

## Known limitations and outstanding questions
- **For the owner:** whether each of the three entries is accepted for a release. Nothing here presumes it.
- **[OWNER/LAWYER]** What the first part marks stays open. Of this part: whether these files beside the archive are enough for section 6; and for how long they are to be offered.
- Whether the executable of the runner's updated packages is the one that the reviewer agent linked, `38c3d2b9…`, is seen at the first rehearsal.
- When neither pocket gets anything for four days, there is no release until one does.
- When Ubuntu publishes another glibc, a release needs a new entry in `c-library.json`, by hand: its digests, and what is open. A candidate is refused until then.
- `README.md` does not name the download yet: there is none.

## Review findings and resolution
No verdict on this part yet. These came from reviews of the first part at `e47567e` (R136), of the daily look (CW), and of this part at `702be13` without `c_library.py` (MT), same-vendor agent reviews all. The reports are `reviewer-036package-e47567e-session.md`, `reviewer-036watch-e8cd8d1-session.md`, `reviewer-036watch-4b2a9f3-session.md` and `reviewer-036materials-702be13-session.md` in `vertex-evidence/coordinator/`. Each had its tests before the change. The two after CW-7 and R136-6 are the coordinator's, who read the code and the texts at `df25710`. The last one is this session's own.

| Finding | Resolution |
| --- | --- |
| R136-7: the limit of two days has less room than the handoff said | Fixed: four days. The comment and the first handoff have the numbers of spring 2026, which this session read in Ubuntu's snapshots again (`vertex-evidence/VTX-036/pockets/`). The message names a quiet pocket as a possible cause |
| R136-8: an old version passes when a pin holds a newer one back | Fixed: decision 11. Not changed: a package from somebody else's repository, under the archive's own names, passes, as `candidate.py` says; so does an old one when the two pockets' lists do not have this package at all, as `packages.py` says |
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
