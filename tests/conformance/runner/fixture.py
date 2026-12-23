"""Reads the fixture files. Their form is described in `../FIXTURES.md`.

A file that does not have that form is refused with a reason, and so is a
file under the fixtures that belongs to none: nothing is passed over.
"""

import dataclasses
import pathlib
import re

from .text import repeated, unescape

ROOT = pathlib.Path(__file__).resolve().parents[3]
LINE = "line "
# Section 5.2: "A trap is identified by the pair of status 70 and the message."
TRAP_STATUS = 70
TRAP_MESSAGES = (b"vertex: trap: division by zero\n", b"vertex: trap: integer overflow in division\n")
_LISTS = ("why", "open", "generate", "make", "argument")
_COMMON = {"section", "why", "open", "needs", "compiler", "compiler-stdout", "error",
           "program", "program-stdout", "program-stderr"}
_PROGRAM_KEYS = _COMMON | {"source", "generate", "length", "bytes", "errors", "output"}
_CASE_KEYS = _COMMON | {"make", "argument", "umask", "path", "after"}


class Malformed(Exception):
    """A fixture file that does not have the form of `FIXTURES.md`."""


@dataclasses.dataclass(frozen=True)
class Diagnostic:
    """The position and kind of the first header line."""
    line: int
    column: int
    kind: str


@dataclasses.dataclass(frozen=True)
class Ran:
    """What the built program does."""
    status: int
    stdout: bytes
    stderr: bytes

    @property
    def traps(self):
        """Whether the fixture says that the program ends by a trap."""
        return self.status == TRAP_STATUS and self.stderr in TRAP_MESSAGES


@dataclasses.dataclass(frozen=True)
class Program:
    """A `.expect` file with its source."""
    name: str
    section: str
    two_errors: bool
    needs: str | None
    status: int
    error: Diagnostic | None
    ran: Ran | None
    source: bytes

    @property
    def source_name(self):
        """The name under which the source is compiled."""
        return self.name.rpartition("/")[2].encode() + b".vtx"


@dataclasses.dataclass(frozen=True)
class Case:
    """A `.case` file: one command line."""
    name: str
    section: str
    two_errors: bool
    needs: str | None
    status: int
    error: Diagnostic | None
    ran: Ran | None
    make: tuple
    arguments: tuple
    umask: int
    path: bytes
    stdout: str
    executable: bytes | None


def read_all(directory, two_errors=False):
    """Every fixture under `directory`, by name, and every reason why a file
    there is not one. Section 6.2 allows a conformance fixture one error, so
    a directory has only fixtures with two, whose names then begin with its
    own, or none."""
    fixtures, problems, sources, used = [], [], set(), set()
    root = directory.parent if two_errors else directory
    for path in sorted(directory.rglob("*")):
        name = str(path.relative_to(root).with_suffix(""))
        if path.is_dir():
            continue
        if path.suffix == ".vtx":
            sources.add(name)
            continue
        reader = {".expect": _read_program, ".case": _read_case}.get(path.suffix)
        try:
            if reader is None:
                raise Malformed("not a fixture")
            one = reader(name, path)
            if one.two_errors and not two_errors:
                raise Malformed("`errors: 2` keeps it out of the conformance fixtures")
            if two_errors and not one.two_errors:
                raise Malformed("not marked `errors: 2`")
            fixtures.append(one)
            if isinstance(one, Program):
                used.add(name)
        except (Malformed, ValueError, OSError) as reason:
            problems.append(f"{path.relative_to(root)}: {reason}")
    problems += [f"{name}.vtx: a source without an expected result" for name in sorted(sources - used)
                 if not (root / f"{name}.expect").exists()]
    return fixtures, problems


def stated_counts(path):
    """How many fixtures each set of the repository has, by the name of its
    directory: what `counts.txt` says, which is the one place that does."""
    lines = re.fullmatch(r"fixtures: ([0-9]+)\ntwo-errors: ([0-9]+)\n", path.read_text(encoding="utf-8"))
    if not lines:
        raise Malformed("not the two lines `fixtures: NUMBER` and `two-errors: NUMBER`")
    return {"fixtures": int(lines[1]), "two-errors": int(lines[2])}


