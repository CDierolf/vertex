"""What a release has beside the executable's archive, so that whoever has
the executable can change the C library in it and link it again (LGPL 2.1,
section 6): the C library's own source files, Vertex's source at the commit,
and the inputs of the link.

docs/release/c-library.json is the record of the C library. For each version
that may be linked it has the SHA-256 of each file that the linker may take
from its package, those of its source files, taken from the distribution's
signed index, and the entries on its security that have no fix. A version that
is not there is refused: somebody adds it first, in a change that is reviewed.
The entry of the newest release's version stays, also when the distribution has
moved on, until a newer release is out: the daily look asks about that version,
by the record on main. docs/release/gcc.json has the same of the packages of
GCC's runtime files, without sources and entries.
"""

import gzip
import hashlib
import io
import json
import lzma
import os
import pathlib
import re
import shutil
import subprocess
import tarfile

import components
import packages
import recipe
from components import Refused, sha256

ROOT = components.ROOT
RECORD = components.MATERIALS / "c-library.json"
# The records that have `package`: a package's version, and its files' digests
RECORDS = (RECORD, components.MATERIALS / "gcc.json")
# The start files of the C library refer to it, in every static link
CONTROL = "__libc_start_main"


def may_be_made(out):
    """Refuses a directory that is there already or in the checkout."""
    if out.exists() or out.is_symlink():
        raise Refused(f"{out}: it is there already")
    if not out.parent.is_dir():
        raise Refused(f"{out.parent} is not a directory")
    if out.parent.resolve().is_relative_to(ROOT):
        raise Refused(f"{out} is inside the checkout")


def record():
    return json.loads(RECORD.read_text(encoding="utf-8"))


def of_version(version):
    """The record's entry for one version of the C library."""
    for one in record()["versions"]:
        if one["version"] == version:
            return one
    raise Refused(f"{RECORD.relative_to(ROOT)} has no record of glibc {version}")


def as_on_record(taken):
    """Refuses each file that the linker took from a package, unless a record
    has that version of the package with the file's SHA-256. `taken` gives the
    package of each path. What dpkg and apt say of a package is the same when
    somebody else's repository serves it under the archive's names."""
    entries = [one["package"] for path in RECORDS for one in json.loads(path.read_text(encoding="utf-8"))["versions"]]
    linked = {(one["name"], one["version"]): one["linked"] for one in entries}
    problems = []
    for path, package in sorted(taken.items()):
        known, digest = linked.get((package.name, package.version), {}).get(path.name), sha256(path)
        if digest != known:
            reason = f"its SHA-256 is not the one on record, and is {digest}" if known else "no record has its SHA-256"
            problems.append(f"{path}, of the package {package.name} {package.version}: {reason}")
    if problems:
        raise Refused("\n".join(problems))


def installed():
    """The package of the C library that `cc` takes for a static link."""
    done = subprocess.run(["cc", "-print-file-name=libc.a"], stdin=subprocess.DEVNULL, capture_output=True, text=True, check=False)
    archive = pathlib.Path(done.stdout.strip())
    if done.returncode != 0 or not archive.is_absolute() or not archive.is_file():
        raise Refused(f"cc finds no libc.a: {(done.stdout + done.stderr).strip()}")
    package, known = packages.owner(str(archive.resolve())), record()
    if package is None or (package.name, package.source) != (known["package"], known["source"]):
        raise Refused(f"{archive} is not of the package {known['package']}: {package}")
    return package


def source_files(directory, entry):
    """The C library's source files in `directory`: those on record and no
    other, and the description among them names the rest."""
    if not directory.is_dir():
        raise Refused(f"{directory} is not a directory")
    if other := sorted({path.name for path in directory.iterdir()} - {one["file"] for one in entry["files"]}):
        raise Refused("\n".join(f"{name}: not a source file of {entry['version']}" for name in other))
    source_files_are(directory, entry)
    return [directory / one["file"] for one in entry["files"]]


