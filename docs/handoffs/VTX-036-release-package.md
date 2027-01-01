# Engineering handoff: VTX-036, the release package

Task ID: VTX-036
Primary: Claude (a session in the implementer's role)
Reviewer: a Claude reviewer agent, a same-vendor agent review; then a formal review on GitHub by `GOVERNANCE.md`, "Review and merge". The reviewer agent asked for changes at `0aa4c69`, and its findings are below. The formal review has not been made yet.
Branch: `feat/VTX-036-release-package`, pull request #136
Base SHA: `5d0b809404036f17f02027c7f182733c9cb7a455`, merged in by the commit that adds this revision of the file
Head SHA: the commit that adds this revision of the file, named in the report to the coordinator. The code is that of `cf6aa89`; one sentence of `docs/release/NOTICE` has changed since ("Second computation").
Status: first milestone. The component check and the command that makes a candidate are done and tested. Nothing was published, signed or uploaded, and no repository setting was changed. The task is not done: see "Next".

## Scope and acceptance criteria
This is a part of the task: the parts that publish and sign nothing. The board object holds the full acceptance.

| The acceptance asks | Here |
| --- | --- |
| The executable that is published is the one conformance exercised, shown by its SHA-256 | `candidate.py` runs conformance on the file unpacked from the finished archive, and refuses unless that file, the one in the archive, the manifest and the conformance log have one SHA-256 |
| The licence texts and notices of each component | `docs/release/NOTICE`, `docs/release/licenses/`, `docs/release/components.json`; a linked file that is of no listed component stops the candidate |
| Each release names its C library's exact version | `manifest.json` and, inside the archive, `components.txt`: package, version, source package, `libc.a`'s SHA-256 |
| The sources of the C library, relink instructions, how to verify, the record of the C library | not yet: "Next" |
| The release workflow with signature and attestation, and the daily look | not on this branch. Each comes in a pull request of its own that the owner approves |

## Specification and ADR references
- ADR-0015, condition 2 (one recipe) and condition 5 (the C library named and watched), and "The answers" of 2026-12-22.
- RFC-0004, "Tiers of targets and their evidence". Nothing here calls Linux x86-64 supported. A release's text says "Tier 1 (provisional)" and quotes its record; that text comes with the next part.
- LGPL 2.1, section 6. **No legal clearance is claimed.** What this file had marked for the owner or a lawyer has been decided since: "Known limitations and outstanding questions".

## Implementation and files changed
| File | What |
| --- | --- |
| `docs/release/components.json` | 15 components; for each its licence, the files it gives the linker, and each text with its source and SHA-256 |
| `docs/release/licenses/`, `docs/release/NOTICE` | 21 texts, byte for byte as their sources have them, and the notice for the archive |
| `orchestration/release/components.py` | the check of the linker's list against `components.json`; also a command of its own |
| `orchestration/release/candidate.py` | `python3 -I orchestration/release/candidate.py OUT` makes a candidate, or refuses |
| `orchestration/release/recipe.py`, `packages.py` | what the release recipe says; what dpkg and apt say |
| `orchestration/release/test_*.py`, `stand_ins.py` | 66 tests |
| `orchestration/checks.sh`, `.github/workflows/ci.yml` | one step each: "test of the release package" |

A candidate is a directory with `vertex-v0.1.0-x86_64-linux.tar.gz`, `manifest.json`, `conformance.log` and `SHA256SUMS`. Exit status: 0 made; 1 refused, with the reason, and nothing was put there; 64 usage. When nobody reads its last lines the status is 120, and the directory is there, whole.

## Inventory by build host
| | The development host | CI's runner, `ubuntu-24.04`, as it is | The runner, once its packages are updated |
| --- | --- | --- | --- |
| Seen in | a candidate made at `c08f057`, and this branch's tests | CI's log of `e47567e`, 2026-12-31 (run 53048036331): 40 files of 15 components, all on the list. `0aa4c69` gave the same (run 53043115845) | Ubuntu's signed index and the two packages, on 2026-12-31. Nothing was linked with them |
| C library's package | `libc6-dev` 2.43-2ubuntu2.9 | `libc6-dev` 2.39-0ubuntu8.12 | `libc6-dev` 2.39-0ubuntu8.14 |
| SHA-256 of `libc.a` | `e40497ee886d5e52b0cc95c460563dd69ee869abe6148917847bda79320de271` | `7f94d4d055e5a9f95328bcf9dc38ae42ee77bec6bb8284980f738860afef3b8f` | `3f9afadbae3a820a7d2d91295daffdaff8d6c812eb681debd0b7f51ed7db2ca9` |
| Files from it | `rcrt1.o`, `crti.o`, `crtn.o`, `libc.a`; opened, and nothing taken: `libm.a`, `libm-2.43.a`, `libmvec.a`, `libpthread.a`, `libdl.a`, `librt.a`, `libutil.a` | the same, by the preparation of 2026-12-23, with `libm-2.39.a` | not seen |
| GCC's files | GCC 15.2.0: `crtbeginS.o`, `crtendS.o`, `libgcc.a`, `libgcc_eh.a` | GCC 13.3.0-6ubuntu2~24.04.1, the same four | GCC 13.3.0-6ubuntu2~24.04.2 |
| The executable | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, 1,893,816 bytes | `644ec33f08150778052729dd00963805a8929cc85caf74eef29c957e8ff841a8`, 1,836,152 bytes | not known. The first run after an update prints it |

- **The runner's C library is behind.** Ubuntu's fixed version for 24.04 is 2.39-0ubuntu8.14, published on 2026-12-23 (USN-9923-1), in `noble-updates` and `noble-security`. It fixes CVE-2026-146837, CVE-2026-146838 and CVE-2026-148716, the three that 2.43-2ubuntu2.9 fixes. The preparation's 8.13 is out of date too. Checked on 2026-12-31 against the notice, and against the archive's index, whose signature was verified.
- **A candidate on the runner as it is: this file said at `0aa4c69` that it would be refused, and that was wrong.** It was an inference that nobody had tried. Without lists, or with old ones, apt names the installed version as the one it would install, and the code of `0aa4c69` passed that. It is refused now in each case: without lists, with lists older than the limit of decision 7, and with fresh ones, which offer 2.39-0ubuntu8.14. The runner's image has old lists: on `e47567e` the tests printed that its list of `noble-updates` is of 2026-11-29. So `0aa4c69` would have passed 8.12 there, by that list.
- The release job has to run `apt-get update --error-on=any` and install the current packages first. Without that option the command gives status 0 when a mirror cannot be reached.
- **The digest alone does not name the C library.** 2.43-2ubuntu2.8 and 2.43-2ubuntu2.9 give the same executable. So the version is read from the package, and the archive that the linker opened must name that version in its own banner.
- Three entries for 2.39-0ubuntu8.14 have no fix (OSV, asked on 2026-12-31): CVE-2016-20013, CVE-2026-121757, CVE-2026-145112. A release with them waits for the owner's acceptance of each, by its name. What this project's own assessment of each is, is another thing: the second part's handoff has it.

## Decisions (accepted vs proposed)
All are proposed; none changes an accepted decision.
1. **The linker's own list of opened files, not its trace.** `ld.lld --dependency-file` names every file that was opened. `--trace` names only archives from which a member was taken, and a crate can have been inlined into another one without that.
2. **The list comes from a second link.** The published file is the recipe's own, built once and unchanged. The second link must give the same SHA-256, and is thrown away.
3. **Conformance runs on the file unpacked from the archive**, and the archive is read again afterwards.
4. **The Rust archives are pinned by SHA-256.** Another toolchain needs another list, with its licences read again.
5. **glibc's `LICENSES` and `COPYING.LIB` are chosen by version.** 2.39's and 2.43's differ, `COPYING.LIB` only in an address and a sample signature. A C library of another version stops the candidate until its text is added.
6. **A component on the list that gave the link no file stops it too**, so that the list stays exact.
7. **The packages must be the ones a repository offers now**, unchanged as dpkg installed them. "Now" is by the date that Ubuntu's archive signed into the lists of `noble-updates` and `noble-security`: each must be there, and at most four days from the host's clock. At this pull request's head it was two; the second part made it four (R136-7).
   - The list of `noble` itself is not asked: its date is that of the release, for good.
   - A pocket in which nothing is published keeps an old date though it was fetched just now. By Ubuntu's snapshots `noble-updates` stood still for 74 hours from 30 April 2026, 19:25 UTC, and `noble-security` for 69 from 1 May, 0:59. In 56 weekends, which the reviewer agent looked at twice each, that was the only time over 48 hours. This file said "never more than 22 hours", from 33 days around two Christmases; that was too small a sample, and it misled. When a pocket is quiet for longer than the limit, the candidate is refused although nothing is wrong, and there is none until something is published. The message names that cause. There is no switch to pass over it.
   - A mirror that is behind, or that keeps giving an old list, is seen by the same date.
8. **No Cargo configuration and no toolchain file outside the commit may steer the build.** The recipe already lets no variable through that could (its own tests hold that). A Cargo configuration in `CARGO_HOME`, or one or a toolchain file in a directory above the checkout, stops the candidate. It is refused and not worked around, because Cargo has no switch to leave the directories above out.
   - This decision began "Nothing outside the commit may steer the build". **That was too strong.** What an earlier build had left in `target/` could do it: Cargo goes by the files' times, and the recipe had it forget `vertex-cli` alone (issue #137; closed in the recipe by pull request #138). At this part's head a candidate could so hold code that its commit does not have. The second part closes it for a candidate: MT-10 in `VTX-036-release-materials.md`, which also says why none of the digests in either file is touched by it.
9. **For crates offered under several licences, the MIT text goes with the archive.** Rust's own `COPYRIGHT-library.html` (1.5 MB) does not: it leaves out four crates that are linked here. `NOTICE` has what it says of the library's in-tree files.

## Exact test commands and observed results
All on the development host.

| Command | Observed |
| --- | --- |
| `orchestration/checks.sh` at `cf6aa89` | exit 0; 16 of 16 checks pass, and the tree is clean after it |
| `orchestration/capped python3 -I -B -m unittest discover -s orchestration/release` at `cf6aa89` | 66 tests, OK, in 46.5 s, as a part of the line above; the real link: 40 files of 15 components, all on the list |
| `python3 -I orchestration/release/candidate.py OUT` at `cf6aa89` | status 0; 440 of 440 conformance fixtures and 16 of 16 with two errors passed on `4011832975287717…` from the archive |
| the 66 tests again, with `main` at `5d0b809` merged in and `NOTICE` corrected | OK, in 60.4 s |
| the same at `1ed5cfb`, with `APT_CONFIG` naming an empty directory for apt's lists | status 1: "no repository that apt knows offers …", and no `OUT` |
| the same, with this host's lists and an older one of the security pocket | status 1: "apt's list of … is of …, more than 2 days from now" |
| the same, with `[profile.release] opt-level = 1` in `CARGO_HOME`'s `config.toml` | status 1: "it can steer the build, and is no part of the commit" |
| the same, with `RUSTFLAGS` and `CARGO_PROFILE_RELEASE_OPT_LEVEL` set | status 0, and the usual executable, `4011832975287717…` |

- **Tests first.** The tests of the component check and of the candidate were run before the code and failed for want of it. The real link then failed one test: rustc removes its own objects after the link. The case was added before the rule was changed.
- **Planted defects:** 143, one at a time, in a copy, with the tests that need neither the real build nor the host's packages: the 43 of review R136, the 72 of this change's first head, and 28 in what the review's findings changed. An unchanged copy passes.
  - At `1ed5cfb`, 133 were noticed. Ten were not. Six of those showed gaps in the tests, five of them in the new check of apt's lists, where three older cases had come to be refused for another reason than theirs. Each has a case in `cf6aa89` and is noticed there.
  - Four of the 43 remain, and none can change a result. The file that is tested is copied from the one built, and not unpacked: the archive is read again at the end, and must hold the same bytes. The second link may have another profile: it is the same recipe, whose profile was looked at. The digest in the log is compared a second time through the manifest, which has it from that log. The archive's own digest is compared with the manifest's in the last look and nowhere before it: that row makes no difference only because nobody else writes in that directory meanwhile.
  - The list and the logs are in `vertex-evidence/VTX-036/planted/r136/`.
- **On CI's runner:** all checks passed on `0aa4c69` (run 53043115845, 51 tests of the release package) and on `e47567e` (run 53048036331, 66 tests). A candidate has never been made there.

### Second computation
`GOVERNANCE.md` ("Review and merge") asks for one, by an agent that has not read the implementation. This file recorded none, and ChatGPT's review noticed it. It was made on `e47567e`, by a Claude prober agent that worked from the contract alone. It had seen the names of the files in `orchestration/release/`, and not what is in them or in this handoff. It ran `candidate.py` once as a black box and compared what came out with programs of its own.

| Point | Result |
| --- | --- |
| The candidate's files, and `SHA256SUMS` | agree: the 4 files, and all 4 digests |
| The archive: one directory, no links or unsafe paths, modes, owner, nothing of the host | agree: 23 files |
| The executable against its own build by the release recipe | agree, byte for byte: `4011832975287717…`, 1,893,816 bytes |
| The fields of the manifest, found by another way | agree. Its script passes over `schema` and the C library's banner; the reviewer agent compared the banner, and it agrees |
| The conformance numbers against the log and its own count of the fixtures | agree: 440, and 16 with two errors |
| The components against a link map of its own, made by a link with the same bytes | **disagree**: `compiler_builtins` and `cfg-if` are on the list, and the link takes nothing from them. `libc` it called a borderline case: nothing from its archive, only types and inline items that were compiled into Rust's library |
| The 19 licence texts in the archive against their sources | agree, byte for byte |

- **The disagreement was right about `NOTICE`, and that is corrected.** It said that the executable holds code of every component named. The list is of the files that the linker opened (decision 1), as `components.txt` says, and it stays so: it may name one too many, and not one too few. The coordinator looked all three up in the link map, and so did the reviewer agent in one of its own: nothing comes from their archives.
- **Not changed.** `NOTICE` names glibc's texts of both versions and says that the library's version decides, so the archive has one pair. The Crossbeam line is Rust's own notice for its library, and is given as that. `library/backtrace` has its copyright line in `NOTICE`, and the MIT text is there as Rust's. The path in `conformance.log` is under "Correctness/security review notes".
- Its checks saw all 21 damaged copies of the candidate, and reported nothing new on one that was only packed again.
- It did not check: another source path or machine; GCC's texts against the distribution's source package (they were compared with the project's own); the signature of glibc's source; anything of the law.
- Scripts, expectations and output: `vertex-evidence/VTX-036/second-computation-e47567e/`.

## Skipped tests and why
None are skipped. Not covered: a host without dpkg and apt, where the check fails and says so; a toolchain other than 1.100.1; what happens when the command is killed: `OUT` is not there then, and a hidden directory beside it may stay.

## Correctness/security review notes
- `candidate.py` uses no network and no token. It starts git, the recipe, `run.py`, rustc, dpkg and apt's cache; what was built runs through `orchestration/capped`.
- The recipe takes `cc` from `PATH`. The second link uses that to put a wrapper before it, which adds one option and refuses a second link in the same build. The first build does not see the wrapper.
- What the build takes at its word: the programs of the toolchain, `rustc` and the linker, by their version. Only the toolchain's libraries that are linked are compared by SHA-256. And `cc` with GCC's own files, by its package.
- `dpkg --verify` compares MD5 sums from the host's own database. It finds a stale or replaced file, and not somebody who changes both.
- `conformance.log` has the build host's paths. That is harmless on a runner; a candidate made on a person's machine is not for publishing.

## Known limitations and outstanding questions
- **Five questions on licences stood here, marked for the owner or a lawyer.** The coordinator decided them, each in the stricter reading. As it reports, the owner told it on 2026-12-31 to bring no questions on GCC and on licensing, and to settle them. `VTX-036-release-materials.md`, "Licences: what is shipped, and why", has the reasons, the sentences of the licences, and how the owner adopts them or not. In short:
  - *Is the notice prominent enough for LGPL 2.1, section 6:* it stands near the top of the release's text, in the archive's `NOTICE` and in `README.md`.
  - *Is Rust 1.100.1 among what that section excepts:* not relied on. The link's inputs can be linked again with a C toolchain alone.
  - *Does the Runtime Library Exception cover this link:* relied on for the executable as a whole. GCC's complete source is in the release in any case.
  - *What holds after a release is withdrawn:* the files are offered for as long as the executable is, in the same release. If it is withdrawn, all of it goes, the executable first.
  - *The terms of the parser that Bison adds to `plural.o`:* read. Bison's exception allows terms of one's own for a work that is no parser generator. `NOTICE` has it in full.
- The licence headers of the `libgcc.a` members were read in GCC 13.3.0's source, for the members that either host takes. In 15.2.0 only the three licence texts were compared; they are the same.
- At this part's head the archive has no VERIFY.md and no RELINK.md, and a candidate has neither glibc's sources nor the link's inputs. **So a candidate of this part alone lacks what LGPL 2.1, section 6, asks for, and is not for publishing.** The second part adds them.
- `README.md` does not name the download yet.

## Review findings and resolution
Review R136, a same-vendor agent review of `0aa4c69`: changes requested. All six findings are taken. Its report is `vertex-evidence/coordinator/reviewer-036package-0aa4c69-session.md`.

| Finding | Resolution |
| --- | --- |
| R136-1 (blocks): without apt's lists, or with old ones, an old C library passed, and this file said that it would not | Fixed: decision 7. Refused when no repository offers the version, and when either pocket's list is missing or too old by the archive's signed date. This file's sentence is corrected under "Inventory by build host" |
| R136-2: a Cargo configuration outside the checkout changed the executable | Fixed for the class: decision 8. The configuration in `CARGO_HOME`, and configurations and toolchain files in every directory above the checkout. The variables were held already; that was tried again |
| R136-3: the texts packed were read again after the check | Fixed. The bytes that were checked are packed. `LICENSE` and `NOTICE` come from the commit. A file that git is told not to look at stops the candidate |
| R136-4: glibc's `COPYING.LIB` was 2.39's for every version | Fixed: decision 5. Both files are from the source archives, by the digests in Ubuntu's index |
| R136-5: two sentences on `OUT` | Corrected in `candidate.py`, and above |
| R136-6: defects that the tests did not notice | The five that matter have tests. Of the 43, 39 are noticed now, and four cannot change a result: "Planted defects" |

The same reviewer approved `e47567e` (R136-7 to R136-10: they are taken in the second part, on `feat/VTX-036-release-materials`, and `VTX-036-release-materials.md` has what became of each; the report is `vertex-evidence/coordinator/reviewer-036package-e47567e-session.md`) and `afb3085` (R136-11 to R136-13, all on "Second computation", which said more than the evidence). Those three are corrected in this revision of the file: the two components and `libc` are told apart, the manifest's two fields are named, and the prober's report lies beside its scripts.

## Next ready tasks and blockers
- Next on this task: `docs/release/VERIFY.md`, `RELINK.md` and `c-library.json`; `orchestration/release/c_library.py`, which asks OSV about the installed C library; the release's text; glibc's sources, Vertex's source and the link's inputs as files of the candidate.
- The release workflow and its gate are in work in another session, on branches of their own.
- The owner's: the rule for the C library and signing, two of the answers that ADR-0015 leaves to be adopted, put to the owner by name in one packet with the release workflow and each answered by itself; licence handling, the third, which the owner adopts, or not, by approving that workflow's pull request and authorising the release; the settings of the repository; CVE-2016-20013, CVE-2026-121757 and CVE-2026-145112, each by its name; and the release itself.

## Owner approval if applicable
None is asked for by this part.
