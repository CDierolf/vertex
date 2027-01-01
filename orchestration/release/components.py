"""Whether every file that the linker opened for the release build belongs to
a component that docs/release/components.json names, with its licence texts.

    orchestration/capped python3 -I orchestration/release/components.py

It links the release build once more with the linker's own list of files
switched on (`ld.lld --dependency-file`), and prints each component with its
version. That list has every archive that was opened, also one from which no
code was taken: code of a crate can have been inlined into another one, and
no map of the link shows that. Exit status: 0; 1 when a file is not on the
list, or the list and the texts do not agree.

A file is known by the place it comes from, not by its name alone:
  checkout   built under target/ of this checkout, with a name of Vertex's
  toolchain  in the Rust toolchain's library, with the name and the SHA-256
             that the list has. Another toolchain needs another list
  package    installed by a package that the list names. Its version is read
             from the host, since the release's host decides it. Whether the
             file is the archive's own is asked for a release alone, by
             candidate.py
"""

import dataclasses
import fnmatch
import hashlib
import json
import pathlib
import re
import subprocess
import sys
import tempfile
import tomllib

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import packages  # noqa: E402  (Python runs with -I, which leaves this directory out)
import recipe  # noqa: E402

ROOT = HERE.parents[1]
MATERIALS = ROOT / "docs/release"


class Refused(Exception):
    """Each line is one reason why this link may not be released."""


@dataclasses.dataclass(frozen=True)
class Found:
    """A component of the list, as it is in one link."""
    name: str
    version: str | None  # None: Vertex, whose version is the release's own
    licence: str
    texts: tuple
    files: tuple
    package: packages.Package | None
    taken: dict  # each file that was opened, and its package or None


def read(materials=MATERIALS):
    """The list, and the bytes of every text on it, once each is there with
    its SHA-256. Use those bytes: the file can be another one by then."""
    listing = json.loads((materials / "components.json").read_text(encoding="utf-8"))
    problems, texts = [], {}
    for text in (text for one in listing["components"] for text in one["texts"]):
        path = materials / text["file"]
        if not path.is_file():
            problems.append(f"{text['file']}: it is not there")
            continue
        texts[text["file"]] = path.read_bytes()
        if hashlib.sha256(texts[text["file"]]).hexdigest() != text["sha256"]:
            problems.append(f"{text['file']}: its SHA-256 is not the one on the list")
    if problems:
        raise Refused("\n".join(problems))
    return listing, texts


def linked(text):
    """The output and the files of the first rule of the linker's list."""
    rule = text.replace("\\\n", " ").partition("\n")[0]
    words = [re.sub(r"\\([ #\\])", r"\1", word).replace("$$", "$") for word in re.findall(r"(?:\\.|[^\s\\])+", rule)]
    if len(words) < 2 or not words[0].endswith(":") or not all(word.startswith("/") for word in words):
        raise Refused("the linker's list of files cannot be read")
    return words[0].removesuffix(":"), words[1:]


def check(files, listing, target, toolchain, owner):
    """The components that the files belong to, in the list's order. `owner`
    gives the package of a path, or None."""
    problems, taken = [], {}
    for path in map(pathlib.Path, files):
        try:
            component, package = _component(path, listing["components"], target, toolchain, owner)
        except Refused as reason:
            problems.append(f"{path}: {reason}")
            continue
        taken.setdefault(component["name"], {})[path.resolve()] = package
    if not problems:
        problems = [f"{one['name']}: on the list, and no file of it was linked"
                    for one in listing["components"] if one["name"] not in taken]
    found = []
    for one in listing["components"] if not problems else ():
        try:
            found.append(_found(one, taken[one["name"]]))
        except Refused as reason:
            problems.append(f"{one['name']}: {reason}")
    if problems:
        raise Refused("\n".join(problems))
    return found


