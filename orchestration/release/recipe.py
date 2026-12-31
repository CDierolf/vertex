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

FIELDS = ("executable", "sha-256", "revision", "profile", "toolchain", "linker", "C library", "flags", "check")


class Failed(Exception):
    """The recipe failed, or says something else than it does today."""


def run(root, *arguments, path=None):
    """What the recipe says on standard output, under orchestration/capped."""
    command = [str(root / "orchestration/capped"), str(root / "orchestration/release-build.sh"), *arguments]
    environment = dict(os.environ) if path is None else {**os.environ, "PATH": path}
    done = subprocess.run(command, cwd=root, stdin=subprocess.DEVNULL, capture_output=True, text=True,
                          errors="backslashreplace", env=environment, check=False)
    if done.returncode != 0:
        end = "\n".join((done.stdout + done.stderr).splitlines()[-40:])
        raise Failed(f"{' '.join(('release-build.sh', *arguments))} gives status {done.returncode}:\n{end}")
    return done.stdout


def unsteered(root):
    """Fails when there is a file outside the commit that can change what is
    built. Cargo reads its configuration in CARGO_HOME and in each directory
    from the checkout upwards, and rustup looks there for a toolchain file;
    nothing that the recipe prints would show it. The variables that can do
    the same (RUSTFLAGS, CARGO_PROFILE_..., RUSTC_WRAPPER and the like) do
    not get through the recipe."""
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


def link(root, scratch):
    """Builds it again with the linker's list of files switched on, which
    changes nothing in the file. Returns the recipe's lines, and the list.

    The recipe takes `cc` from PATH, so another one goes before it there."""
    compiler = shutil.which("cc")
    if compiler is None:
        raise Failed("there is no cc on PATH")
    listed, wrapper = scratch / "linked.d", scratch / "bin/cc"
    wrapper.parent.mkdir()
    real = shlex.quote(str(pathlib.Path(compiler).absolute()))
    wrapper.write_text(f"""#!/bin/sh
case " $* " in *" -print-"*) exec {real} "$@" ;; esac
if [ -e {shlex.quote(str(listed))} ]; then echo "cc: a second link in one build" >&2; exit 1; fi
exec {real} "$@" -Xlinker --dependency-file={shlex.quote(str(listed))}
""", encoding="utf-8")
    wrapper.chmod(0o755)
    said = build(root, path=f"{wrapper.parent}:{os.environ['PATH']}")
    if not listed.is_file():
        raise Failed("the linker wrote no list of the files it opened")
    return said, listed.read_text(encoding="utf-8")


def c_library(said):
    """The banner, the path and the SHA-256 of the C library's archive, from
    the recipe's line."""
    line = re.fullmatch(r"(GNU C Library \(.*\) .*); (/.*), sha-256 ([0-9a-f]{64})", said["C library"])
    if line is None:
        raise Failed(f"release-build.sh names the C library in other words: {said['C library']}")
    return line[1], line[2], line[3]