def source_files_are(directory, entry):
    """Refuses unless each of the source files is in `directory`."""
    digests, problems = {one["file"]: one["sha256"] for one in entry["files"]}, []
    for name, digest in digests.items():
        if not (directory / name).is_file():
            problems.append(f"{name}: it is not there")
        elif sha256(directory / name) != digest:
            problems.append(f"{name}: its SHA-256 is not the one on record")
    if problems:
        raise Refused("\n".join(problems))
    _described(directory, digests, entry["version"])


def _described(directory, digests, version):
    """The .dsc is what Ubuntu's uploader signed: it names the version, and
    each other file, so also every patch, by its SHA-256."""
    [name] = [name for name in digests if name.endswith(".dsc")]
    text = (directory / name).read_text(encoding="utf-8")
    if re.findall(r"^(?:Source|Version): (.*)$", text, re.M) != ["glibc", version]:
        raise Refused(f"{name}: is not of glibc {version}")
    listed = re.search(r"^Checksums-Sha256:\n((?: .*\n)+)", text, re.M)
    said = {words[2]: words[0] for words in map(str.split, listed[1].splitlines())} if listed else {}
    rest = {file: digest for file, digest in digests.items() if file != name}
    problems = [f"{name} does not name {file} with the SHA-256 on record" for file, digest in rest.items() if said.get(file) != digest]
    problems += [f"{name} names {file}, which is not on record" for file in said if file not in rest]
    if problems:
        raise Refused("\n".join(problems))


def git(*words):
    """What git says, as bytes. A program that core.fsmonitor names is not
    asked: git takes its word for which files have changed. A commit is not
    shown in the place of another (git replace). The modes in an archive are
    git's usual ones, whatever tar.umask says."""
    done = subprocess.run(["git", "--no-replace-objects", "-c", "core.fsmonitor=false", "-c", "tar.umask=0002", *words], cwd=ROOT, stdin=subprocess.DEVNULL,
                          capture_output=True, check=False)
    if done.returncode != 0:
        raise Refused(f"git {words[0]} gives status {done.returncode}: {done.stderr.decode(errors='backslashreplace').strip()}")
    return done.stdout


def _blob(data):
    """The name that git gives a file with these bytes."""
    return hashlib.sha1(b"blob %d\0" % len(data) + data, usedforsecurity=False).hexdigest()


def _committed(commit):
    """The commit's files, each with git's name for its bytes."""
    lines = git("ls-tree", "-r", "-z", commit).decode().split("\0")[:-1]
    return {file: words.split()[2] for words, file in (line.split("\t", 1) for line in lines)}


def _some(files):
    return ", ".join(files[:3]) + (f" and {len(files) - 3} more" if len(files) > 3 else "")


def as_committed(commit):
    """Refuses a checkout with a file that has other bytes than the commit.
    git status takes line ends or a filter's work for no change."""
    changed = [file for file, blob in _committed(commit).items() if not (ROOT / file).is_file() or _blob((ROOT / file).read_bytes()) != blob]
    if changed:
        raise Refused(f"other bytes than the commit has, and git status does not say so: {_some(changed)}")


def vertex_source(commit, name, path, time):
    """Writes the commit's files, all of them and as they are, as a tar
    archive to `path`. .gitattributes, or git's settings on this machine, can
    leave a file out or give it other line ends."""
    data = git("archive", "--format=tar", f"--prefix={name}/", commit)
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        held = {entry.name: _blob(archive.extractfile(entry).read()) for entry in archive if entry.isfile()}
    files = {f"{name}/{file}": blob for file, blob in _committed(commit).items()}
    if other := held.keys() ^ files.keys():
        raise Refused(f"git archive gives other files than the commit has: {_some(sorted(other))}")
    if changed := [file for file, blob in files.items() if held[file] != blob]:
        raise Refused(f"git archive gives other bytes than the commit has: {_some(changed)}")
    with open(path, "xb") as file, gzip.GzipFile(filename="", mode="wb", fileobj=file, mtime=time) as packed:
        packed.write(data)


