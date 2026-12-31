"""What a release has beside the executable's archive, so that whoever has
the executable can change the C library in it and link it again (LGPL 2.1,
section 6): the C library's own source files, Vertex's source at the commit,
and the inputs of the link.

docs/release/c-library.json is the record of the C library. For each version
that may be linked it has the SHA-256 of its libc.a, those of its source
files, taken from the distribution's signed index, and the entries on its
security that have no fix. A version that is not there is refused: somebody
adds it first, in a change that is reviewed. The entry of the newest release's
version stays, also when the distribution has moved on, until a newer release
is out: the daily look asks about that version, by the record on main.
"""

import gzip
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
    asked: git takes its word for which files have changed."""
    done = subprocess.run(["git", "-c", "core.fsmonitor=false", *words], cwd=ROOT, stdin=subprocess.DEVNULL, capture_output=True, check=False)
    if done.returncode != 0:
        raise Refused(f"git {words[0]} gives status {done.returncode}: {done.stderr.decode(errors='backslashreplace').strip()}")
    return done.stdout


def vertex_source(commit, name, path, time):
    """Writes the commit's files, all of them, as a tar archive to `path`."""
    data = git("archive", "--format=tar", f"--prefix={name}/", commit)
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        held = {entry.name for entry in archive if not entry.isdir()}
    files = git("ls-tree", "-r", "-z", "--name-only", commit).decode().split("\0")[:-1]
    if other := held ^ {f"{name}/{file}" for file in files}:  # .gitattributes can leave a file out
        raise Refused(f"git archive gives other files than the commit has: {', '.join(sorted(other))}")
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


def open_entries(entry, directory, linker, members):
    """The entries on the C library's security that have no fix, once what the
    record says of each holds for this link: these members are not linked, and
    nothing linked refers to these functions. None: nobody has asked."""
    if entry["open"] is None:
        return None
    symbols = {symbol for one in entry["open"] for symbol in one["not_referred_to"]}
    found = recipe.references(ROOT, linker, directory, sorted({CONTROL, *symbols}))
    if not found[CONTROL]:
        raise Refused(f"the linker does not say what refers to {CONTROL}, so its silence on others says nothing")
    problems = [f"{one['id']}: the record says that {member} is not linked, and it is"
                for one in entry["open"] for member in one["not_linked"] if member in members]
    problems += [f"{one['id']}: the record says that nothing linked refers to {symbol}, and this does: {', '.join(found[symbol])}"
                 for one in entry["open"] for symbol in one["not_referred_to"] if found[symbol]]
    if problems:
        raise Refused("\n".join(problems))
    return [{key: one[key] for key in ("id", "about", "fixed_by_glibc", "accepted")} for one in entry["open"]]
