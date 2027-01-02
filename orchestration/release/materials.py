"""What a release has beside the executable's archive, so that whoever has
the executable can change the C library in it and link it again (LGPL 2.1,
section 6): the C library's own source files, Vertex's source at the commit,
and the inputs of the link. Those hold GCC's runtime files as they are, so
GCC's source is beside them too.

docs/release/c-library.json is the record of the C library. For each version
that may be linked it has the SHA-256 of each file that the linker may take
from its package, those of its source files, taken from the distribution's
signed index, and the entries on its security that have no fix. A version that
is not there is refused: somebody adds it first, in a change that is reviewed.
The entry of the newest release's version stays, also when the distribution has
moved on, until a newer release is out: the daily look asks about that version,
by the record on main. docs/release/gcc.json has the same of the packages of
GCC's runtime files, without entries.
"""

import datetime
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
NOT_AFFECTED = "not affected"
# What the release's text says of an open entry, and so what its acceptance is given for
GIVEN_FOR = ("about", "fixed_by_glibc", "assessment")


def may_be_made(out):
    """Refuses a directory that is there already or in the checkout."""
    if out.exists() or out.is_symlink():
        raise Refused(f"{out}: it is there already")
    if not out.parent.is_dir():
        raise Refused(f"{out.parent} is not a directory")
    if out.parent.resolve().is_relative_to(ROOT):
        raise Refused(f"{out} is inside the checkout")


def read(path):
    """One of the RECORDS. What stands twice in it is refused: one of the two
    would count, and whoever reads the file may stop at the other (MT-32 and
    MT-35). So is what could make two lines of one where it is printed."""
    name = path.relative_to(ROOT)

    def once(pairs):
        one = dict(pairs)
        for key in _twice([key for key, _ in pairs]):
            raise Refused(f"{name}: the key {json.dumps(key)} stands twice" + (f" in {one['id']}" if "id" in one else ""))
        return one

    known = json.loads(path.read_text(encoding="utf-8"), object_pairs_hook=once)
    versions, packaged = known["versions"], [one["package"] for one in known["versions"]]
    problems = [f"{again} stands twice" for again in _twice([one["version"] for one in versions if "version" in one])
                or _twice([f"{one['name']} {one['version']}" for one in packaged])]
    for version in versions:
        entries = version.get("open") or ()
        problems += _not_lines(version) or [f"{entry} stands twice for {version['version']}" for entry in _twice([one["id"] for one in entries])]
    if problems:
        raise Refused("\n".join(f"{name}: {problem}" for problem in problems))
    return known


def _not_lines(version):
    """What the release's text, the gate or the daily look prints of a
    version's open entries, and is not one line: with a line end in it, a line
    of one entry looked like one of another (finding MT-36)."""
    said = [(version["version"], "open_asked", version.get("open_asked"))] if "version" in version else []
    for one in version.get("open") or ():
        name = one["id"] if _is_line(one["id"]) else json.dumps(one["id"])
        said += [(name, key, value) for part in (one, one.get("assessment") or {}) for key, value in part.items()
                 if key in ("id", "about", "fixed_by_glibc", "result", "a_candidate_shows")]
    return [f'{name}: "{key}" is not one line of text without "<"' for name, key, value in said if value is not None and not _is_line(value)]


def _is_line(text):
    """Without `<` too: a tag such as <br> ends a line where Markdown is displayed."""
    return isinstance(text, str) and text.isprintable() and "<" not in text


def _twice(names):
    return [name for number, name in enumerate(names) if name in names[:number]]


def record():
    return read(RECORD)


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
    entries = [one["package"] for path in RECORDS for one in read(path)["versions"]]
    linked = {(one["name"], one["version"]): one["linked"] for one in entries}
    problems = []
    for path, package in sorted(taken.items()):
        known, digest = linked.get((package.name, package.version), {}).get(path.name), sha256(path)
        if digest != known:
            reason = f"its SHA-256 is not the one on record, and is {digest}" if known else "no record has its SHA-256"
            problems.append(f"{path}, of the package {package.name} {package.version}: {reason}")
    if problems:
        raise Refused("\n".join(problems))


def _owned(name):
    """The archive of that name that `cc` takes for a static link, and its package."""
    done = subprocess.run(["cc", f"-print-file-name={name}"], stdin=subprocess.DEVNULL, capture_output=True, text=True, check=False)
    archive = pathlib.Path(done.stdout.strip())
    if done.returncode != 0 or not archive.is_absolute() or not archive.is_file():
        raise Refused(f"cc finds no {name}: {(done.stdout + done.stderr).strip()}")
    return archive, packages.owner(str(archive.resolve()))


