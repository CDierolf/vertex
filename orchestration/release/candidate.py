"""Makes a release candidate of the `vertex` command from a clean commit.

    python3 -I orchestration/release/candidate.py OUT SOURCES

It publishes and signs nothing, and needs no network. SOURCES is what
orchestration/release/sources.py fetched. OUT is a directory that is not
there yet, outside the checkout. It comes to exist last, whole, and only when
all of this holds:
  - the checkout is a clean commit, before and after, git speaks of this
    checkout and is not told to pass over changes in some file of it, and
    each file has the commit's bytes;
  - no Cargo configuration and no toolchain file lies where Cargo or rustup
    would find it outside the commit;
  - nothing of an earlier build of the command or of its tests was there when
    the recipe started: both directories in target/ are removed before it;
  - the recipe, run once, built the executable; linked again, with the
    linker's list of files switched on, it is the same file;
  - each file the linker opened belongs to a component that
    docs/release/components.json names, with its licence texts there;
  - the packages those files come from are the newest that apt's lists have,
    and the lists of the release's two pockets are ones that the archive
    signed in the last four days (`apt-get update --error-on=any` fetches
    them); their files are as the package installed them, and the C library's
    archive names that package's version;
  - each file that the linker took from a package has the SHA-256 that
    docs/release/c-library.json or gcc.json has for it in that version of the
    package. They were read from the archive's own packages, so one from
    somebody else's repository, under the archive's names, is refused here;
  - c-library.json has the C library's version, gcc.json that of GCC's runtime
    files, and SOURCES holds the source files of both and no other;
  - linked from the pack of the link's inputs alone, it is the same file; and
    for each open entry on the C library's security, there is an assessment on
    record, no member of libc.a is in it, and nothing in it refers to a
    function, of which the record says so. Only that makes an entry `not
    affected`, for this executable, and the manifest names what was looked
    for. Whether the entries are accepted is not asked here: c_library.py;
  - the file unpacked from the finished archive has no segment that can be
    both written and executed, and says that its stack is not executable;
  - the recipe's --check and --test and the conformance suite pass on the
    file unpacked from the finished archive, and that file, the one in the
    archive, the manifest and the conformance log all have one SHA-256.

What OUT holds:
  vertex-vVERSION-x86_64-linux.tar.gz  the executable, LICENSE, NOTICE, the
                     licence texts, components.txt with the versions, and how
                     to verify and to relink it (VERIFY.md, RELINK.md)
  vertex-vVERSION-source.tar.gz        Vertex's source, all of the commit
  vertex-vVERSION-link-inputs.tar.xz   all that the linker read, and the
                     archive's texts. It names this machine's directories, and
                     one of rustc's that has another name each time: it is not
                     the same file twice
  glibc_...          the C library's source files, as they were fetched
  vertex-vVERSION-gcc-source.tar       the source files of GCC, as they were
                     fetched: the link's inputs hold four of its files unlinked
  NOTICE, licenses-...   beside those, the notices, and the licence texts of
                     what comes from packages
  manifest.json      what it was made of, what it passed and when, and on what
                     machine, its processor included
  release-notes.md   the release's text, docs/release/release-notes.md, with
                     its fields filled from the manifest
  conformance.log    what tests/conformance/run.py printed
  SHA256SUMS         of all these, and of the executable inside the archive

The manifest and the release's text name the machine's system, kernel and
processor, and the link's inputs its directories. So a candidate made on
somebody's own machine is for trying things there, and none of these files
leaves it. The one that is published is made on GitHub's runner.

What was built is run through orchestration/capped, one step at a time.

Exit status: 0 the candidate was made; 1 refused, with the reason on standard
error, and nothing was put at OUT; 64 usage. When nobody reads the last lines
on standard output, Python ends with 120, and OUT is there, whole.
"""

import datetime
import gzip
import hashlib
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
import host  # noqa: E402
import materials  # noqa: E402
import notes  # noqa: E402
import packages  # noqa: E402
import protection  # noqa: E402
import recipe  # noqa: E402
from components import Refused, sha256  # noqa: E402

