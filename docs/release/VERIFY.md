# Checking a release of `vertex`

**Nothing has been published or signed yet.** The commands under "Who made the files" are from the documentation of their tools and have not been run. The others have.

The names below are those of version 0.1.0.

## The files are the ones on the list

In the directory with the files you downloaded, `SHA256SUMS` among them:

```sh
sha256sum --check --strict --ignore-missing SHA256SUMS
tar -xzf vertex-v0.1.0-x86_64-linux.tar.gz
sha256sum --check --strict --ignore-missing SHA256SUMS
```

The second check covers the executable too, `vertex-v0.1.0-x86_64-linux/vertex`. Every line must end in `OK`. This shows that the files belong together, not who made them.

## Who made the files

**Not run yet.** The list, `SHA256SUMS`, is signed by the project's release workflow, at the release's tag. [cosign](https://github.com/sigstore/cosign) 3.1.7 or later checks that:

```sh
cosign verify-blob --bundle SHA256SUMS.sigstore.json \
  --certificate-identity https://github.com/CDierolf/vertex/.github/workflows/release.yml@refs/tags/v0.1.0 \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  SHA256SUMS
```

**Not run yet.** A second statement says where the executable was built: by which workflow, from which commit, on GitHub's own machine. [GitHub's command line](https://cli.github.com) checks that:

```sh
gh attestation verify vertex-v0.1.0-x86_64-linux/vertex \
  --bundle provenance.sigstore.json \
  --repo CDierolf/vertex \
  --signer-workflow CDierolf/vertex/.github/workflows/release.yml \
  --source-ref refs/tags/v0.1.0 --deny-self-hosted-runners
```

Leave no part of these commands out. The tag in them is what tells a release from a run of a changed workflow on some branch.

## What the executable was made of, and what it passed

- `manifest.json` names the commit, the executable's SHA-256, the compiler and the linker, the C library with its exact version and the SHA-256 of its `libc.a`, the packages, and the numbers of the conformance run.
- `conformance.log` is what the conformance suite printed. Its first and its last line have the SHA-256 of the file it ran on. That must be the one that `SHA256SUMS` has for `vertex-v0.1.0-x86_64-linux/vertex`.
- `c_library.open` in the manifest lists the entries on the C library's security that had no fix when its record was written, and whether the project's owner accepted each for the release.

## Building it again

Vertex's source, `vertex-v0.1.0-source.tar.gz`, has the recipe: `RUSTUP_TOOLCHAIN=1.100.1 orchestration/release-build.sh`. It prints the SHA-256 of what it built. With the same Rust and the same versions of the packages in the manifest, that should be the released executable's. It was the same in several directories of one machine. Two machines have not been compared yet.

## What this does not show

- That the compiler has no defects. The suite runs the fixtures that it has.
- Linux on x86-64 is **Tier 1 (provisional)**: there is no second build host yet that gives the same bytes, and the records that Tier 1 asks for are not all kept yet.
- That the C library has no defects but those listed. The list is of the day that its record names.