def installed():
    """The package of the C library that `cc` takes for a static link."""
    (archive, package), known = _owned("libc.a"), record()
    if package is None or (package.name, package.source) != (known["package"], known["source"]):
        raise Refused(f"{archive} is not of the package {known['package']}: {package}")
    return package


def gcc():
    """The package of GCC's runtime files that `cc` takes, and the source
    package it is built from, with its files, by the record."""
    _, package = _owned("libgcc.a")
    for one in read(RECORDS[1])["versions"]:
        if package and (one["package"]["name"], one["package"]["version"]) == (package.name, package.version):
            source = one["source"]
            if (source["name"], source["version"]) != (package.source, package.source_version):
                raise Refused(f"gcc.json has the source {source['name']} {source['version']}, and {package.name} is built from {package.source} {package.source_version}")
            return package, source
    raise Refused(f"{RECORDS[1].relative_to(ROOT)} has no record of {f'{package.name} {package.version}' if package else 'a libgcc.a of no package'}")


def sources(entry, gccs):
    """The two source packages whose files a release has."""
    return {"name": "glibc", "version": entry["version"], "files": entry["files"]}, gccs


def source_files(directory, needed):
    """Refuses a directory that does not hold the files of each of the needed
    source packages, as on record, or that holds another."""
    if not directory.is_dir():
        raise Refused(f"{directory} is not a directory")
    if other := sorted({path.name for path in directory.iterdir()} - {one["file"] for source in needed for one in source["files"]}):
        names = " or ".join(f"{source['name']} {source['version']}" for source in needed)
        raise Refused("\n".join(f"{name}: not a source file of {names}" for name in other))
    for source in needed:
        source_files_are(directory, source)


def source_files_are(directory, source):
    """Refuses unless each file of a source package is in `directory`, and the
    description among them names the rest."""
    digests, problems = {one["file"]: one["sha256"] for one in source["files"]}, []
    for name, digest in digests.items():
        if not (directory / name).is_file():
            problems.append(f"{name}: it is not there")
        elif sha256(directory / name) != digest:
            problems.append(f"{name}: its SHA-256 is not the one on record")
    if problems:
        raise Refused("\n".join(problems))
    _described(directory, digests, source["name"], source["version"])