ROOT = HERE.parents[1]
USAGE = "usage: python3 -I orchestration/release/candidate.py OUT SOURCES\n       OUT: a directory that is not there yet, outside the checkout\n"\
        "       SOURCES: the directory that sources.py made"
SETS = {"fixtures": "conformance fixtures", "two_errors": "two errors, never counted as conformance"}


def make(out, sources):
    """Makes the candidate at `out` and returns the executable's SHA-256."""
    materials.may_be_made(out)
    commit = _commit()
    listing, texts = components.read()
    entry, gcc, machine = materials.of_version(materials.installed().source_version), materials.gcc(), host.read()
    materials.source_files(sources, materials.sources(entry, gcc[1]))
    with tempfile.TemporaryDirectory(dir=out.parent, prefix=f".{out.name}-") as scratch:
        scratch = pathlib.Path(scratch).resolve()
        stage = scratch / "candidate"
        stage.mkdir()
        version = components.version_of(ROOT)
        name = f"vertex-v{version}-x86_64-linux"
        pack = scratch / f"vertex-v{version}-link-inputs.tar"
        recipe.emptied(ROOT)
        _step("the recipe, once")
        built = recipe.build(ROOT)
        executable = _taken(built, commit, scratch / "vertex")
        _step("the link again, for its list of files and the pack of its inputs")
        found, opened, library = _components(built, scratch, listing, pack, entry, gcc[0])
        _step("the link from that pack alone")
        library |= {"source_files": _copied(sources, entry, stage), "open_asked": entry["open_asked"],
                    "open": _from_pack(built, pack, opened, entry, scratch)}
        papers = list(_papers(found, library, version, commit, texts))
        beside = _gcc_beside(stage, sources, gcc, f"vertex-v{version}", commit) | _beside(stage, pack, f"vertex-v{version}", commit, papers)
        _texts_beside(stage, found, papers)
        archive = stage / f"{name}.tar.gz"
        _pack(archive, name, [("vertex", executable.read_bytes(), 0o755), *papers], _time_of(commit))
        unpacked = _unpacked(archive, name, scratch / "unpacked")
        protected = protection.read(unpacked.read_bytes())
        now = f"{datetime.datetime.now(datetime.timezone.utc):%Y-%m-%d, %H:%M} UTC"
        _tested(unpacked, stage / "conformance.log")
        manifest = _manifest(built, found, library, version, commit, unpacked, archive, stage / "conformance.log") | beside | {"host": machine}
        manifest["conformance"]["date"] = now
        manifest["executable"]["protection"] = protected
        (stage / "manifest.json").write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
        text = materials.git("show", f"{commit}:docs/release/release-notes.md").decode()
        (stage / "release-notes.md").write_text(notes.filled(text, manifest), encoding="utf-8")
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


def _commit(refusal="the checkout is not a clean commit"):
    """The commit that is checked out, with nothing changed or added."""
    materials.of_this_checkout()
    if changes := materials.git("status", "--porcelain", "--untracked-files=normal").decode():
        raise Refused(f"{refusal}:\n{changes.rstrip()}")
    # A small letter: assumed unchanged. S: left out of the working tree
    if hidden := re.findall(r"^(?:[a-z]|S) (.*)$", materials.git("ls-files", "-v").decode(), re.M):
        raise Refused(f"git is told not to look for changes in {', '.join(hidden)}")
    commit = materials.git("rev-parse", "HEAD").decode().strip()
    materials.as_committed(commit)
    return commit


def _time_of(commit):
    return int(materials.git("show", "-s", "--format=%ct", commit))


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


