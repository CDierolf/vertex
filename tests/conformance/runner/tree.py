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


class Directory:
    """A fresh directory that is removed at the end of a `with`."""

    def __enter__(self):
        self.path = os.fsencode(tempfile.mkdtemp(prefix="vertex-conformance-"))
        return self

    def __exit__(self, *_):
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
        path from there."""
        found = {b".": _entry(self.path)}
        for parent, directories, files in os.walk(self.path):
            for name in directories + files:
                path = os.path.join(parent, name)
                found[os.path.relpath(path, self.path)] = _entry(path)
        return found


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