def _described(directory, digests, source, version):
    """The .dsc is what Ubuntu's uploader signed: it names the version, and
    each other file, so also every patch, by its SHA-256."""
    [name] = [name for name in digests if name.endswith(".dsc")]
    text = (directory / name).read_text(encoding="utf-8")
    if re.findall(r"^(?:Source|Version): (.*)$", text, re.M) != [source, version]:
        raise Refused(f"{name}: is not of {source} {version}")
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
    git's usual ones, whatever tar.umask says. No list outside the checkout
    hides an added file (core.excludesFile), and a changed mode is a change
    (core.fileMode). Of the caller's variables git gets two: GIT_DIR and
    others like it would name another repository."""
    environment = {name: os.environ[name] for name in ("PATH", "HOME") if name in os.environ} | {"LC_ALL": "C"}
    settings = [word for one in ("core.fsmonitor=false", "core.fileMode=true", "core.excludesFile=/dev/null", "tar.umask=0002") for word in ("-c", one)]
    done = subprocess.run(["git", "--no-replace-objects", *settings, *words], cwd=ROOT, env=environment, stdin=subprocess.DEVNULL, capture_output=True, check=False)
    if done.returncode != 0:
        raise Refused(f"git {words[0]} gives status {done.returncode}: {done.stderr.decode(errors='backslashreplace').strip()}")
    return done.stdout


def of_this_checkout():
    """Refuses when git speaks of another checkout than the one that these
    commands are in: core.worktree can name one, in two configurations."""
    said = git("rev-parse", "--show-toplevel").removesuffix(b"\n")
    if os.path.realpath(said) != os.path.realpath(os.fsencode(ROOT)):
        raise Refused(f"git speaks of {os.fsdecode(said)!r}, and this checkout is {str(ROOT)!r}")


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


def put(archive, name, contents, time):
    """Writes files into the directory `name` of a tar archive: of each the
    name there, the bytes and the mode. Nothing else tells who made it."""
    for inside, data, mode in contents:
        entry = tarfile.TarInfo(f"{name}/{inside}")
        entry.size, entry.mode, entry.mtime = len(data), mode, time
        archive.addfile(entry, io.BytesIO(data))


def gcc_source(directory, source, path, time):
    """Writes the files of GCC's source package to `path`, one tar archive:
    GitHub gives a file whose name has a `~` another name. They are read from
    there again."""
    with tarfile.open(path, "x", format=tarfile.USTAR_FORMAT) as archive:
        put(archive, path.stem, ((one["file"], (directory / one["file"]).read_bytes(), 0o644) for one in source["files"]), time)
    with tarfile.open(path) as archive:
        for one in source["files"]:
            if hashlib.file_digest(archive.extractfile(f"{path.stem}/{one['file']}"), "sha256").hexdigest() != one["sha256"]:
                raise Refused(f"{one['file']}: its SHA-256 is not the one on record")


def link_inputs(pack, path, papers, time):
    """Writes the pack of the link's inputs to `path`, compressed, with the
    notices and the licence texts in its directory: whoever has that file
    alone has them too."""
    with tarfile.open(pack, "a") as archive:
        if there := {f"{pack.stem}/{inside}" for inside, _, _ in papers} & set(archive.getnames()):
            raise Refused("\n".join(f"{name}: it is in the link's inputs already" for name in sorted(there)))
        put(archive, pack.stem, papers, time)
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


def not_assessed(one):
    """What is wrong with the assessment of an open entry, or None. That it is
    `not affected` is for a candidate to show, of its own executable."""
    assessment = one.get("assessment") or {}
    if not assessment.get("result"):
        return "there is no assessment of it on record"
    if assessment["result"] == NOT_AFFECTED:
        return f"the record calls it {NOT_AFFECTED}, and only a candidate can show that"
    if assessment["a_candidate_shows"] and not (one["not_linked"] and one["not_referred_to"]):
        return f"a candidate is to show that it is {assessment['a_candidate_shows']}, and the record does not name both members and functions"
    return None


def acceptance(one):
    """The words in which the owner accepted an open entry that is assessed,
    with the day, or None; and why an acceptance on record counts for nothing.
    It is by the entry's name, and for what the release's text says of it:
    nobody has accepted what that says since (findings CW-14 and MT-25). The
    names that a candidate looks for are not in that text and no part of it.
    The words are one line, or one acceptance could print as two (MT-31).
    Whether they say yes is for the reviewer who reads them."""
    given = one["accepted"]
    if not given:
        return None, ""
    if not isinstance(given, dict) or not isinstance(given.get("given_for"), dict):
        return None, "the acceptance on record does not say what it was given for"
    words, day = given.get("words"), given.get("day")
    if not isinstance(words, str) or not re.search(rf"(?<![\w-]){re.escape(one['id'])}(?![\w-])", words):
        return None, "the words of the acceptance on record do not name the entry"
    if not _is_line(words):
        return None, 'the words of the acceptance on record are not one line of text without "<"'
    if not _is_day(day):
        return None, "the acceptance on record has no day"
    if given["given_for"] != {key: one[key] for key in GIVEN_FOR}:
        return None, "the acceptance was given for another assessment"
    return f"{words} ({day})", ""


def _is_day(text):
    try:
        return datetime.date.fromisoformat(text).isoformat() == text
    except (TypeError, ValueError):
        return False


def _assessed(one):
    """An entry for the manifest, once what the record says holds: what it
    comes to for this executable, and the names that were looked for."""
    shown = {key: one.get(key, []) for key in ("not_linked", "not_referred_to", "not_in_libc_a")}
    return {**{key: one[key] for key in ("id", "about", "fixed_by_glibc")},
            "assessment": one["assessment"]["a_candidate_shows"] or one["assessment"]["result"], "shown": shown, "accepted": acceptance(one)[0]}


def open_entries(entry, directory, linker, members):
    """The entries on the C library's security that have no fix, once what the
    record says of each holds for this link: these members are not linked,
    nothing linked refers to these functions, and this libc.a has each of
    them, or the record says that it has not. None: nobody has asked."""
    if entry["open"] is None:
        return None
    if problems := [f"{one['id']}: {problem}" for one in entry["open"] if (problem := not_assessed(one))]:
        raise Refused("\n".join(problems))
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
    return [_assessed(one) for one in entry["open"]]
