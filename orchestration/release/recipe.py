"""Runs the release recipe, orchestration/release-build.sh, and reads what it
says. The recipe alone knows how the official command is built; nothing here
adds a flag to the file that is published.
"""

import os
import pathlib
import re
import shlex
import shutil
import subprocess

# Where the recipe builds the command, and where it builds the command's tests
BUILT = ("target/x86_64-unknown-linux-gnu/release", "target/debug")
FIELDS = ("executable", "sha-256", "revision", "profile", "toolchain", "linker", "C library", "flags", "check")


class Failed(Exception):
    """The recipe failed, or says something else than it does today."""


def run(root, *arguments, path=None):
    """What the recipe says on standard output. It asks Git too, and no
    variable of the caller's leads it to another repository."""
    environment = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")} | ({"PATH": path} if path else {})
    return _limited(root, root, environment, str(root / "orchestration/release-build.sh"), *arguments)


def relink(root, linker, directory):
    """Links from an unpacked pack of the link's inputs, and from nothing
    else. Returns what the linker says: a line for each file, and for each
    member of an archive, that it takes."""
    return _limited(root, directory, dict(os.environ), str(linker), "@response.txt", "--trace")


def references(root, linker, directory, symbols):
    """Which linked files, or members of archives, refer to each symbol, and
    which of the symbols libc.a has: of a name that it does not know, the
    linker says nothing. It takes a link of its own, whose result nobody
    wants: asking for a symbol puts it into the file. For that the linker
    names itself, `<internal>`."""
    said = _limited(root, directory, dict(os.environ), str(linker), "@response.txt", "-o", "asked", *(f"--trace-symbol={one}" for one in symbols))
    lines = re.findall(r"^(.+): reference to (\S+)$", said, re.M)
    has = set(re.findall(r"^(?:.*/)?libc\.a\(.+\): (?:lazy )?definition of (\S+)$", said, re.M))
    return {symbol: [pathlib.PurePath(file).name for file, name in lines if name == symbol and file != "<internal>"] for symbol in symbols}, has


def _limited(root, directory, environment, command, *arguments):
    """What a command says on standard output, under orchestration/capped."""
    done = subprocess.run([str(root / "orchestration/capped"), command, *arguments], cwd=directory, stdin=subprocess.DEVNULL,
                          capture_output=True, text=True, errors="backslashreplace", env=environment, check=False)
    if done.returncode != 0:
        end = "\n".join((done.stdout + done.stderr).splitlines()[-40:])
        raise Failed(f"{' '.join((pathlib.PurePath(command).name, *arguments))} gives status {done.returncode}:\n{end}")
    return done.stdout


def emptied(root):
    """Removes what earlier builds left where the recipe builds. Cargo goes by
    the files' times: what it built from another state of the sources it takes
    for the commit's, when a file was put back with its time (issue #137). The
    recipe removes the first of the two itself since then, and this stays as a
    second safeguard. Nobody else removes the other, of its --test."""
    places = [root / name for name in BUILT]
    for place in places:
        if place.resolve() != root.resolve() / place.relative_to(root):
            raise Failed(f"{place}: it is reached by a link, and what earlier builds left there is not removed")
    for place in places:
        if place.exists():
            shutil.rmtree(place)


def unsteered(root):
    """Fails when there is a configuration of Cargo's or a toolchain file
    outside the commit that can change what is built. Cargo reads its
    configuration in CARGO_HOME and in each directory from the checkout
    upwards, and rustup looks there for a toolchain file; nothing that the
    recipe prints would show it. The variables that can do the same
    (RUSTFLAGS, CARGO_PROFILE_..., RUSTC_WRAPPER and the like) do not get
    through the recipe."""
    home = root / (os.environ.get("CARGO_HOME") or pathlib.Path.home() / ".cargo")
    upwards = [directory / name for directory in (root, *root.parents)
               for name in (".cargo/config.toml", ".cargo/config", "rust-toolchain.toml", "rust-toolchain")]
    for path in (home / "config.toml", home / "config", *upwards):
        if os.path.lexists(path):
            raise Failed(f"{path}: it can steer the build, and is no part of the commit")


def build(root, path=None):
    """Builds the command once. Returns the recipe's lines by their names."""
    unsteered(root)
    said = {}
    for line in run(root, path=path).splitlines():
        name, colon, value = line.partition(": ")
        if name not in FIELDS or not colon or name in said:
            raise Failed(f"release-build.sh says a line that is not known here: {line}")
        said[name] = value
    if missing := [name for name in FIELDS if name not in said]:
        raise Failed(f"release-build.sh does not say: {', '.join(missing)}")
    return said


def link(root, scratch, pack=None):
    """Builds it again with the linker's list of files switched on, which
    changes nothing in the file. Returns the recipe's lines, and the list.
    At `pack`, when it is given, the linker writes a tar archive of all its
    inputs with the words it was started with (LLD's --reproduce).

    The recipe takes `cc` from PATH, so another one goes before it there."""
    compiler = shutil.which("cc")
    if compiler is None:
        raise Failed("there is no cc on PATH")
    listed, wrapper = scratch / "linked.d", scratch / "bin/cc"
    wrapper.parent.mkdir()
    real = shlex.quote(str(pathlib.Path(compiler).absolute()))
    options = [f"--dependency-file={listed}", *([f"--reproduce={pack}"] if pack else [])]
    added = " ".join(f"-Xlinker {shlex.quote(option)}" for option in options)
    wrapper.write_text(f"""#!/bin/sh
case " $* " in *" -print-"*) exec {real} "$@" ;; esac
if [ -e {shlex.quote(str(listed))} ]; then echo "cc: a second link in one build" >&2; exit 1; fi
exec {real} "$@" {added}
""", encoding="utf-8")
    wrapper.chmod(0o755)
    said = build(root, path=f"{wrapper.parent}:{os.environ['PATH']}")
    if not listed.is_file():
        raise Failed("the linker wrote no list of the files it opened")
    if pack and not pack.is_file():
        raise Failed("the linker wrote no pack of its inputs")
    return said, listed.read_text(encoding="utf-8")


def c_library(said):
    """The banner, the path and the SHA-256 of the C library's archive, from
    the recipe's line."""
    line = re.fullmatch(r"(GNU C Library \(.*\) .*); (/.*), sha-256 ([0-9a-f]{64})", said["C library"])
    if line is None:
        raise Failed(f"release-build.sh names the C library in other words: {said['C library']}")
    return line[1], line[2], line[3]
