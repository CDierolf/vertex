# Checking a release of `vertex`

**When this file was written, no release of Vertex had been signed.** So the commands with `cosign` and `gh` had not been run on a release of Vertex then. In this form they were run on releases of other projects, on 31 December 2026, and refused another tag, another commit, another workflow and another file there. The other commands were run on what this page describes.

The names below are those of version 0.1.0. In another release its own version stands in their place, in the tag too.

Download these files of the release into one directory: `vertex-v0.1.0-x86_64-linux.tar.gz`, `SHA256SUMS`, `SHA256SUMS.sigstore.json`, `provenance.sigstore.json` and `manifest.json`. To build the executable again you also need `vertex-v0.1.0-source.tar.gz`. Then run the commands there, section by section, in the order of this page. Each section counts on those before it: when one fails, go no further, and run nothing from the archive.

## Who signed the list

The list, `SHA256SUMS`, is signed by the project's release workflow, at the release's tag. [cosign](https://github.com/sigstore/cosign) checks that. It was tried with version 3.1.7:

```sh
cosign verify-blob --bundle SHA256SUMS.sigstore.json \
  --certificate-identity https://github.com/CDierolf/vertex/.github/workflows/release.yml@refs/tags/v0.1.0 \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  SHA256SUMS
```

It must print `Verified OK`. If it does not, go no further: the next section unpacks the archive.

## The files are the ones on the list

These commands look at the archive and at `manifest.json`, unpack the archive, and look at the executable that was in it:

```sh
listed() (
  want=$(awk -v name="$1" 'substr($0, 65) == "  " name { print substr($0, 1, 64) }' SHA256SUMS)
  have=$(sha256sum < "$1" | cut -c1-64)
  if [ -n "$want" ] && [ "$have" = "$want" ]; then echo "$1: OK"; else echo "$1: FAILED"; false; fi
)
listed vertex-v0.1.0-x86_64-linux.tar.gz &&
listed manifest.json &&
tar -xzf vertex-v0.1.0-x86_64-linux.tar.gz &&
listed vertex-v0.1.0-x86_64-linux/vertex
```

When all is well you see three lines, one for each of the three files, and each ends in `OK`. If you see anything else, go no further.

`listed` works out the SHA-256 of a file and compares it with the one that the list has for that name. It says `OK` only when they are the same. It says `FAILED` when the file is another one or is not there, and when the list has no line for it, or two. The commands stop at the first that fails: unless the first two lines are there, nothing was unpacked. This shows that the files belong together; who made them, only the signature on the list shows.

## Where the executable was built

A second statement says where the executable was built: by which workflow, from which commit, on GitHub's own machine. [GitHub's command line](https://cli.github.com) checks that, without a login. It was tried with version 2.106.0. The first line takes the commit from `manifest.json`, which is on the signed list:

```sh
commit=$(sed -n 's/^  "commit": "\([0-9a-f]*\)",$/\1/p' manifest.json)
test -n "$commit" && gh attestation verify vertex-v0.1.0-x86_64-linux/vertex \
  --bundle provenance.sigstore.json \
  --repo CDierolf/vertex \
  --signer-workflow CDierolf/vertex/.github/workflows/release.yml \
  --source-ref refs/tags/v0.1.0 --source-digest "$commit" \
  --deny-self-hosted-runners
echo $?
```

The last line must print `0`. If it prints anything else, go no further. Where its output is not a terminal, `gh` prints nothing else when all is well. Without `manifest.json` the last line prints `1`, and `gh` is not asked: it would not compare an empty commit at all.

Leave no part of these commands out: without the tag, files from a run of a changed workflow on some branch would pass too, and without `--bundle`, `gh` asks GitHub for the statement and wants a login. Both commands show which workflow file, at which tag, made the files. They do not show who made the tag: who may make one is a rule that the project sets on GitHub.

## What the executable was made of, and what it passed

- `manifest.json` names the commit, the executable's SHA-256, the compiler and the linker, the C library with its exact version and the SHA-256 of its `libc.a`, the packages, the numbers of the conformance run, and the machine it was built and tested on.
- `executable.protection` in the manifest says what was read in the executable itself before it ran: no segment of it can be both written and executed, and its stack is not executable.
- `conformance.log` is what the conformance suite printed. Its first and its last line have the SHA-256 of the file it ran on. That must be the one that `SHA256SUMS` has for `vertex-v0.1.0-x86_64-linux/vertex`.
- `c_library.open` in the manifest lists the entries on the C library's security that had no fix when its record was written. `assessment` is what this project found of each for this executable, and `accepted` is whether the project's owner accepted it, by its name, with the day: two things that stand apart. An acceptance is tied to three things: what the entry is about, its assessment, and what is said of a fix by glibc. When one of them changes, it counts no longer. It may have been given for an earlier release. An assessment says `not affected` only when the link of this executable took none of the members of `libc.a` under `shown`, and nothing in it refers to the functions there. `docs/release/c-library.json` in Vertex's source says how to look again, with the inputs of the link.

## Building it again

Vertex's source, `vertex-v0.1.0-source.tar.gz`, has the recipe. It needs Rust 1.100.1, `gcc`, `binutils` and Git. `listed` is the one from above: in a new shell, run the commands of "The files are the ones on the list" first.

```sh
listed vertex-v0.1.0-source.tar.gz &&
tar -xzf vertex-v0.1.0-source.tar.gz &&
cd vertex-v0.1.0 &&
git init -q && git add -A &&
git -c user.name=me -c user.email=me@localhost commit -q --allow-empty -m source &&
RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh
```

The first line that you see must be `vertex-v0.1.0-source.tar.gz: OK`. Without it nothing was unpacked, and nothing of the source was run.

The recipe asks Git which files are the source's, and stops where there is no commit. So the lines with `git` make one; its name does not reach the executable. The recipe prints the SHA-256 of what it built. With the same Rust and the same versions of the packages in the manifest, that should be the released executable's. It was the same in several directories of one machine. When this file was written, no two machines had been compared.

## What this does not show

- That the compiler has no defects. The suite runs the fixtures that it has.
- Linux on x86-64 is **Tier 1 (provisional)**: there is no second build host yet that gives the same bytes, and the records that Tier 1 asks for are not all kept yet.
- That the C library has no defects but those listed. The list is of the day that its record names.
