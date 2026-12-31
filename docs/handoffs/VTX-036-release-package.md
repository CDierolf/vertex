# Engineering handoff: VTX-036, the release package

Task ID: VTX-036
Primary: Claude (a session in the implementer's role)
Reviewer: a Claude reviewer agent, a same-vendor agent review; then a formal review on GitHub by `GOVERNANCE.md`, "Review and merge". Neither has seen this head.
Branch: `feat/VTX-036-release-package`, local when this was written
Base SHA: `6e41ce0758bf1cd7e9086f4485709e596637ecc3`, merged in by `c68ab07`
Head SHA: the commit that adds this revision of the file, named in the report to the coordinator. The code is that of `6fe72f2`.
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
- LGPL 2.1, section 6. **No legal clearance is claimed.** What needs the owner or a lawyer is marked **[OWNER/LAWYER]** below.

## Implementation and files changed
| File | What |
| --- | --- |
| `docs/release/components.json` | 15 components; for each its licence, the files it gives the linker, and each text with its source and SHA-256 |
| `docs/release/licenses/`, `docs/release/NOTICE` | 20 texts, byte for byte as their sources have them, and the notice for the archive |
| `orchestration/release/components.py` | the check of the linker's list against `components.json`; also a command of its own |
| `orchestration/release/candidate.py` | `python3 -I orchestration/release/candidate.py OUT` makes a candidate, or refuses |
| `orchestration/release/recipe.py`, `packages.py` | what the release recipe says; what dpkg and apt say |
| `orchestration/release/test_*.py`, `stand_ins.py` | 51 tests |
| `orchestration/checks.sh`, `.github/workflows/ci.yml` | one step each: "test of the release package" |

A candidate is a directory with `vertex-v0.1.0-x86_64-linux.tar.gz`, `manifest.json`, `conformance.log` and `SHA256SUMS`. Exit status: 0 made; 1 refused, with the reason, and the directory is not there; 64 usage.

## Inventory by build host
| | The development host | CI's runner, `ubuntu-24.04`, as its last run had it | The runner, once its packages are updated |
| --- | --- | --- | --- |
| Seen in | a candidate made at `c08f057`, and this branch's tests | CI's logs of 2026-12-23; the coordinator reports the same C library for the last run | Ubuntu's signed index and the two packages, on 2026-12-31. Nothing was linked with them |
| C library's package | `libc6-dev` 2.43-2ubuntu2.9 | `libc6-dev` 2.39-0ubuntu8.12 | `libc6-dev` 2.39-0ubuntu8.14 |
| SHA-256 of `libc.a` | `e40497ee886d5e52b0cc95c460563dd69ee869abe6148917847bda79320de271` | `7f94d4d055e5a9f95328bcf9dc38ae42ee77bec6bb8284980f738860afef3b8f` | `3f9afadbae3a820a7d2d91295daffdaff8d6c812eb681debd0b7f51ed7db2ca9` |
| Files from it | `rcrt1.o`, `crti.o`, `crtn.o`, `libc.a`; opened, and nothing taken: `libm.a`, `libm-2.43.a`, `libmvec.a`, `libpthread.a`, `libdl.a`, `librt.a`, `libutil.a` | the same, by the preparation of 2026-12-23, with `libm-2.39.a` | not seen |
| GCC's files | GCC 15.2.0: `crtbeginS.o`, `crtendS.o`, `libgcc.a`, `libgcc_eh.a` | GCC 13.3.0-6ubuntu2~24.04.1, the same four | GCC 13.3.0-6ubuntu2~24.04.2 |
| The executable | `4011832975287717d0622b8466565e200a72170069cce1f1c83e897e6490c622`, 1,893,816 bytes | `644ec33f08150778052729dd00963805a8929cc85caf74eef29c957e8ff841a8`, 1,836,152 bytes | not known. The first run after an update prints it |

- **The runner's C library is behind.** Ubuntu's fixed version for 24.04 is 2.39-0ubuntu8.14, published on 2026-12-23 (USN-9923-1), in `noble-updates` and `noble-security`. It fixes CVE-2026-146837, CVE-2026-146838 and CVE-2026-148716, the three that 2.43-2ubuntu2.9 fixes. The preparation's 8.13 is out of date too. Checked on 2026-12-31 against the notice, and against the archive's index, whose signature was verified.
- **A candidate made on the runner as it is would be refused:** apt offers a newer package than the installed one. The release job has to run `apt-get update` and install the current packages first.
- **The digest alone does not name the C library.** 2.43-2ubuntu2.8 and 2.43-2ubuntu2.9 give the same executable. So the version is read from the package, and the archive that the linker opened must name that version in its own banner.
- Three entries for 2.39-0ubuntu8.14 have no fix (OSV, asked on 2026-12-31): CVE-2016-20013, CVE-2026-121757, CVE-2026-145112. A release with them waits for the owner's acceptance.

## Decisions (accepted vs proposed)
All are proposed; none changes an accepted decision.
1. **The linker's own list of opened files, not its trace.** `ld.lld --dependency-file` names every file that was opened. `--trace` names only archives from which a member was taken, and a crate can have been inlined into another one without that.
2. **The list comes from a second link.** The published file is the recipe's own, built once and unchanged. The second link must give the same SHA-256, and is thrown away.
3. **Conformance runs on the file unpacked from the archive**, and the archive is read again afterwards.
4. **The Rust archives are pinned by SHA-256.** Another toolchain needs another list, with its licences read again.
5. **glibc's `LICENSES` is chosen by version.** 2.39's and 2.43's differ. A C library of another version stops the candidate until its text is added.
6. **A component on the list that gave the link no file stops it too**, so that the list stays exact.
7. **The packages must be the ones apt offers**, unchanged as dpkg installed them. How old apt's lists are is not seen.
8. **For crates offered under several licences, the MIT text goes with the archive.** Rust's own `COPYRIGHT-library.html` (1.5 MB) does not: it leaves out four crates that are linked here. `NOTICE` has what it says of the library's in-tree files.

## Exact test commands and observed results
All on the development host.

| Command | Observed |
| --- | --- |
| `orchestration/checks.sh` at `b320891` | exit 0; 16 of 16 checks pass, clean tree. `6fe72f2` changes tests, stand-ins and one message after it |
| `orchestration/capped python3 -I -B -m unittest discover -s orchestration/release` on `6fe72f2`'s files | 51 tests, OK, in 24.5 s; the real link: 40 files of 15 components, all on the list |
| `python3 -I orchestration/release/candidate.py OUT` at `c08f057` | status 0 in 25 s; 440 of 440 conformance fixtures and 16 of 16 with two errors passed on `4011832975287717…` from the archive |

- **Tests first.** The tests of the component check and of the candidate were run before the code and failed for want of it. The real link then failed one test: rustc removes its own objects after the link. The case was added before the rule was changed.
- **Planted defects:** 72, one at a time, in a copy, with the tests that need neither the real build nor the host's packages. 65 were noticed at `b320891`. The other seven each got a case in `6fe72f2`, and all 72 are noticed there; an unchanged copy passes. A first run counted all as noticed because no test had started; it is not counted. The list and the logs are in `vertex-evidence/VTX-036/planted/`.
- **Not run:** anything on CI's runner, on this branch. The step in CI prints that runner's packages and components at its first run.

## Skipped tests and why
None are skipped. Not covered: a host without dpkg and apt, where the check fails and says so; a toolchain other than 1.100.1; what happens when the command is killed: `OUT` is not there then, and a hidden directory beside it may stay.

## Correctness/security review notes
- `candidate.py` uses no network and no token. It starts git, the recipe, `run.py`, rustc, dpkg and apt's cache; what was built runs through `orchestration/capped`.
- The recipe takes `cc` from `PATH`. The second link uses that to put a wrapper before it, which adds one option and refuses a second link in the same build. The first build does not see the wrapper.
- `dpkg --verify` compares MD5 sums from the host's own database. It finds a stale or replaced file, and not somebody who changes both.
- `conformance.log` has the build host's paths. That is harmless on a runner; a candidate made on a person's machine is not for publishing.

## Known limitations and outstanding questions
- **[OWNER/LAWYER]** Whether the notice in the archive is prominent enough for LGPL 2.1, section 6. Whether Rust 1.100.1 is among what that section excepts. Whether the Runtime Library Exception covers this link. What holds after a release is withdrawn. All four are from the preparation of 2026-12-23.
- **[OWNER/LAWYER]** `plural.o` of glibc is made by Bison from `intl/plural.y`, which is LGPL. The parser that Bison adds has terms of its own, which were not read.
- The licence headers of the `libgcc.a` members were read in GCC 13.3.0's source, for the members that either host takes. In 15.2.0 only the three licence texts were compared; they are the same.
- The archive has no VERIFY.md and no RELINK.md, and a candidate has neither glibc's sources nor the link's inputs. **So a candidate as it is now does not yet meet LGPL 2.1, section 6, and is not for publishing.**
- `README.md` does not name the download yet.

## Review findings and resolution
None yet.

## Next ready tasks and blockers
- Next on this task: `docs/release/VERIFY.md`, `RELINK.md` and `c-library.json`; `orchestration/release/c_library.py`, which asks OSV about the installed C library; the release's text; glibc's sources, Vertex's source and the link's inputs as files of the candidate.
- The release workflow and its gate are in work in another session, on branches of their own.
- The owner's: the three answers that ADR-0015 leaves to be adopted, the settings of the repository, the open CVE entries, and the release itself.

## Owner approval if applicable
None is asked for by this part.