def _fields(path, known):
    """The keys and values of a file; a key that may repeat has a list."""
    fields = {}
    for number, line in enumerate(path.read_text(encoding="utf-8").removesuffix("\n").split("\n"), 1):
        key, colon, value = line.partition(":")
        if not colon or key not in known:
            raise Malformed(f"line {number}: not a key of this kind of fixture: {line!r}")
        if value and not value.startswith(" "):
            raise Malformed(f"line {number}: no space after the colon")
        if key in _LISTS:
            fields.setdefault(key, []).append(value[1:])
        elif key in fields:
            raise Malformed(f"line {number}: `{key}` is given twice")
        else:
            fields[key] = value[1:]
    for key in ("section", "why", "compiler", "compiler-stdout"):
        if key not in fields:
            raise Malformed(f"`{key}` is missing")
    if not re.fullmatch(r"\d+(\.\d+)?(, \d+(\.\d+)?)*", fields["section"]):
        raise Malformed(f"not a list of sections: {fields['section']!r}")
    return fields


def _common(fields):
    """The expectations that both kinds of fixture have."""
    status = int(fields["compiler"])
    if status not in (0, 1, 2):
        raise Malformed(f"no fixture can expect status {status}")
    if (status == 1) != ("error" in fields):
        raise Malformed("`error` belongs to status 1, and only there")
    error = None
    if status == 1:
        match = re.fullmatch(r"([1-9]\d*):([1-9]\d*) ([a-z-]+)", fields["error"])
        if not match:
            raise Malformed(f"not `LINE:COLUMN KIND`: {fields['error']!r}")
        error = Diagnostic(int(match[1]), int(match[2]), match[3])
    return {"section": fields["section"], "needs": fields.get("needs"), "status": status, "error": error,
            "two_errors": "errors" in fields}


def _ran(fields, built):
    """What the built program does, where one is built."""
    keys = ("program", "program-stdout", "program-stderr")
    for key in keys:
        if (key in fields) != built:
            raise Malformed(f"`{key}` is {'missing' if built else 'given, but nothing is built'}")
    if not built:
        return None
    status = int(fields["program"])
    if not 0 <= status <= 255:
        raise Malformed(f"not an exit status: {status}")
    return Ran(status, _stream(fields["program-stdout"]), _stream(fields["program-stderr"]))


def _stream(value):
    if value == "empty":
        return b""
    if value.startswith(LINE):
        return value.removeprefix(LINE).encode("utf-8") + b"\n"
    raise Malformed(f"neither `empty` nor `line TEXT`: {value!r}")


def _read_program(name, path):
    fields = _fields(path, _PROGRAM_KEYS)
    common = _common(fields)
    if fields["compiler-stdout"] != "empty" or common["status"] == 2:
        raise Malformed("a program is accepted or rejected, with nothing on standard output")
    if fields.get("output") != ("none" if common["error"] else "executable"):
        raise Malformed("`output` is `executable` with status 0 and `none` with status 1")
    if fields.get("errors", "2") != "2" or ("errors" in fields and not common["error"]):
        raise Malformed("`errors` is 2, and only with status 1")
    return Program(name=name, ran=_ran(fields, not common["error"]), source=_source(path, fields), **common)


def _source(path, fields):
    beside = path.with_suffix(".vtx")
    places = [beside.exists(), "source" in fields, "generate" in fields]
    if sum(places) != 1:
        raise Malformed("the source is the file beside it, or `source`, or `generate`: exactly one of them")
    if "generate" in fields:
        source = b"".join(repeated(piece) for piece in fields["generate"])
    else:
        source = (ROOT / fields["source"] if "source" in fields else beside).read_bytes()
    if "length" in fields and len(source) != int(fields["length"]):
        raise Malformed(f"`length` is {fields['length']}, and the source has {len(source)} bytes")
    if "bytes" in fields and source.hex(" ") != fields["bytes"].replace("none", ""):
        raise Malformed("the source is not the `bytes` given")
    return source


def _read_case(name, path):
    fields = _fields(path, _CASE_KEYS)
    common = _common(fields)
    after = fields.get("after", "")
    executable = unescape(after.removeprefix("executable ")) if after.startswith("executable ") else None
    if executable is None and after != "unchanged":
        raise Malformed("`after` is `unchanged` or `executable NAME`")
    if (common["status"] == 1) != ("path" in fields):
        raise Malformed("`path` belongs to status 1, and only there")
    if fields["compiler-stdout"] not in ("empty", "usage", "/dev/full"):
        raise Malformed("`compiler-stdout` is `empty`, `usage` or `/dev/full`")
    return Case(name=name, ran=_ran(fields, executable is not None), executable=executable,
                make=tuple(fields.get("make", ())), umask=int(fields.get("umask", "022"), 8),
                arguments=tuple(unescape(value) for value in fields.get("argument", ())),
                path=unescape(fields.get("path", "")), stdout=fields["compiler-stdout"], **common)