def _component(path, listed, target, toolchain, owner):
    path = path.resolve()
    if path.is_relative_to(target):  # rustc removes its own objects after the link
        return _by_name(path, listed, "checkout", "built in the checkout"), None
    if not path.is_file():
        raise Refused("it is not there")
    if path.is_relative_to(toolchain):
        one = _by_name(path, listed, "toolchain", "of the toolchain")
        if sha256(path) != one["files"][path.name]:
            raise Refused("its SHA-256 is not the one on the list")
        return one, None
    package = owner(str(path))
    if package is None:
        raise Refused("it belongs to no package")
    of_it = [one for one in listed if package.name in one.get("packages", ())]
    if not of_it:
        raise Refused(f"the package {package.name} is not on the list")
    return _by_name(path, of_it, "package", f"of the package {package.name}"), package


def _by_name(path, listed, place, words):
    for one in listed:
        if one["from"] == place and any(fnmatch.fnmatchcase(path.name, name) for name in one["files"]):
            return one
    raise Refused(f"no component {words} has this file")


def _found(one, taken):
    versions = sorted({package.version for package in taken.values() if package})
    if len(versions) > 1:
        raise Refused(f"its files are of {' and '.join(versions)}")
    version = versions[0] if versions else one.get("version")
    texts = [text["file"] for text in one["texts"] if text.get("version") in (None, version and upstream(version))]
    if any("version" in text for text in one["texts"]) and not any(
            text.get("version") == upstream(version) for text in one["texts"]):
        raise Refused(f"no licence text on the list is for version {upstream(version)}")
    return Found(one["name"], version, one["licence"], tuple(texts), tuple(sorted({path.name for path in taken})),
                 next(iter(taken.values())), taken)


def upstream(version):
    """A package's version without its epoch and the distribution's part."""
    return version.partition(":")[2 if ":" in version else 0].rpartition("-")[0 if "-" in version else 2]


def toolchain_library(root):
    """Where the Rust toolchain in use keeps the archives of its library."""
    done = subprocess.run(["rustc", "--print", "target-libdir", "--target", "x86_64-unknown-linux-gnu"],
                          cwd=root, stdin=subprocess.DEVNULL, capture_output=True, text=True, check=False)
    if done.returncode != 0 or not done.stdout.startswith("/"):
        raise recipe.Failed(f"rustc does not say where its library is: {done.stderr.strip()}")
    return pathlib.Path(done.stdout.rstrip("\n")).resolve()


def of_release(root, scratch, listing, pack=None):
    """Links the release build again. Returns what the recipe says of it, the
    files the linker opened, and their components. `pack` is recipe.link's."""
    said, text = recipe.link(root, scratch, pack)
    output, files = linked(text)
    if pathlib.PurePath(output).name != "vertex":
        raise Refused(f"the linker's list is of another file: {output}")
    return said, files, check(files, listing, (root / "target").resolve(), toolchain_library(root), packages.owner)


def version_of(root):
    """The version that the workspace's manifest gives Vertex."""
    return tomllib.loads((root / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]


def packages_of(found):
    """The packages the components come from, each once."""
    return list(dict.fromkeys(one.package for one in found if one.package))


def sha256(path):
    with open(path, "rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def main():
    try:
        with tempfile.TemporaryDirectory(prefix="vertex-components-") as scratch:
            said, files, found = of_release(ROOT, pathlib.Path(scratch).resolve(), read()[0])
    except (Refused, recipe.Failed, packages.Unknown, OSError) as reason:
        print(f"components: refused:\n{reason}", file=sys.stderr)
        return 1
    for one in found:
        print(f"component: {one.name} {one.version or version_of(ROOT)}; {one.licence}")
    for package in packages_of(found):
        print(f"package: {package.name} {package.version}; source {package.source} {package.source_version}")
    print(f"C library: {said['C library']}")
    print(f"linked: {len(files)} files of {len(found)} components, all on the list; sha-256 {said['sha-256']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