def _components(built, scratch, listing, pack, entry, gcc):
    """The components of the link, the files that the linker opened, and the
    C library's part of the manifest."""
    again, files, found = components.of_release(ROOT, scratch, listing, pack)
    if again["sha-256"] != built["sha-256"]:
        raise Refused(f"linked again, the executable is another file: {again['sha-256']}, and before {built['sha-256']}")
    opened = {pathlib.Path(path).resolve() for path in files}
    for package in components.packages_of(found):
        for path in packages.altered(package):
            if pathlib.Path(path).resolve() in opened:
                raise Refused(f"{path}: not as the package {package.name} installed it")
        if (newest := packages.offered(package)) != package.version:
            raise Refused(f"{package.name} {package.version} is installed, and a repository offers {newest}")
    library = _c_library(built, again, opened)
    if library["source_version"] != entry["version"]:
        raise Refused(f"libc.a is of glibc {library['source_version']} now, and was of {entry['version']}")
    for package in components.packages_of(found):
        if package.name != library["package"] and package != gcc:
            raise Refused(f"GCC's files are of {package.name} {package.version}, and cc named the libgcc.a of {gcc.name} {gcc.version} at the start")
    materials.as_on_record({path: package for one in found for path, package in one.taken.items() if package})
    return found, files, library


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


def _from_pack(built, pack, opened, entry, scratch):
    """The C library's open entries, once the pack alone gives the same file."""
    linker, directory = materials.linker(), materials.unpacked(pack, opened, scratch / "inputs")
    digest, members = materials.relinked(directory, linker)
    if digest != built["sha-256"]:
        raise Refused(f"linked from the pack of its inputs, the executable is another file: {digest}, and before {built['sha-256']}")
    return materials.open_entries(entry, directory, linker, members)


def _copied(sources, entry, stage):
    """Copies the C library's source files, and reads the copies again."""
    names = [one["file"] for one in entry["files"]]
    for name in names:
        shutil.copyfile(sources / name, stage / name)
    materials.source_files_are(stage, {"name": "glibc", **entry})
    return [_named(stage / name) for name in names]


def _gcc_beside(stage, sources, gcc, name, commit):
    """GCC's source, for the manifest."""
    (package, source), path = gcc, stage / f"{name}-gcc-source.tar"
    materials.gcc_source(sources, source, path, _time_of(commit))
    return {"gcc": {"package": package.name, "version": package.version, "source": package.source, "source_version": package.source_version,
                    "source_files": source["files"]}, "gcc_source": _named(path)}


def _beside(stage, pack, name, commit, papers):
    """Vertex's source and the link's inputs, for the manifest."""
    source, inputs = stage / f"{name}-source.tar.gz", stage / f"{pack.stem}.tar.xz"
    materials.vertex_source(commit, name, source, _time_of(commit))
    materials.link_inputs(pack, inputs, papers, _time_of(commit))
    return {"source": _named(source), "link_inputs": _named(inputs)}


def _texts_beside(stage, found, papers):
    """The notices, and the licence texts of what is unlinked from packages in
    the link's inputs, as files of their own."""
    wanted = {"NOTICE", *(text for one in found if one.package for text in one.texts)}
    for name, data, _ in papers:
        if name in wanted:
            (stage / name.replace("/", "-")).write_bytes(data)


def _named(path):
    return {"file": path.name, "sha256": sha256(path), "bytes": path.stat().st_size}


def _papers(found, library, version, commit, texts):
    """The archive's files but for the executable: the name, the bytes and the
    mode of each. Those that no list has a digest of are the commit's, and not
    the directory's."""
    yield "LICENSE", materials.git("show", f"{commit}:LICENSE"), 0o644
    for name in ("NOTICE", "RELINK.md", "VERIFY.md"):
        yield name, materials.git("show", f"{commit}:docs/release/{name}"), 0o644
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
        materials.put(archive, name, contents, time)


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
        "archive": _named(archive),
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
    if len(sys.argv) != 3 or any(not word or word.startswith("-") for word in sys.argv[1:]):
        print(USAGE, file=sys.stderr)
        return 64
    out, sources = (pathlib.Path(word).absolute() for word in sys.argv[1:])
    try:
        digest = make(out, sources)
    except (Refused, recipe.Failed, packages.Unknown, OSError, tarfile.TarError) as reason:
        print(f"candidate: refused: {reason}", file=sys.stderr)
        return 1
    print(f"sha-256: {digest}\ncandidate: {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
