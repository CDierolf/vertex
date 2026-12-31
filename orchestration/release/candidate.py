"""Makes a release candidate of the `vertex` command from a clean commit.

    python3 -I orchestration/release/candidate.py OUT

It publishes and signs nothing, and needs no network. OUT is a directory that
is not there yet, outside the checkout. It comes to exist last, whole, and
only when all of this holds:
  - the checkout is a clean commit, before and after, and git is not told to
    pass over changes in some file of it;
  - no Cargo configuration and no toolchain file lies where Cargo or rustup
    would find it outside the commit;
  - the recipe, run once, built the executable; linked again, with the
    linker's list of files switched on, it is the same file;
  - each file the linker opened belongs to a component that
    docs/release/components.json names, with its licence texts there;
  - the packages those files come from are the ones a repository offers now,
    by lists that the archive signed in the last two days
    (`apt-get update --error-on=any` fetches them), their files are as the
    package installed them, and the C library's archive names that package's
    version;
  - the recipe's --check and --test and the conformance suite pass on the
    file unpacked from the finished archive, and that file, the one in the
    archive, the manifest and the conformance log all have one SHA-256.

What OUT holds:
  vertex-vVERSION-x86_64-linux.tar.gz  the executable, LICENSE, NOTICE, the
                     licence texts, and components.txt with the versions
  manifest.json      what it was made of, and what it passed
  conformance.log    what tests/conformance/run.py printed
  SHA256SUMS         of all these, and of the executable inside the archive

What was built is run through orchestration/capped, one step at a time.

Exit status: 0 the candidate was made; 1 refused, with the reason on standard
error, and nothing was put at OUT; 64 usage. When nobody reads the last lines
on standard output, Python ends with 120, and OUT is there, whole.
"""

import gzip
import hashlib
import io
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys
import tarfile
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import components  # noqa: E402  (Python runs with -I, which leaves this directory out)
import packages  # noqa: E402
import recipe  # noqa: E402
from components import Refused, sha256  # noqa: E402

ROOT = HERE.parents[1]
USAGE = "usage: python3 -I orchestration/release/candidate.py OUT\n       OUT: a directory that is not there yet, outside the checkout"
SETS = {"fixtures": "conformance fixtures", "two_errors": "two errors, never counted as conformance"}


