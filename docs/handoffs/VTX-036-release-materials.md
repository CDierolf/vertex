# Engineering handoff: VTX-036, the release's materials

Task ID: VTX-036
Primary: Claude (a session in the implementer's role)
Reviewer: a Claude reviewer agent, a same-vendor agent review; then a formal review on GitHub by `GOVERNANCE.md`, "Review and merge". Neither has seen this head. The reviewer agent approved `0e3fcb7`, `f62742e`, `12b1967`, `928603e`, `db8183a`, `8900c30`, `1af5213` and `0787a60`, each with suggestions. ChatGPT asked for changes at `8900c30` (pull request #147): R147-GPT-1 below.
Branch: `feat/VTX-036-release-materials`
Base SHA: `679053746cca86ec805de6898cc6213540895e55`, `main` with pull request #130, merged in by `8900c30`. Before it came `9e071a0` (#149) by `a7ba651`, `3daf7f0` (#146) by `134e015`, `4362656` (#145) by `928603e`, `8f05549` (#143) by `12b1967`, `02402ec` (#138) by `8e7251b`, `76f0a2e` (#135) by `4eceae2`, and `e9b0691`, with the first part (#136), by `7a0c882`. The branch was made from that part's branch, at `e47567e` since `dc2e35e`; what #136 changed after it is `NOTICE` and the first handoff alone.
Head SHA: the commit that adds this revision of the file, named in the report to the coordinator. Everything but this file and two fields of the board's entry is that of `474c58d`.
Status: second part. A candidate now holds everything that a release is to publish, but for the signatures. Nothing was published, signed or uploaded. The task is not done: see "Next".

The first part has a handoff of its own, `VTX-036-release-package.md`. What stands there is not said again here.

## Scope and acceptance criteria
| The acceptance asks | Here |
| --- | --- |
| glibc's exact corresponding sources and any patches | `sources.py` fetches them, and `candidate.py` puts them beside the archive, each by the SHA-256 on record. They are for the version that was linked, or there is no candidate. The same for GCC, whose runtime files are linked too: "Licences: what is shipped, and why" |
| Vertex's complete source or linkable objects | both: the commit's files, and a pack of all that the linker read |
| Build and relink instructions sufficient to use a modified glibc | `RELINK.md`, also in the archive. Shown on a real candidate: "Relinking, shown" |
| Each release names its C library's exact version, source and patch digest | `docs/release/c-library.json`, and `c_library` in the manifest |
| An affected release is gated on the fix, or on the owner's explicit acceptance of the risk | `c_library.py` asks OSV and stops at an entry that is not on record, has no assessment, is not accepted as it now stands, or is fixed by now, and at one on record that OSV does not return. **No entry is accepted: that is the owner's** |
| The release's text says which memory-protection tests exist; it quotes its record | `docs/release/release-notes.md`, filled from the manifest |
| How to verify | `VERIFY.md`, also in the archive. The commands on signatures have not been run on a release of Vertex |
| The release workflow and the daily look | not on this branch. Each comes in a pull request of its own that the owner approves |

## Specification and ADR references
- ADR-0015, conditions 2 and 5, and "The answers" of 2026-12-22.
- RFC-0004, "The evidence record": its fields are in the manifest and in the release's text. The text says "Tier 1 (provisional)".
- LGPL 2.1, section 6; GPL 3, section 6, and the GCC Runtime Library Exception 3.1. **No legal clearance is claimed, and no lawyer has looked at this.** The section "Licences: what is shipped, and why" says what is shipped and why.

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
| `docs/release/gcc.json` | the same of GCC's packages, `libgcc-13-dev` and the development host's `libgcc-15-dev`, with the three source files of each, without entries; and what to do for a new version |
| `sources.py OUT` | fetches the source files of the installed glibc and of the installed GCC package, seven in all, by those digests |
| `c_library.py [--rehearsal] [VERSION]` | asks OSV about the version. 0 the entries on record, all assessed and accepted, and no other; 1 refused; 2 nothing can be said |
| `candidate.py OUT SOURCES` | as before, and with the materials |
| `materials.py`, `host.py`, `notes.py`, `protection.py` | the materials and what is asked of the link; the machine, for the record; the release's text; the executable's own segments |
| `docs/release/RELINK.md`, `VERIFY.md`, `release-notes.md`; parts of `NOTICE`; a paragraph in `README.md`, "License" | for the reader of a release. `release-notes.md` was written by another Claude session, on `feat/VTX-036-release-notes` |
| `test_*.py`, `stand_ins.py` | 266 tests, those of the first part and of the release gate (#140) among them |

A candidate, here of version 0.1.0, is a directory with these files, all but the last one listed in it:

- `vertex-v0.1.0-x86_64-linux.tar.gz`, `vertex-v0.1.0-source.tar.gz`, `vertex-v0.1.0-link-inputs.tar.xz`
- glibc's four: `.dsc`, `.orig.tar.xz`, `.orig.tar.xz.asc`, `.debian.tar.xz`
- `vertex-v0.1.0-gcc-source.tar`: the three files of GCC's source package, unchanged, in one archive. On the release's host that is about 93 MB, and on the development host 109 MB; the rest of a candidate is about 31 MB
- `NOTICE`, and the licence texts of GCC and of glibc as files of their own, `licenses-gcc-COPYING3` for one. Both are inside the link's inputs too
- `manifest.json`, `conformance.log`, `release-notes.md`, `SHA256SUMS`

**A candidate made on somebody's own machine stays there.** Its manifest and its text name the machine's system, kernel and processor, and the link's inputs its directories. None of that is in this file or in the repository.

## Licences: what is shipped, and why
The coordinator decided what follows. As it reports, the owner told it in its session on 2026-12-31 to bring no questions on GCC and on licensing, and to settle them. ChatGPT's review of these decisions is part of its review of the pull request, and has not been made yet. Every mark **[OWNER/LAWYER]** of the two handoffs is settled here. The rule: **where a licence could be read in two ways, the release does what the stricter reading asks.** One thing still rests on a reading: that the GCC Runtime Library Exception covers the link, the row on it below.

This is no approval in the sense of `GOVERNANCE.md`, "The owner's approval", which a relayed message cannot be. ADR-0015 has the way: the owner adopts its answer on licences, or not, by approving the release workflow's pull request and authorising the release. No question is put to the owner for it, and the board's entry says the same.

| What could be read in two ways | What the release does | Why |
| --- | --- | --- |
| The link's inputs hold `libgcc.a`, `libgcc_eh.a`, `crtbeginS.o` and `crtendS.o` unlinked. The Exception speaks of a combination with other modules, and not of these files alone (MT-14) | GCC's complete source, in exactly the version that was linked, is a file of the same release. `NOTICE` and the licence texts are in the pack and beside it | GPL 3, section 6 d, asks for "equivalent access to the Corresponding Source in the same way through the same place". It would allow another server with clear directions. This does not rely on one |
| Is a notice prominent enough (LGPL 2.1, section 6) | It stands in three places: near the top of the release's text, in the archive's top-level `NOTICE`, and in `README.md`. Each says that the library is used, and that the library and its use are covered by its licence | The section asks for "prominent notice with each copy of the work that the Library is used in it and that the Library and its use are covered by this License". A test holds the sentence in all three |
| For how long the files are offered | As long as the executable is, in the same release; the release's text says so. If a release is withdrawn, all of it goes, the executable first | Section 6 d of both licences: the same place. At no moment is the executable there without its sources |
| Is Rust 1.100.1 among what section 6 excepts, as "normally distributed … with the major components … of the operating system" | Not relied on. The first way of `RELINK.md` needs a C toolchain alone: GNU `ld` links the pack with the changed library, without anything of Rust. For the second way, and for the same bytes as the released file, the page names Rust's own archive by its address and SHA-256 | "Relinking, shown". The archive's digest is from Rust's list for that version. The archive itself was not unpacked or run, and the signature on the list was not checked |
| Does the Runtime Library Exception cover the link | It is relied on for one thing: that the executable as a whole need not be under GPL 3. The source of everything that is linked is public or in the release in any case | The Exception: "You have permission to propagate a work of Target Code formed by combining the Runtime Library with Independent Modules … provided that all Target Code was generated by Eligible Compilation Processes", and a process is eligible "if it is done using GCC, alone or with other GPL-compatible software, or if it is done without using any work based on GCC". glibc's part is compiled by GCC. Rust's part is compiled by `rustc` with LLVM, which is no work based on GCC |
| `plural.o` of glibc: GNU Bison makes its source from `intl/plural.y`, and adds a parser with terms of its own | `NOTICE` has Bison's exception in full | The generated file is in no source archive: glibc's `Makefile` has it made during the build. So the terms were read in the file that Bison copies them from, `bison.m4` of both Bison packages of Ubuntu 24.04, which are the same: "As a special exception, you may create a larger work that contains part or all of the Bison parser skeleton and distribute that work under terms of your choice, so long as that work isn't itself a parser generator using the skeleton or a modified version thereof as a parser skeleton." `vertex` is no parser generator. That settles it. Which of the two packages made Ubuntu's glibc is not known, and makes no difference |

- **Why one archive for GCC's source.** GitHub renames a release's file when its name has a character such as `~`, as the version of GCC on Ubuntu 24.04 has. The names in `SHA256SUMS` and in the `.dsc` would then not be those of the files.
- **Size and time.** GitHub's limit is 2 GiB for a file, and none for a release. `sources.py` fetched the development host's seven files, 130 MB, in 17 seconds; each address has a time limit of 60 seconds without an answer. The release host's seven are 113 MB; they were fetched here too, by another script.
- **The address is Launchpad's**, for GCC as for glibc. It keeps what `archive.ubuntu.com` deletes: on 2026-12-31 the version of gcc-13 before this one was still at the one, and no longer at the other.
- Evidence: `gcc_sources.py` and `bison_terms.py` in `vertex-evidence/VTX-036/`, each with its output, and the fetched files.

## Relinking, shown
Done on the development host, on the candidates of `ba0516e`, `7e45e9a`, `b7ef158`, `848f527` and `8b9441a`, each with the page that is in its archive, and with the same results. The way with GNU `ld` is new in the last one (`run5-8b9441a.txt`); it was run with `/usr/bin` and `/bin` alone on `PATH`, where neither `rustc` nor an LLD is. Only the paths that the page asks its reader for were put in. At `b7ef158` the changed library lay in `usr/lib64`, as `make install` leaves it; with one in `usr/lib/x86_64-linux-gnu` and the page's commands as they stand, the second way stopped and built nothing. The script, the changed member's source and the output are in `vertex-evidence/VTX-036/relink/`.

The changed library is a copy of this host's `libc.a` in which one member, `xpg-strerror.o`, was replaced: it puts a mark before the text of an error.

| | SHA-256 of the executable | What it says of a file that is not there |
| --- | --- | --- |
| released | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622` | `No such file or directory (os error 2)` |
| from the link's inputs with the release's own linker, unchanged | the same | |
| from the link's inputs with GNU `ld` 2.46, with the changed library | `e741c03042369e31293bd98eadd7fd228df0bed14bf8c930f2bd5d9a3d24e01b` | `[changed C library] No such file or directory (os error 2)` |
| from the link's inputs with the release's own linker, with the changed library | `cc2d0d1cc10f15665d38f5b8e367e33c1fd244b1845d02057f337514e9a12771` | `[changed C library] No such file or directory (os error 2)` |
| from Vertex's source, with the changed library | `cc2d0d1c…`, the same as the line above | the same as the line above |

All three relinked files pass the recipe's `--check`, and compile a program that runs. GNU `ld` warns of `getaddrinfo` and `getpwuid_r`, and the page says so. Conformance was not run on its result: it is the reader's own file, and no release. The reviewer agent did the same with a whole glibc 2.43 built from the candidate's source files, both ways, and with 2.39-0ubuntu8.14 built from the files on record, the first way; its report is the first one on MT below. The prober's own build is under "Second computation". **Not tried:** an LLD other than Rust's; another version of GNU `ld`; any of this on Ubuntu 24.04.

## Where the pages' commands stop
ChatGPT's finding R147-GPT-1, which the coordinator reproduced: the second block of `VERIFY.md` ran `tar` whatever the check before it had said, and `--ignore-missing` passes over a file that is not there. The same held wherever a block had a command on a line of its own.

- **The rule:** nothing is unpacked, built from or run before the file has exactly one line in the list and its digest is right. The executable is looked at in the same way right after the unpacking. Each command hangs on the one before it by `&&`, so the status of the block is that of the first failure, in the reader's own shell, which stays open and as it was.
- **How:** a shell function of four lines, `listed FILE`, the same in both pages. `awk` takes the digest of each line whose name is the file's, and `sha256sum` only works out the digest of the file. The shell compares the two, and prints `OK` or `FAILED`. With no line there is nothing to compare, which counts as a failure; two lines are never equal to one digest. A line counts only in the form that `candidate.py` writes: 64 digits, two blanks, the name (MT-39). The function's body runs in a shell of its own, by its round brackets, so it leaves no variable behind.
- **No `sha256sum` is asked for a verdict** (MT-41). Until `0787a60` the line went to `sha256sum -c`. The reviewer agent read in the sources that BusyBox 1.20.2 to 1.25.1 ends with 0 there when it is given nothing, and that toybox 0.8.6 to 0.8.12 reads no input there at all and ends with 0. So with the first a file without a line passed, and with the second every file did. Nobody has run the two programs themselves here; the tests have a stand-in for each, written from that description. Now there is no option that a program may not know, no word in the reader's language, and no list that it could pass over. `orchestration/release-build.sh` works its digests out in the same way.
- **Where:** `VERIFY.md`, the list and "Building it again"; `RELINK.md`, both blocks of the first way, the second way, and glibc's source, which had no block and now has one. `dpkg-source` compares the other files with the `.dsc` by itself, and unpacks nothing when one differs (tried on a small package made for it). The release's text does not unpack any more: it sends to `VERIFY.md`, which does, and looks at the executable by its digest before it runs it. That digest stands in the text itself, and the comparison is the same, without the list.
- **Each block of the release's text that starts `vertex` has that look itself** (MT-38). A sentence alone would hold for those who read it. The reviewer agent pasted the whole page with another executable in the archive, and the second block ran it. Now the look fails there too, and nothing runs. It costs the reader one line more, and a second `vertex: OK`. To make one block of the two was the other way; then the program to save would have had to be written by the shell, and the page is easier to follow with a file that one saves. The sentence is there as well.
- **Between two sections no shell stops anybody.** So each section says what is seen when all is well, and "go no further" when it is not. That goes for the signature too: whoever goes on after `cosign` has failed is checking files against a list that nobody vouches for.
- The list check of `RELINK.md` keeps `--ignore-missing`, because the reader has only some of the files. It unpacks nothing, and the page says that a missing file is passed over without a word. It fails with BusyBox's `sha256sum`, which does not know that option; the page says so, and that the blocks after it do without it.

What the new tests say of the pages as they were at `8900c30` (`planted/gpt1/old-page-final-rows.txt`; there `listed` is taken as empty, so that the old blocks run as they stood). Each case was run in an open `sh`, `bash` and `zsh`:

| Test, in `test_pages.py` | On the old pages |
| --- | --- |
| a file is another valid archive, is missing, has no line, has two (beside each other, or a wrong one before or after), has one for a similar name or for the name in a directory; there is no list, or an empty one | fails in 75 of 77 cases: the archive was unpacked, the recipe was started, or the status was 0. Eleven of the 75 are glibc's source, for which the page had a sentence and no block, so nothing ran there. The two that passed are `RELINK.md`'s first way without its file, in both blocks, where `tar` failed and the rest hung on it |
| a file that is on the list and is no archive, is cut short, or holds another directory | fails for `VERIFY.md`'s list, which ended with 0, and for both builds from the source, which went on and made a Git repository in the directory of the downloads. The first way of `RELINK.md` passed |
| `git` fails in one of its three steps | fails for both builds |
| another executable in the archive; no line for it; two | fails. Of another executable the old block did give a status that is not 0; of one without a line, or with two, it did not |
| the blocks without `listed` | fails: none of them had looked at its file |
| the release's text with another `vertex` in the directory | fails at its first line: the block had no look at the executable, and no digest. So the old block was not run with another one |
| the right case | passes on the old pages too, but for the lines that are printed |

The tests of MT-38 to MT-40 on the pages as they were at `1af5213` (`planted/gpt1/mt38/on-1af5213.txt`):

| Test | On those pages |
| --- | --- |
| all blocks of "Try it" in a row, with another executable | it ran: `vertex: FAILED`, then the other program's own line, then `120` |
| a line of the list with one blank and another sign before the name, where the file of that name is right and the real one is not | fails for each of the seven files that a block looks at, in all three shells: the look said `OK`, of the other name, and the block went on |
| the file's own line with ` *` before the name | fails, as above. The file itself was right |
| the same with one blank, or with a tab and a blank | passes: the old comparison did not match the first, and the development host's `sha256sum` refuses the second |
| a `sha256sum` that answers in French; one that knows no long option | fails on all three pages: `Réussi` in place of `OK`, and nothing at all |

The tests of MT-41 on the pages as they were at `0787a60` (`planted/gpt1/mt41/on-0787a60.txt`), with a stand-in for each of the two programs:

| Test | On those pages |
| --- | --- |
| another file, with toybox's | the block went on in all six places that unpack something, and the release's text ran the other executable |
| no line for the file, two lines, an empty list, with either | the same in those six places |
| the right files, with toybox's | fails on all three pages: no `OK` was seen |
| a failure is seen as `FAILED`, with the file's name | fails where the list had no line for the file, or two: the block printed nothing |

## CVE-2016-20013, CVE-2026-121757 and CVE-2026-145112
These are the entries on 2.39-0ubuntu8.14 that had no fix from Ubuntu on 2026-12-31. `c-library.json` has each with what Ubuntu says, what is known of it in the executable, and what must not be linked or called.

**An assessment and an acceptance are two things, and the record, the manifest, the release's text and the lines of `c_library.py` have them apart** (ChatGPT's decision as architect, by the coordinator's message; no review):
- The **assessment** is this project's own, and technical.
- The **acceptance** of the risk is the owner's, by the name of the entry. It may come together with the authorisation of the release, and never from silence or from a general instruction. **None of the three is accepted.**
- **An acceptance counts for all that the release's text says of the entry, and for nothing else.** `accepted` has three fields: `words`, one line in which the entry's own name must stand; `day`; and `given_for`, a copy of what the entry said then. Once any of that changes, appears or goes away, the entry is not accepted. Its line from `c_library.py` says why and shows what holds today (CW-14, MT-25 and MT-27, the coordinator's decisions).
  - In `given_for`: `about`; the whole `assessment`, `a_candidate_shows` with it, because the text shows that one before `result`; and `fixed_by_glibc`, because the text has a sentence on it in the same line, and a fix that is out at glibc is another risk than none.
  - Not in it: the names under `not_linked`, `not_referred_to` and `not_in_libc_a`, which the manifest has under `shown`. They are how a candidate shows its assessment, each one anew, and the text does not have them. One name more makes that look stricter, and would end an acceptance without a reason. One name less does weaken it, and a test holds the names of each entry, for every version on record that has entries (MT-33). `ubuntu`, `in_the_executable` and `reached` are in neither the text nor the manifest. `reached` has the argument behind an assessment: if it falls, `result` has to change with it, and only a reviewer sees to that.
  - Whether the words say yes, and whether the day has come, no program looks at. That is for the reviewer of the change that enters them.
  - It is not tied to a release. It counts for each one as long as all of that holds, and the release's text says no more than this (MT-28).
- **Nothing may stand twice in a record:** no key, no version, and no entry for one version. The gate for a tag, a rehearsal, the daily look and the candidate all read the records through `materials.read`, which refuses them and names what it found (MT-32 and MT-35).
- **What is printed of an entry is one line, without `<`:** its name, `about`, `fixed_by_glibc`, `result`, `a_candidate_shows`, and the day on which OSV was asked. `materials.read` refuses anything else, so no line of one entry can look like one of another, in the release's text, in the gate's output or in an issue of the daily look, and no tag such as `<br>` can do it where the text is displayed (MT-36 and CW-19). The owner's `words` are held to the same rule in `acceptance`: they do not count, and are not printed.
- **When the evidence on what is reached gets weaker, the assessment is made again, also when its summary would stay the same** (ChatGPT's review of #147). `c-library.json` says so, and that no program notices it. Of CVE-2026-121757 it says in plain words that it stays uncertain whether the converter can be reached: in `result`, which the release's text prints, and in `reached`.
- An entry that is not on record, one without an assessment, and one for which a fix is out each block a release, accepted or not. They stop a rehearsal too.

| Entry | Assessment on record | What a candidate says of its own executable |
| --- | --- | --- |
| CVE-2016-20013 | not yet shown | "not affected", when its own link shows it |
| CVE-2026-121757 | no reachable path demonstrated; uncertainty remains | the same words, whatever its link shows. Never "not affected" |
| CVE-2026-145112 | not yet shown | "not affected", when its own link shows it |

"Its own link shows it" means three looks at the exact candidate, and a candidate is refused when one of them says otherwise: the link took none of the members that the record names; the `libc.a` has each name on record, or the record says that it has not; and nothing linked refers to one of the functions. The manifest then has, under `c_library.open`, the assessment and the names it was shown for. To make the evidence again, unpack the same release's link inputs and ask their own linker: `assessment_and_acceptance` in `c-library.json` has the commands.

No candidate of the release's own version has been made by this session, so nothing here calls the release "not affected" by any of the three. A Claude reviewer agent made one at `f62742e`, `38c3d2b9…`, with Ubuntu 24.04's two packages unpacked as data and stand-ins for `dpkg` and apt. The three looks passed there. It is not the release's candidate, and its manifest is older than these words.

What each look is for:

| Entry | A candidate is refused when | What that does not decide |
| --- | --- | --- |
| CVE-2016-20013 | `sha256-crypt.o` or `sha512-crypt.o` is linked, or something linked refers to `crypt` or `crypt_r` | |
| CVE-2026-121757 | `iconv_open.o`, `newlocale.o` or `uselocale.o` is linked, or something linked refers to one of these functions, to `setlocale`, `fopen`, `freopen` or `setmntent`, by any name that the library has for it and does not use itself: `fopen64`, `_IO_fopen`, `_IO_fopen64`, `__new_fopen`, `__fopen_internal` and `freopen64` too | That glibc's own members never open a file with `,ccs=`. They do it by a name that is not for others, `_IO_new_fopen`. This session read the 18 members of 2.39-0ubuntu8.14's `libc.a` that refer to it, in the source with Ubuntu's patches: 17 have a mode of their own without it, and the last is `setmntent`, which is on the list. Its other name, `__setmntent`, is not: two of glibc's own members call it, `fstab.o` and `pathconf.o`, with a mode of their own |
| CVE-2026-145112 | `regex.o` or `rpmatch.o` is linked, or something linked refers to `regcomp`, `regexec`, `re_search`, `re_match` or `rpmatch` | |

- Each name on record must be in that `libc.a`, a member's among its members and a function's among its functions, or the record says that it is not there: the linker says nothing of a name it does not know.
- The linker itself says what refers to a function (`--trace-symbol`), in a link of its own whose result is thrown away. It is asked of `__libc_start_main` too, which every static link refers to: without an answer on that one, its silence on the others counts for nothing.
- glibc has fixed CVE-2026-121757 and CVE-2026-145112 on its 2.39 branch, on 4 and 15 December. Both commits were read on glibc's own server. Neither fix is among the patches of 2.39-0ubuntu8.14.
- The reviewer agent's report on all three, older than these words, is `vertex-evidence/coordinator/reviewer-036-open-cves.md`. It linked with 2.39-0ubuntu8.14; this session has not.

## Decisions (accepted vs proposed)
All are proposed; none changes an accepted decision.
1. **The digests of glibc's sources are in the repository**, taken from Ubuntu's signed index on 2026-12-31. So the address they come from needs no trust, and a new version of the C library needs a reviewed change.
2. **The address is Launchpad's.** Ubuntu's archive deletes superseded versions, and refuses Python's client. It was not disguised to get round that.
3. **`candidate.py` still uses no network.** The sources are fetched before it, by a command of their own.
4. **The link's inputs are LLD's own `--reproduce` pack.** Every candidate is linked again from the pack alone, and must be the same file. The pack is not the same twice: it holds a name that rustc makes up each time.
5. **OSV is asked a control question.** It answers "nothing" of a package it does not know, too. So it is asked about version 0 as well, which has entries; without them its answer counts for nothing. An answer with a field that is not known is none.
6. **An entry with a fix is refused, accepted or not.** What was accepted is that there was none. The daily look needs this: before, a fix for an accepted entry would have passed unseen.
7. **`--rehearsal` passes entries on record that are assessed and that nobody accepted**, and nothing else.
8. **The conformance suite's reader looks at the executable itself**, unchanged. Three of its findings are what a position-independent executable is, and are let on by their exact words; every other one refuses the candidate, before the file is run.
9. **The record says itself that the newest release's version stays in it** (`keep`), until a newer release is out. The daily look asks about that version, by the file on `main`. A test holds the sentence and the list of versions; which release is the newest it cannot know.
10. **An entry on record that OSV does not return is refused**, accepted or not, in a rehearsal too. An answer that lacks what is known is no good news. When OSV is right, a reviewed change takes the entry off the record. What this cannot see: an entry that OSV leaves out and that is not on record; and a fix that is withdrawn, after which the line is that of the first day again.
11. **A newer version than the installed one stops a candidate wherever apt's table has it**, with whatever priority: also one that a pin keeps back, or that Ubuntu gives to a part of the hosts at first (phased). Then the job has to install it by its version, or wait.
12. **An emulator is refused.** The record's execution mode is native, bare or under a hypervisor that is named, by `systemd-detect-virt`.
13. **A candidate starts without what earlier builds left.** `target/x86_64-unknown-linux-gnu/release`, where the recipe builds the command, and `target/debug`, where its `--test` builds the command's tests, are removed before the recipe starts. Somebody who makes a candidate in a checkout of their own loses what was built there, and no more. A directory that is reached by a link is refused, and nothing is removed through it. The recipe does the same with the first of the two since pull request #138; this stays as a second safeguard, and nothing else removes `target/debug`.
14. **Every linked file of a package is on record, by one rule** (the coordinator's decision on R136-8). Each version of a package stands in one place, `c-library.json` or `gcc.json`. When Ubuntu publishes a new GCC package, no candidate is made until somebody has fetched that package from the archive, compared it with the signed index, read the digests of its four files out of it, and added them to `gcc.json` in a reviewed change; `a_new_version` in that file has the command. Never from a machine where it is installed: that is what the record is there to check. All four packages on record were read that way on 2026-12-31. The development host's `libc.a` had been recorded from the installed file before; its digest came out the same.

15. **GCC's source is a part of every release**, in the version of the package whose files were linked. `gcc.json` has the three files of each version, from the signed index, and a test holds it to the package's own source and version. The package is asked at the start, of the `libgcc.a` that `cc` names, and again of the linked files. Any other package than the one named at the start is refused, by its name as by its version: one that was replaced during the build, and another GCC's, which the link can take when `cc` is misled (MT-20).
16. **Git answers about this checkout, or there is no candidate.** It gets `PATH`, `HOME` and `LC_ALL` alone. The recipe gets no variable that begins with `GIT_`. Before the first question, the top level that Git names must be this checkout's own root, by the real paths of both.
    - `core.fileMode` is on for every call. With it off, as a checkout's configuration can have it, Git says nothing of a file whose execute bit is not the commit's, and comparing the bytes does not show it.
    - `core.excludesFile` is `/dev/null` for every call, so that a list in the builder's home hides no added file. That flag replaces one setting by a file that is always empty, and brings no new risk.
    - **Three lists inside the checkout still hide an added file:** `.git/info/exclude`, a `.gitignore` that names itself, and the commit's own `.gitignore`, which has `__pycache__`: the reviewer agent put bytecode there, and Python ran it. Git has no flag for any of them, short of asking for all ignored files, and among those is the build's own `target/`. It takes somebody who writes in the checkout already, and means to. A fresh clone, as in the release's workflow, has neither of the first two lists, and no such bytecode.
    - `candidate.py` starts Git only through `materials.py`'s one function, so all of this, `--no-replace-objects` and `core.fsmonitor` off hold for each of its calls. `sources.py` and `c_library.py` ask Git nothing.

## Exact test commands and observed results
All on the development host.

| Command | Observed |
| --- | --- |
| `candidate.py OUT SOURCES` at `474c58d` | status 0; the executable is `40118329…`, and every line of `SHA256SUMS` is `OK` |
| the blocks of the three pages on that candidate (`planted/gpt1/mt41/real.txt`, `words.txt`) | as in the three lines below on `115c70c` and `de67756`, and with the stand-ins for BusyBox 1.25 and toybox too: the right files are `OK` and the program gives 120, and another executable is `FAILED` three times and never ran |
| `candidate.py OUT SOURCES` at `115c70c` | status 0; the executable is `40118329…`, and every line of `SHA256SUMS` is `OK` |
| the blocks of the three pages on that candidate, as in the line on `de67756` below (`planted/gpt1/mt38/real.txt`) | the same, with a second `vertex: OK` in the release's text |
| `VERIFY.md`'s list and the whole of "Try it" on that candidate (`planted/gpt1/mt38/words.py`): with GNU's `sha256sum` in French and in Spanish; in BusyBox's shell at a terminal, with nothing but BusyBox on `PATH`; and, in `sh`, `bash` and `zsh`, pasted in a row with another executable in an archive that is on the list | five times `OK` and then 120, in both languages and with BusyBox. Of the other executable: `FAILED` three times, 1 as the last line, and it never ran |
| `orchestration/checks.sh` at `de67756` | exit 0; 19 of 19 checks pass, in a fresh clone, in 352 s, and the tree is clean after it. 491 of 491 conformance fixtures, and 17 of 17 with two errors |
| the release package's tests at `de67756` | 262 tests, OK, 270 s, as a part of the line above |
| `candidate.py OUT SOURCES` at `de67756` | status 0; the executable is `40118329…`, and every line of `SHA256SUMS` is `OK` |
| the blocks of `VERIFY.md`, `RELINK.md` and the release's text on that candidate, as they stand, pasted into an open `sh`, `bash` and `zsh` (`planted/gpt1/real.py`) | all as the pages say: three lines with `OK`; `vertex: OK`, and then 120; "Building it again" gives `40118329…`, and so does the first way of `RELINK.md` with the release's linker. With another archive in place of the right one, and without the manifest, each shell stays open, the status is 1 and nothing is unpacked. `cosign` and `gh` were not run: nothing is signed. The second way of `RELINK.md` and the building of glibc were run with stand-ins alone this time |
| `orchestration/checks.sh` at `db8183a`, before MT-30 to MT-34 and #146 | exit 0; 17 of 17 checks pass, in a fresh clone, in 303 s, and the tree is clean after it |
| the release package's tests at `db8183a` | 240 tests, OK, 241 s, as a part of the line above |
| `candidate.py OUT SOURCES` at `db8183a` | status 0; the executable is `40118329…`, and every line of `SHA256SUMS` is `OK` |
| `orchestration/checks.sh` at the commit that adds this revision of the file | in the report to the coordinator: a file cannot hold the result of its own commit |
| `sources.py OUT` at `8b9441a` | status 0, 17 s: seven files, of glibc 2.43-2ubuntu2.9 and gcc-15 15.2.0-16ubuntu1, all from Launchpad |
| `candidate.py OUT SOURCES` at `b63cced`, with those files | status 0. The executable is `40118329…`, that of the first part's candidates; every file is in `SHA256SUMS` with its digest; 491 of 491 conformance fixtures, with those of #135 |
| the same in a clone of `4eceae2` whose records are wrong on purpose for two files that the linker takes here: another digest for `crtendS.o`, and none for `libm.a` (`notes/wrong-record.sh`) | status 1, and no `OUT`. Both files are named, each with its package, the version and the reason |
| `materials.as_on_record` on the files of the four packages on record, as the archive serves them, unpacked as data (`notes/as_on_record.py`) | all pass. With one byte more, or as of another version, they are refused. So the release's own digests, of Ubuntu 24.04, have been seen to fit its packages; nothing was linked with them |
| the reviewer agent's sequence for MT-10 (`notes/mt10.sh`), in a scratch clone at `0e3fcb7`: a word of `compiler/lexer/scanner.rs` changed, the recipe run, the file put back with its time, `git diff HEAD` empty, `candidate.py` | status 0, and the executable is `9ee002c3a51381bd96768b71c5f7e23a61250b0d3c0d8bf15a1bdf6ab1512469`: it has the changed words, and the manifest names `0e3fcb7` |
| the same at `b7ef158`, and at `848f527` with the recipe of #138 | both times: the changed build gives `9ee002c3…` again; then `candidate.py` ends with 0, and the executable is `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, without the changed words |
| `sources.py OUT` at `3d2ea9f` | status 0: the four files of 2.43-2ubuntu2.9, from Launchpad |
| `c_library.py 2.39-0ubuntu8.14` at `7e45e9a`, as the three lines after it | status 1: the three entries, not accepted |
| the same with `--rehearsal` | status 0: the three entries, and "Not accepted: 3" |
| `c_library.py 2.39-0ubuntu8.12` | status 1: no record of that version |
| `c_library.py`, on this host | status 2: the record names no place to ask about 2.43-2ubuntu2.9 |
| the checks of `SHA256SUMS` in `VERIFY.md`, on the candidates of `ba0516e`, `8122362`, `702be13`, `b064397`, `7e45e9a`, `b7ef158`, `2184919`, `4eceae2`, `848f527`, `8b9441a` and `b63cced` | every line `OK`, the executable's among them |
| "Building it again" in `VERIFY.md`, as it stands, on the candidates of `7e45e9a`, `b7ef158` and, with the recipe of #138, `848f527` (`notes/building-again-7e45e9a.txt`, `relink/again-b7ef158.txt`, `relink/again-848f527.txt`) | the recipe ends with 0 and names `40118329…`, the released executable's |
| the ways of `RELINK.md`, as they stand, on the same three and on `8b9441a` (`relink/run2-7e45e9a.txt`, `relink/run3-b7ef158.txt`, `relink/run4-848f527.txt`, `relink/run5-8b9441a.txt`) | as under "Relinking, shown" |
| the commands and claims of `release-notes.md`, on the first nine of those and on `b63cced` (`vertex-evidence/VTX-036/notes/check_notes.py`) | all as the page says |

- **Tests first**, but for `c_library.py`: its first version was written before its tests. The planted defects are what checks them.
- **Planted defects on CW-14 and MT-25 to MT-29**, at `5ab3d52` and, for the texts, at `9d5fdbf`: 49, and 49 were noticed, in four lists that each began with an unchanged copy, which passed (`planted/final/mt25.py`). One passed at first: the record could leave out that `a_candidate_shows` belongs to what is copied. `9d5fdbf` holds it. The list takes the place of the 23 on CW-14 alone (`planted/final/cw14.py`, all noticed at `511fc81`), whose lines this change wrote again.
- **Planted defects on MT-41**, `listed` and the blocks of `VERIFY.md` and `RELINK.md` at `474c58d`, the rest at `a6d400c`, which has one test less: 101, and all were noticed, in three lists that each began with an unchanged copy, which passed (`planted/gpt1/mt41.py`). The 28 on `listed` ran with the development host's `sha256sum` and with GNU's. Among them are the old function, and the old function with an `OK` that has to be seen.
  - One was not noticed at first: a function that leaves its variables in the reader's shell. It has a test since `474c58d`.
- **Planted defects on MT-38 to MT-40**, at `f6c81f5`, and for `listed` at `115c70c`: 78, and all were noticed, in three lists that each began with an unchanged copy, which passed (`planted/gpt1/mt38.py`). 47 of them are the rows on the blocks of `VERIFY.md` and `RELINK.md` from the list below, on the text of today.
  - One of them is noticed with GNU's `sha256sum` alone, which the release's build host has, and not with the development host's: a tab and a blank before the name. GNU's takes that line for the file's, and the other refuses it by itself.
  - One more passed at first, a comparison that splits the line at any blank. Two cases were added for it.
- **Planted defects on R147-GPT-1, MT-35 to MT-37 and CW-19**, at `cff2d4c`, `c752284` and `de67756`, each at the last commit that changed what it is about: 119, and 116 were noticed, in six lists that each began with an unchanged copy, which passed (`planted/gpt1/gpt1.py`). Every `&&` at the end of a line was taken away by itself, in every block, and every check.
  - The three others change no result. A name is split from its digest at a blank, and none of the names here has one. `--strict` is left out, and there is one line to look at. `--ignore-missing` is put in, and with one file that is missing `sha256sum` fails all the same.
  - In the first runs 19 more passed. Most were an `&&` in the middle of a block, where a later command failed by itself; a test now holds that each command hangs on the one before it. The others: a doubled entry in a version that is not the last; a second run in the same directory; and a line of the list for `old/NAME`, which a looser comparison would take for the file's own.
  - Thirteen rows on `RELINK.md`'s first way were run on the real link too. That test sees the right case and a library that is not there, and noticed 3; the 10 others are noticed by `test_pages.py`, in the lists above.
- **Planted defects on MT-30 to MT-34**, at `47bb4ef` and, for what stands twice, at `debc911`: 41 new ones, and the 49 above again on the text of today. All 90 were noticed, in six lists that each began with an unchanged copy, which passed (`planted/final/mt30.py`). One passed at first: a refusal of neighbours alone. `debc911` has cases with something between. Among the 41 are a second version on record with a name less, for five names.
- **Planted defects of the round on MT-20, MT-22 and MT-24**, at `b396402`: 39, and 39 were noticed. They are four lists, and each began with an unchanged copy, which passed. Among the rows are the reviewer agent's six, and each name of the three entries taken from the record by itself. No test holds what `README.md` says is missing (MT-21). `planted/final/mt20.py` has the lists, with their logs beside it. Two earlier logs there end at the time limit of `capped`, 600 s; their rows were all run again.
- **Planted defects of the round before** (MT-14 to MT-18, Git's root, assessment and acceptance): 64, and a control with nothing planted, which passed. At `8b9441a` 62 were noticed. The other two showed gaps: nothing held which address `sources.py` asks for GCC's files, and nothing held that only the texts of what comes from packages lie beside the pack. Both have a test since `1f60a0e` and are noticed.
  - Sixteen rows of the older lists no longer applied, because this round changed their lines. They were put again on the new ones at `568c7fb`. One was not noticed: the manifest could lose the owner's acceptance. `b63cced` has a test for it.
  - `planted/final/mt14.py` and `again-568c7fb.py` are the lists, with their logs beside them. Two more on `core.fileMode`, at `a882faf`, were noticed. With them the count is 414, and 409 were noticed; the five others are the ones below.
- **Planted defects before this round:** 348 of one or a few lines each, and 343 were noticed. Three controls with nothing planted passed every test, as they must. Each counted as last run, at a commit since which its lines had not changed by `f62742e`: 79 at `df25710`; 8 on `sources.py` at `702be13`; 79 on `candidate.py` at `3d2ea9f`, and two controls; 33 on `c_library.py` at `b064397`; 113 on `materials.py`, `recipe.py`, `notes.py`, the pages and the record at `b7ef158`; 6 on the two build directories at `1cadb0e`; 30 on the digests of linked files and the third control at `9689a9d`, one of them at `0e92ba9`. `planted/final/count.py` counts all but those 30 from the logs, and `planted/final/apply.py` found that one row of the older ones no longer applies: the comparison of `libc.a` alone, whose place the new rule took. It is not counted.
  - Of the 30, one was not noticed at first: only the first version in a record was read. `0e92ba9` has a test for it.
  - 34 are in what MT-10 to MT-13 and SC-1 to SC-5 changed, the reviewer agent's four of MT-13 among them. One was not noticed at first: with the second build directory reached by a link, the first was removed before the refusal. `1cadb0e` holds that.
  - 5 were not noticed, and none can change a result. Four are the first handoff's: the tested file is a copy and not unpacked; the second link has another revision's profile; the archive's digest in the manifest, and the log, are not looked at once more at the end. The fifth reads the text of a release from the directory and not from the commit: since `3d2ea9f` the two are the same bytes, or there is no candidate. Only a change made and undone between two calls of git would show it.
  - In its first run, on `f5e1353`, the list for this part had nine that no test noticed. Eight got a test. The ninth was the one on the release's text, and led to the last finding in the table below. Later one row of that list turned out to be wrong: it was to let a source archive pass that has more files than the commit, and switched the whole comparison off. Restated, it was not noticed until `e2ef00a`, which has a test for it. Nothing is known that makes git write such an archive.
  - The program, the lists and the logs are in `vertex-evidence/VTX-036/planted/final/` and `planted/part2/`. One run was stopped after ten rows and begun again (`final/run1-stopped.log`).
- **One run without the limits:** at 17:14 on 2026-12-31 this session started `check_notes.py` on the candidate of `df25710` without `orchestration/capped`, against rule 6 of `CLAUDE.md`. It ran the built `vertex` and the small program that the page has it compile, and ended normally. It was repeated under `capped`, with the same result, and that is the run in the table.
- **On CI's runner:** the coordinator reports that the checks passed there on `12b1967` (pull request #147), with 229 release tests in 274 s, and the whole job in 8 min 12 s. This session has not seen that run. No candidate has been made there. The first part's checks passed there on `0aa4c69` and `e47567e`; the first handoff has the numbers, "Inventory by build host".

### Second computation
`GOVERNANCE.md` ("Review and merge") asks for one. A prober, a Claude agent, made it at `0e3fcb7`. Its report is `vertex-evidence/VTX-036/second-computation-0e3fcb7/report.md`, and what follows is that report's.

**What it had read before its checks:** `AGENTS.md`, `CLAUDE.md`, both skills, `VERIFY.md` and `RELINK.md`, `NOTICE`, the board's entry, parts of `GOVERNANCE.md` and of the specification, `capped` and `release-build.sh`. Of the changed files and the evidence folder it saw names only, and two commit subjects that name earlier findings. It opened `orchestration/release/` and `c-library.json` after the checks, `candidate.py` by grep, and the handoffs and the earlier evidence never.

It made one candidate, marked as not for a release, and agrees on all eight points, on one of them but for a wording:

| Point | By which means |
| --- | --- |
| `VERIFY.md` | All checksums OK. A stand-in for `gh` got 14 arguments, the commit among them; status 0. With a file left out: without the archive, `tar` has errors but the commands end with 0, as the page warned (since `ffc966f` they stop: R147-GPT-1); without the list they fail; without the manifest the last line is `1` and `gh` is not called; without either signature bundle, nothing that it could run notices |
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

**It is older than the rule on digests (decision 14), and than all that MT-14 to MT-34 changed. Of those there is no second computation.** The reason: they refuse, copy and compare, and give no result that the specification would let somebody compute another way. What is right is there given from outside, by Ubuntu's signed index. Of that, the reviewer agent read the 30 digests of linked files and the 4 of the packages again, by fetching the packages itself, and they are right (its verdict on `f62742e`). The six digests and sizes of GCC's source files, for both versions on record, have been computed a second time too: at `12b1967` the reviewer agent took the linked packages' source names and the archive's signed `Sources` lists, before it read the record, and all six agree. It is an agent of the same vendor.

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
- **For the owner:** whether CVE-2016-20013, CVE-2026-121757 and CVE-2026-145112 are each accepted for a release. Nothing here presumes it.
- **If the owner does not adopt signing**, these texts have to change before a release: in `VERIFY.md` the sections with `cosign` and `gh`, and "Check your download" in `release-notes.md`. They hold for a release that the workflow signed.
- **Licences:** settled as "Licences: what is shipped, and why" says, and adopted by nobody yet. What is left is fact and not law: the archive with Rust that `RELINK.md` names was not tried.
- An added file that a list inside the checkout hides is not seen: decision 16.
- Whether the executable of the runner's updated packages is the one that the reviewer agent linked, `38c3d2b9…`, is seen at the first rehearsal.
- When neither pocket gets anything for four days, there is no release until one does.
- When Ubuntu publishes another glibc, a release needs a new entry in `c-library.json`, by hand: its digests, and what is open. For another GCC package it needs one in `gcc.json`, with its source files: decisions 14 and 15. A candidate is refused until then. Nothing tells of a new GCC package before a candidate is tried: the daily look asks about the C library alone.
- What a candidate does not remove: the rest of `target/`, in which Cargo keeps what `rustc` said of itself (`.rustc_info.json`), and Cargo's home. The recipe's `--test`, run by hand, still takes the tests that earlier builds left in `target/debug`; the file it tests is the one it is given.
- `README.md` does not name the download yet: there is none. Its notice on the C library stands under "License" until then. Whoever adds the section on the download puts the notice there too.

## Review findings and resolution
The reviewer agent approved this part at `0e3fcb7`, with suggestions, MT-10 to MT-13, at `f62742e`, with MT-14 to MT-18, at `12b1967`, with MT-19 to MT-24, at `928603e`, with MT-25 to MT-29, at `db8183a`, with MT-30 to MT-34, at `8900c30`, with MT-35 to MT-37, at `1af5213`, with MT-38 to MT-40, and at `0787a60`, with MT-41. This head is not reviewed. The findings came from reviews of the first part at `e47567e` (R136), of the daily look (CW), and of this part at `702be13` without `c_library.py` and at `0e3fcb7` (MT), same-vendor agent reviews all, and from the second computation (SC). The reports are `reviewer-036package-e47567e-session.md`, `reviewer-036watch-e8cd8d1-session.md`, `reviewer-036watch-4b2a9f3-session.md`, `reviewer-036materials-702be13-session.md`, `reviewer-036materials-0e3fcb7-session.md`, `reviewer-036part2-f62742e-session.md`, `reviewer-036part2-12b1967.md`, `reviewer-036part2-928603e.md` and `reviewer-036part2-db8183a.md` in `vertex-evidence/coordinator/`, and the one named under "Second computation". Each finding that changed a program had its tests before the change. The two after SC-5 and R136-6 are the coordinator's, who read the code and the texts at `df25710`. The last one is this session's own.

| Finding | Resolution |
| --- | --- |
| R136-7: the limit of two days has less room than the handoff said | Fixed: four days. The comment and the first handoff have the numbers of spring 2026, which this session read in Ubuntu's snapshots again (`vertex-evidence/VTX-036/pockets/`). The message names a quiet pocket as a possible cause |
| R136-8: an old version passes when a pin holds a newer one back | Fixed: decision 11. What apt does not show is a package from somebody else's repository under the archive's own names, and an old one when the two pockets' lists do not have that package at all. Both are refused by the record since `9689a9d`: decision 14. Before it, the same tests got a candidate with status 0 from a foreign, an old and an unrecorded `libgcc.a` |
| R136-9: a program named by `core.fsmonitor` can hide a change from git | Fixed for every call of git in `candidate.py` and `materials.py` |
| R136-10: the search above the checkout; the member that holds 2.43's text | Tests that every directory above and the checkout itself are searched. The member is `COPYING.LESSERv2`; the text was the right one |
| CW-1: an answer of OSV's that lacks entries on record gave status 0 | Fixed: decision 10. An empty answer, an empty list, a part, a last page that is empty and one that is not named each have a case, with accepted entries and without, in a rehearsal and not |
| CW-7: the line of an entry that is not on record was the same with a fix and without, so on the day of the fix the owner would not have been told | Fixed at `b064397`: it names the versions with a fix, as the line of one on record does. A test goes through four days: the entry, a fix, a second one, none. The daily look knows three kinds of line by how they begin, and the program's header says so; so a name or a version of OSV's that is not one word is no answer |
| CW-14: once an entry was accepted, its assessment could change, and the acceptance went on counting | Fixed at `511fc81`: see "CVE-2016-20013, CVE-2026-121757 and CVE-2026-145112". The tests came first: another `about`, another `result`, both as they were, the field missing or no text. MT-25 and MT-27 go further. `c_library.py` and the manifest take it from one function in `materials.py` |
| MT-1: the release's text did not name `manifest.json` among the files to download, and `gh` does not compare an empty commit | Fixed: both texts name it, and without a commit `gh` is not asked and the last line is `1`. `test_pages.py` downloads the files that the release's text names and runs the commands on them |
| MT-2: "Building it again" stopped, for want of a Git repository | Fixed: it has the commands, Git's line among them. They are in that test too, and were run by hand on the real candidate |
| MT-3: a misspelt name on the record switched its check off | Fixed: a name that this version's `libc.a` does not have is refused, unless the entry says so in `not_in_libc_a`, as for `crypt`; and what it says there must be so |
| MT-4: the archive did not say where the release is | Fixed: `NOTICE` and `RELINK.md` have the address |
| MT-5: the way by `,ccs=` can be decided by the link | Fixed: `fopen`, `fopen64`, `freopen` and `freopen64` are on record, and `setmntent`, which the report does not have. See the section on the three entries |
| MT-6: what `RELINK.md` says was tried, and `libm.a` after a `make install` | Fixed. That the link stops for the two archives, and goes on once they are in the pack's `usr/lib64`, was tried here with this host's own |
| MT-7: the archive was unpacked before the signature was checked | Fixed: the signature comes first, and the test looks at the order |
| MT-8: nothing in a candidate says that the release workflow did not make it | **Declined** by the coordinator: the workflow publishes only what its own run has built, `candidate.py`'s text says that a candidate from somebody's own machine never leaves it, and its signatures would be missing |
| MT-9: no test noticed a text read from the directory, or a wrong command in the pages | The first is closed by `3d2ea9f`: the directory's bytes are the commit's, or there is no candidate. For the second there are `test_pages.py`, on stand-ins, and the first way of `RELINK.md` on this host's real link, in `test_materials.py`. Its second way runs there up to the build, which is asked only which `libc.a` it takes; the whole was run by hand on 31 December 2026 |
| The coordinator, by a measurement of the verification engineer's (`vertex-evidence/verification/stack/`): the release's text named very deep recursion alone as what uses up a stack | It says that the longer a function is, the fewer calls deep it can go, and what sets the size of the stack; no number, since section 5.4 leaves it open. Tried on a candidate's `vertex` with two functions, two depths and two sizes (`notes/check_stack.sh`): only the long one, deep, ended by the signal, and not with the larger stack |
| MT-10: a candidate can hold code that its commit does not have, when a source file was changed, built, and put back with its old time | Fixed: decision 13. Seen here first, with the reviewer agent's sequence: both digests are in the table of commands. The tests hold that nothing of an earlier build is there at each start of the recipe, its `--test` among them. The recipe has its own fix since pull request #138. The first handoff's statement was too strong, and says so now |
| MT-11: git shows another commit in the place of this one, when `git replace` told it to | Fixed for every call of git in these programs. The test has a checkout with another licence, which git calls clean |
| MT-12: a member's name passed among the functions, and a function's among the members, where the linker knows nothing of it; `fopen` has more names | Fixed. Of the more names, `_IO_fopen` and `_IO_fopen64` are the report's, and `__new_fopen` and `__fopen_internal` were found beside them, in the same member |
| MT-13: no test held who must have signed | Every word of the two commands is held now, as the page has them. That they are also `release.yml`'s is still to be tested: "Next" |
| MT-14: the pack holds GCC's four files unlinked, no page says where their source is, the pack has no notice inside, and no mark asked about it | Fixed: GCC's complete source in the linked version is a file of the release, and the notices and texts are in the pack and beside it. "Licences: what is shipped, and why", and decision 15 |
| MT-15: with `GIT_DIR` of another repository a candidate names that one's commit; with `GIT_WORK_TREE` an added file is not seen; `HOME`'s excludes file hides one | Fixed: decision 16. Tests with both variables, and with an excludes file in `HOME` by its usual name and by `core.excludesFile` |
| MT-16: three defects that no test noticed | Each has a test: a file with the digest of another file of its package; a directory that `emptied` cannot remove; the second way of `RELINK.md` without `--sysroot`, and with a wrong one. All are noticed when planted |
| MT-17: a `cp` that fails did not stop the first way of `RELINK.md` | Fixed: `&&` between the commands of both blocks. A test runs each block with a library that is not there |
| MT-18: this file did not say that the second computation is older than the rule on digests | It says so, with the reason why there is no newer one: "Second computation" |
| The same verdict: what has to change if the owner does not adopt signing | "Known limitations" |
| MT-19, on the workflow's pull request | The coordinator's: a sentence in that pull request's text |
| MT-20: with two GCC packages on record, and a `cc` that names the one and links the other, a candidate had the wrong GCC's source | Fixed: decision 15. The test came first, and the code before it ended with 0 |
| MT-21: `README.md` called things missing that this merge brings | Fixed. Signing, the daily look and the workflow stay on its list. What it says of licences and signing is what the board's acceptance says |
| MT-22: `--trace-symbol=NAME` prints a line of `<internal>`, and the record did not say that this is the question itself | Fixed: a sentence beside the command in `c-library.json` |
| MT-23: two sentences of this file said too much | Corrected: the rule under "Licences: what is shipped, and why", and the lists in decision 16 |
| MT-24: six defects that no test noticed | Each has a test. `RELINK.md`'s commands now run on a pack as another machine would make it: the plugin and the two archives that `libm.a` names have paths that are not there. The two records have an address each in a test of `sources.py`. The names of the three entries are held one by one |
| MT-25: an acceptance stayed when `a_candidate_shows` changed, which the release's text shows first | Fixed: the whole assessment counts, and `fixed_by_glibc` with it. The tests came first. One of them makes two whole candidates, and between them only that field changes |
| MT-26: `README.md`'s list lacked two tasks that the release waits for | They are on it, "until the task board has both as done", so that it stays true when they are merged |
| MT-27: `words` could be a blank or "no" | The entry's own name has to stand in them, whole, and the day is a field of its own |
| MT-28: nothing ties an acceptance to a release, and the text said "for this release" | The text and `VERIFY.md` say what holds. `RELEASING.md` gets a sentence in the workflow's part: the owner sees in the run's record what an earlier acceptance carries on |
| MT-29: four defects that no test noticed | `about` and `result` changed for each other, and another case or a space more, have tests. So have both sentences |
| MT-30: `VERIFY.md` said that an acceptance counts for what the record says, and three things are compared | It names the three, and so does `c_library.py` |
| MT-31: with a line end in `words`, one acceptance printed as two | Words with any character that does not print do not count, and the line says so. That takes in tabs, other control characters and the signs that turn the direction of a text |
| MT-32: a key or an entry that stands twice in the record was not noticed, and the last one counted | Refused where the records are read, in one place, for both of them |
| MT-33: the names were held for the first version on record alone | For every version that has entries. An entry that the test does not know fails it, until it has a line of its own |
| MT-34: five defects that no test noticed | All five have a test. The one on `README.md`'s list takes the two tasks from the release task's own words, and asks for nothing once the board has both as done. The comment on MT-2 is over its own test again |
| MT-35: a version that stands twice was not refused. `as_on_record()` took the last of the two, and all else the first | Refused where the records are read, in both files: by the version, and by the package with its version. The tests came first |
| MT-36: a line end in `about` or `result` split a line of the release's text, and `<br>` in `words` passed | Refused where the records are read, in every field that is printed anywhere, and in `words`: see "CVE-2016-20013, CVE-2026-121757 and CVE-2026-145112". Any `<` is refused, and not `<br>` alone: another tag can end a line too |
| CW-19, from the review of the daily look: with an acceptance that does not count, four texts of an entry are printed, and not two | The rule has all four. A test takes each of them through the gate and a rehearsal, with such an acceptance in place |
| MT-37: four defects that no test noticed | Each has a test, in `test_records.py`: an entry that stands twice in a later version, and a doubled key for each function that reads a record, `gcc.json` among them |
| R147-GPT-1, ChatGPT's, P2: `VERIFY.md` unpacked the archive after its check had failed, and passed over a file that was missing | Fixed for every block that unpacks, builds from or runs a file of the release: see "Where the pages' commands stop" |
| MT-38: in the release's text, "Try it" did not say where to stop, and the second block ran `./vertex` without a look | Fixed: both blocks look first, and the page says it. The reason is under "Where the pages' commands stop". A test pastes all the blocks in a row |
| MT-39: `listed` took a line with one blank and another sign before the name | It takes the form of `candidate.py` alone. Tests for that line, and for three more that GNU's `sha256sum` takes for the file's own |
| MT-40: in French or Spanish `sha256sum` does not say `OK`, and BusyBox's does not know `--check` | `LC_ALL=C` in each place, and `-c`. The one place that needs a long option says what to do with BusyBox. The tests have a stand-in for each of the two |
| MT-41: two programs' `sha256sum -c` ends with 0 without having looked | The shell compares the digests itself, on all three pages. This takes the place of MT-40's `LC_ALL=C` and `-c` there; only `RELINK.md`'s look at the whole list still has the first |
| ChatGPT, in the same review: the uncertainty on CP949 stays explicit, and weaker evidence on what is reached means another assessment | Both are in `c-library.json`, and a test holds them |
| The coordinator: the release waits for VTX-049 too | On 2027-01-01 the owner said that v0.1 takes RFC-0006's change and waits for it (pull request #149, comments 8294479732 and 8294834242, as the coordinator reports them; this session did not read them). It is the third task in the board's acceptance of VTX-036 and in `README.md`, and the test that holds both has all three names |
| R143-GPT-3, ChatGPT's finding on pull request #143, which the coordinator had applied here too: with `core.worktree` set, in a worktree's own configuration or in the shared one, Git answers about another checkout, and no variable is set | Fixed: decision 16. Two tests with a real linked worktree inside another checkout, one for each configuration, and one with a checkout whose name ends in a line break |
| The coordinator, on the same hardening: does `candidate.py` hold `core.fileMode` too | It did not. Fixed: decision 16. The test came first, and the code before it made a candidate from a checkout in which `LICENSE` had the execute bit |
| ChatGPT's decision on the three entries | Done: "CVE-2016-20013, CVE-2026-121757 and CVE-2026-145112" |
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
- The release workflow's branch has a test that `VERIFY.md` and `release.yml` have the same commands. It was written for the old block, so both change when that branch takes this head.
- The release waits for VTX-055, VTX-060 and the implementing step of VTX-049.
- The rehearsal on GitHub's runner, which the owner starts.
- The owner's: CVE-2016-20013, CVE-2026-121757 and CVE-2026-145112, each by its name; the repository's settings; and the release itself.
- **ADR-0015's three adoption answers are not adopted, and no text here reads as if they were.** The rule for the C library (question 2) and signing (the rest of question 6) stay with the owner by name: they are asked as one packet together with the release workflow, and each is answered by itself. Licence handling has no question of its own: the owner adopts it, or not, by approving that workflow's pull request and authorising the release.

## Owner approval if applicable
None is asked for by this part.