def linker():
    """The Rust toolchain's own LLD, by which `cc` links the release."""
    return components.toolchain_library(ROOT).parent / "bin/gcc-ld/ld.lld"


def unpacked(pack, opened, scratch):
    """The directory with the link's inputs, once it holds each file that the
    linker opened as it is."""
    with tarfile.open(pack) as packed:
        packed.extractall(scratch, filter="data")
    directory = scratch / pack.stem
    for path in opened:
        inside = directory / os.path.normpath(path).lstrip("/")
        # rustc has removed its own objects by now; without them the link fails
        if os.path.exists(path) and not (inside.is_file() and sha256(inside) == sha256(path)):
            raise Refused(f"{path}: the pack of the link's inputs does not hold it as the linker opened it")
    return directory


def relinked(directory, linker):
    """Links from those inputs alone. Returns the SHA-256 of the executable,
    and the members of libc.a that are in it."""
    said = recipe.relink(ROOT, linker, directory)
    members = set(re.findall(r"^(?:.*/)?libc\.a\((.+)\)$", said, re.M))
    if not members:
        raise Refused("the linker names no member of libc.a that it takes")
    return sha256(directory / "vertex"), members


def compressed(pack, path):
    with open(pack, "rb") as file, lzma.open(path, "xb") as packed:
        shutil.copyfileobj(file, packed)


def _members(directory):
    """The names of the members of the one libc.a in the link's inputs."""
    [library] = directory.rglob("libc.a")
    done = subprocess.run(["ar", "t", str(library)], stdin=subprocess.DEVNULL, capture_output=True, text=True, check=False)
    if done.returncode != 0:
        raise Refused(f"ar t gives status {done.returncode}: {done.stderr.strip()}")
    return set(done.stdout.splitlines())


def _unknown_names(one, members, functions):
    """What is wrong with the names in an entry. A member or a function that
    libc.a does not have is never linked or called, so a misspelt name would
    pass for good news, and so would a function among the members. One that
    it does not have is in not_in_libc_a too."""
    names = [("member", name, members) for name in one["not_linked"]] + [("function", name, functions) for name in one["not_referred_to"]]
    listed, absent = {name for _, name, _ in names}, one.get("not_in_libc_a", [])
    return [f"{one['id']}: libc.a has no {kind} {name}, and the record does not say so"
            for kind, name, has in names if name not in has and name not in absent] + [
        f"{one['id']}: the record says that libc.a has no {name}, and it has" for name in absent if name in members | functions] + [
        f"{one['id']}: not_in_libc_a has {name}, and neither of the two lists has it" for name in absent if name not in listed]


def open_entries(entry, directory, linker, members):
    """The entries on the C library's security that have no fix, once what the
    record says of each holds for this link: these members are not linked,
    nothing linked refers to these functions, and this libc.a has each of
    them, or the record says that it has not. None: nobody has asked."""
    if entry["open"] is None:
        return None
    # The members' names too: one of them may be a function's
    symbols = {name for one in entry["open"] for name in (*one["not_referred_to"], *one["not_linked"])}
    found, has = recipe.references(ROOT, linker, directory, sorted({CONTROL, *symbols}))
    if not found[CONTROL]:
        raise Refused(f"the linker does not say what refers to {CONTROL}, so its silence on others says nothing")
    there = _members(directory)
    problems = [problem for one in entry["open"] for problem in _unknown_names(one, there, has)]
    problems += [f"{one['id']}: the record says that {member} is not linked, and it is"
                for one in entry["open"] for member in one["not_linked"] if member in members]
    problems += [f"{one['id']}: the record says that nothing linked refers to {symbol}, and this does: {', '.join(found[symbol])}"
                 for one in entry["open"] for symbol in one["not_referred_to"] if found[symbol]]
    if problems:
        raise Refused("\n".join(problems))
    return [{key: one[key] for key in ("id", "about", "fixed_by_glibc", "accepted")} for one in entry["open"]]