def make(out):
    """Makes the candidate at `out` and returns the executable's SHA-256."""
    _may_be_made(out)
    commit = _commit()
    listing, texts = components.read()
    with tempfile.TemporaryDirectory(dir=out.parent, prefix=f".{out.name}-") as scratch:
        scratch = pathlib.Path(scratch).resolve()
        stage = scratch / "candidate"
        stage.mkdir()
        version = components.version_of(ROOT)
        name = f"vertex-v{version}-x86_64-linux"
        _step("the recipe, once")
        built = recipe.build(ROOT)
        executable = _taken(built, commit, scratch / "vertex")
        _step("the link again, for its list of files")
        found, library = _components(built, scratch, listing)
        archive = stage / f"{name}.tar.gz"
        _pack(archive, name, _contents(executable, found, library, version, commit, texts), _time_of(commit))
        unpacked = _unpacked(archive, name, scratch / "unpacked")
        _tested(unpacked, stage / "conformance.log")
        manifest = _manifest(built, found, library, version, commit, unpacked, archive, stage / "conformance.log")
        (stage / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        _sums(stage, f"{name}/vertex", built["sha-256"])
        _agree(stage, archive, name, built["sha-256"])
        if _commit(refusal="the checkout changed while the candidate was made") != commit:
            raise Refused("the checkout changed while the candidate was made")
        for path in stage.iterdir():
            path.chmod(0o644)
        stage.chmod(0o755)
        os.rename(stage, out)  # takes the place of an empty directory; fails when anything else is there by now
    return built["sha-256"]


def _step(words):
    print(f"candidate: {words}", flush=True)


def _may_be_made(out):
    if out.exists() or out.is_symlink():
        raise Refused(f"{out}: it is there already")
    if not out.parent.is_dir():
        raise Refused(f"{out.parent} is not a directory")
    if out.parent.resolve().is_relative_to(ROOT):
        raise Refused(f"{out} is inside the checkout")


def _git(*words):
    """What git says, as bytes."""
    done = subprocess.run(["git", *words], cwd=ROOT, stdin=subprocess.DEVNULL, capture_output=True, check=False)
    if done.returncode != 0:
        raise Refused(f"git {words[0]} gives status {done.returncode}: {done.stderr.decode(errors='backslashreplace').strip()}")
    return done.stdout


def _commit(refusal="the checkout is not a clean commit"):
    """The commit that is checked out, with nothing changed or added."""
    if changes := _git("status", "--porcelain", "--untracked-files=normal").decode():
        raise Refused(f"{refusal}:\n{changes.rstrip()}")
    # A small letter: assumed unchanged. S: left out of the working tree
    if hidden := re.findall(r"^(?:[a-z]|S) (.*)$", _git("ls-files", "-v").decode(), re.M):
        raise Refused(f"git is told not to look for changes in {', '.join(hidden)}")
    return _git("rev-parse", "HEAD").decode().strip()


def _time_of(commit):
    return int(_git("show", "-s", "--format=%ct", commit))


def _taken(built, commit, copy):
    """The recipe's file, copied before anything else is built in its place."""
    if built["revision"] != commit:
        raise Refused(f"the recipe built another revision than {commit}: {built['revision']}")
    if built["profile"] != "release":
        raise Refused(f"the recipe built the profile {built['profile']}")
    shutil.copyfile(built["executable"], copy)
    if sha256(copy) != built["sha-256"]:
        raise Refused(f"{built['executable']} is not the file that the recipe names, sha-256 {built['sha-256']}")
    return copy


def _components(built, scratch, listing):
    """The components of the link, and the C library's part of the manifest."""
    again, files, found = components.of_release(ROOT, scratch, listing)
    if again["sha-256"] != built["sha-256"]:
        raise Refused(f"linked again, the executable is another file: {again['sha-256']}, and before {built['sha-256']}")
    opened = {pathlib.Path(path).resolve() for path in files}
    for package in components.packages_of(found):
        for path in packages.altered(package):
            if pathlib.Path(path).resolve() in opened:
                raise Refused(f"{path}: not as the package {package.name} installed it")
        if (newest := packages.offered(package)) != package.version:
            raise Refused(f"{package.name} {package.version} is installed, and apt offers {newest}")
    return found, _c_library(built, again, opened)


def _c_library(built, again, opened):
    """The archive that the linker opened is the one the recipe names, both
    times, and it names the version of the package it belongs to. The same
    executable does not show that: two versions of the library can give it."""
    [archive] = [path for path in opened if path.name == "libc.a"] or [None]
    digests = {recipe.c_library(said)[2] for said in (built, again)}
    if archive is None or digests != {sha256(archive)}:
        raise Refused("the linker opened another libc.a than the recipe names")
    banner, package = recipe.c_library(built)[0], packages.owner(str(archive))
    if package is None or f" {package.version})" not in banner:
        raise Refused(f"{archive} does not name the package's version, {package and package.version}: {banner}")
    return {"package": package.name, "version": package.version, "source": package.source,
            "source_version": package.source_version, "banner": banner, "sha256": sha256(archive)}


def _contents(executable, found, library, version, commit, texts):
    """The archive's files: the name, the bytes and the mode of each. The two
    that no list has a digest of are the commit's, and not the directory's."""
    yield "vertex", executable.read_bytes(), 0o755
    yield "LICENSE", _git("show", f"{commit}:LICENSE"), 0o644
    yield "NOTICE", _git("show", f"{commit}:docs/release/NOTICE"), 0o644
    yield "components.txt", _inventory(found, library, version, commit).encode(), 0o644
    for text in sorted({text for one in found for text in one.texts}):
        yield text, texts[text], 0o644


def _inventory(found, library, version, commit):
    lines = ["What the executable `vertex` in this directory was linked with, by the",
             "linker's own list of the files it opened. NOTICE has the terms.", ""]
    for one in found:
        lines += [f"{one.name} {one.version or version}", f"    {one.licence}"]
        if one.package is None and one.version is None:
            lines.append(f"    commit {commit}")
        if one.package:
            lines.append(f"    package {one.package.name}, source package {one.package.source} {one.package.source_version}")
        if one.package and one.package.name == library["package"]:
            lines.append(f"    libc.a, sha-256 {library['sha256']}")
        lines += [f"    {text}" for text in one.texts]
    return "\n".join(lines) + "\n"


def _pack(path, name, contents, time):
    """A tar archive that depends on nothing but its contents and the time."""
    with open(path, "xb") as file, gzip.GzipFile(filename="", mode="wb", fileobj=file, mtime=time) as packed, \
            tarfile.open(fileobj=packed, mode="w", format=tarfile.USTAR_FORMAT) as archive:
        for inside, data, mode in contents:
            entry = tarfile.TarInfo(f"{name}/{inside}")
            entry.size, entry.mode, entry.mtime = len(data), mode, time
            archive.addfile(entry, io.BytesIO(data))


def _unpacked(archive, name, directory):
    """The executable, unpacked from the archive as a user would."""
    directory.mkdir()
    with tarfile.open(archive) as packed:
        packed.extractall(directory, filter="data")
    return directory / name / "vertex"


def _tested(vertex, log):
    """The recipe's check and tests, and conformance, on that one file."""
    digest = sha256(vertex)
    _step("the recipe's --check and --test, on the file from the archive")
    recipe.run(ROOT, "--check", str(vertex))
    said = recipe.run(ROOT, "--test", str(vertex))
    if not re.search(rf"^tested: {re.escape(str(vertex))}, sha-256 {digest}, ", said, re.M):
        raise Refused(f"the command's tests ran on another file than {vertex}, sha-256 {digest}")
    _step("conformance, on the file from the archive")
    command = [str(ROOT / "orchestration/capped"), sys.executable, "-I", "-B", str(ROOT / "tests/conformance/run.py"), str(vertex)]
    with open(log, "xb") as file:
        done = subprocess.run(command, cwd=ROOT, stdin=subprocess.DEVNULL, stdout=file, stderr=subprocess.STDOUT, check=False)
    if done.returncode != 0:
        end = "\n".join(log.read_text(encoding="utf-8", errors="backslashreplace").splitlines()[-40:])
        raise Refused(f"run.py gives status {done.returncode}:\n{end}")


def conformance(log):
    """The manifest's part on conformance, from what run.py printed."""
    first = re.match(r"sha256: ([0-9a-f]{64}) .* \(\d+ bytes\)\n", log)
    last = re.search(r"\nresult: PASSED; conformance fixtures PASSED, two errors PASSED; "
                     r"on the official executable, sha-256 ([0-9a-f]{64})\n\Z", log)
    counts = {}
    for key, name in SETS.items():
        line = re.search(rf"^{name}: PASSED; (\d+) of (\d+) fixtures ran, (\d+) passed, (\d+) failed, (\d+) skipped(;|$)", log, re.M)
        ran, total, passed, failed, skipped = map(int, line.groups()[:5]) if line else (0,) * 5
        counts[key] = {"total": total, "ran": ran, "passed": passed, "failed": failed, "skipped": skipped}
    if not first or not last or any(not one["total"] == one["ran"] == one["passed"] > 0 for one in counts.values()):
        raise Refused("run.py gives status 0, and does not say that every fixture passed")
    if first[1] != last[1]:
        raise Refused(f"conformance ran on another file at its end than at its start: {last[1]}, {first[1]}")
    return {"result": "PASSED", "sha256": first[1], **counts}


def _manifest(built, found, library, version, commit, executable, archive, log):
    compiler, _, cargo = built["toolchain"].partition("; ")
    return {
        "schema": 1,
        "version": version,
        "commit": commit,
        "executable": {"file": f"{executable.parent.name}/vertex", "sha256": sha256(executable), "bytes": executable.stat().st_size},
        "archive": {"file": archive.name, "sha256": sha256(archive), "bytes": archive.stat().st_size},
        "toolchain": {"rustc": compiler, "cargo": cargo, "linker": built["linker"], "flags": built["flags"]},
        "c_library": library,
        "packages": [{"name": one.name, "version": one.version, "source": one.source, "source_version": one.source_version}
                     for one in components.packages_of(found)],
        "components": [{"name": one.name, "version": one.version or version, "licence": one.licence} for one in found],
        "conformance": conformance(log.read_text(encoding="utf-8")),
    }


def _sums(stage, executable, digest):
    lines = [(path.name, sha256(path)) for path in stage.iterdir()] + [(executable, digest)]
    (stage / "SHA256SUMS").write_text("".join(f"{of}  {name}\n" for name, of in sorted(lines)), encoding="utf-8")


def _agree(stage, archive, name, digest):
    """Reads the finished files again: one executable, everywhere."""
    with tarfile.open(archive) as packed:
        inside = packed.getmember(f"{name}/vertex")
        held = hashlib.sha256(packed.extractfile(inside).read()).hexdigest()
    if held != digest or inside.mode != 0o755:
        raise Refused(f"the archive holds another executable than the recipe built, sha-256 {digest}")
    manifest = json.loads((stage / "manifest.json").read_text(encoding="utf-8"))
    tested = conformance((stage / "conformance.log").read_text(encoding="utf-8"))["sha256"]
    if tested != digest or manifest["conformance"]["sha256"] != digest:
        raise Refused(f"conformance ran on another file than the archive holds, sha-256 {digest}: {tested}")
    if manifest["executable"]["sha256"] != digest or manifest["archive"]["sha256"] != sha256(archive):
        raise Refused("the manifest names other files than the candidate holds")


def main():
    if len(sys.argv) != 2 or not sys.argv[1] or sys.argv[1].startswith("-"):
        print(USAGE, file=sys.stderr)
        return 64
    out = pathlib.Path(sys.argv[1]).absolute()
    try:
        digest = make(out)
    except (Refused, recipe.Failed, packages.Unknown, OSError, tarfile.TarError) as reason:
        print(f"candidate: refused: {reason}", file=sys.stderr)
        return 1
    print(f"sha-256: {digest}\ncandidate: {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
