"""Makes the directory a command runs in, and compares it before and after."""

import dataclasses
import hashlib
import os
import shutil
import stat
import tempfile

from .text import repeated, shown, unescape


@dataclasses.dataclass(frozen=True)
class Entry:
    """What one name in the directory is: the file itself, by its device and
    inode, and what it holds."""
    kind: str
    identity: tuple
    mode: int
    content: str


_KINDS = {stat.S_IFREG: "a regular file", stat.S_IFDIR: "a directory", stat.S_IFLNK: "a symbolic link",
          stat.S_IFIFO: "a FIFO", stat.S_IFSOCK: "a socket"}
# What the runner needs of a directory to read it and to work in it.
_OWNER = stat.S_IRWXU


class Gone(Exception):
    """A step took the directory away, or put something else in its place."""


class Directory:
    """A fresh directory that is removed at the end of a `with`. What a step
    puts in its place is not the runner's, and is not touched."""

    def __enter__(self):
        self.path = os.fsencode(tempfile.mkdtemp(prefix="vertex-conformance-"))
        self.identity = _entry(self.path).identity
        return self

    def is_there(self):
        return os.path.lexists(self.path) and _entry(self.path).identity == self.identity

    def __exit__(self, *_):
        if not self.is_there():
            return
        os.chmod(self.path, 0o700)
        for parent, names, _ in os.walk(self.path):
            for name in names:
                path = os.path.join(parent, name)
                if not os.path.islink(path):
                    os.chmod(path, 0o700)
        shutil.rmtree(self.path)

    def join(self, name):
        """The path of a name in the directory."""
        return os.path.join(self.path, name)

    def write(self, name, data):
        """Makes a file with that content."""
        with open(self.join(name), "xb") as file:
            file.write(data)
        os.chmod(self.join(name), 0o644)

    def make(self, line):
        """Makes what one `make` line of a fixture says."""
        kind, _, rest = line.partition(" ")
        first, _, second = rest.partition(" ")
        path = self.join(unescape(first))
        if kind == "file":
            self.write(unescape(first), unescape(second))
        elif kind == "append":
            with open(path, "r+b") as file:
                file.seek(0, os.SEEK_END)
                file.write(repeated(second))
        elif kind == "directory":
            os.mkdir(path)
        elif kind == "symlink":
            os.symlink(unescape(second), path)
        elif kind == "hardlink":
            os.link(self.join(unescape(second)), path)
        elif kind == "fifo":
            os.mkfifo(path)
        elif kind == "socket":
            os.mknod(path, stat.S_IFSOCK | 0o600)
        elif kind == "mode":
            os.chmod(path, int(second, 8))
        else:
            raise ValueError(f"nothing is made by `{line}`")

    def entries(self):
        """The directory itself, as `.`, and every entry under it, by its
        path from there. A directory whose mode keeps its owner out is opened
        for the time of the reading."""
        if not self.is_there():
            raise Gone
        found, opened = {b".": _entry(self.path)}, []
        waiting = [(self.path, found[b"."].mode)]
        try:
            while waiting:
                parent, mode = waiting.pop()
                if mode & _OWNER != _OWNER:
                    os.chmod(parent, mode | _OWNER)
                    opened.append((parent, mode))
                for name in os.listdir(parent):
                    path = os.path.join(parent, name)
                    entry = found[os.path.relpath(path, self.path)] = _entry(path)
                    if entry.kind == _KINDS[stat.S_IFDIR]:
                        waiting.append((path, entry.mode))
        finally:
            for path, mode in reversed(opened):
                os.chmod(path, mode)
        return found

    def changes(self, before, expected=()):
        """What differs from an earlier reading, in words. The directory
        itself then gets the mode it had, so that the next step finds it as
        this one did, and the runner can work in it."""
        after = self.entries()
        os.chmod(self.path, before[b"."].mode)
        return changes(before, after, expected)


def _entry(path):
    status = os.lstat(path)
    kind = _KINDS.get(stat.S_IFMT(status.st_mode), "another kind of file")
    content = ""
    if stat.S_ISLNK(status.st_mode):
        content = f"a link to {shown(os.readlink(path))}"
    elif stat.S_ISREG(status.st_mode):
        content = f"{status.st_size} bytes, written at {status.st_mtime_ns}, {_digest(path)}"
    return Entry(kind, (status.st_dev, status.st_ino), stat.S_IMODE(status.st_mode), content)


def _digest(path):
    try:
        with open(path, "rb") as file:
            return hashlib.file_digest(file, "sha256").hexdigest()
    except PermissionError:
        return "not readable"


def changes(before, after, expected=()):
    """What differs between two readings of a directory, in words. The names
    in `expected` may differ."""
    said = []
    for name in sorted(before.keys() | after.keys()):
        if name in expected or before.get(name) == after.get(name):
            continue
        if name not in before:
            said.append(f"{shown(name)}: new, {after[name].kind}")
        elif name not in after:
            said.append(f"{shown(name)}: gone")
        else:
            said.append(f"{shown(name)}: {_difference(before[name], after[name])}")
    return said


def _difference(before, after):
    if before.kind != after.kind:
        return f"was {before.kind}, is {after.kind}"
    if before.identity != after.identity:
        return "another file under the same name"
    if before.mode != after.mode:
        return f"its mode was {before.mode:04o}, is {after.mode:04o}"
    return f"it held {before.content}; it holds {after.content}"
