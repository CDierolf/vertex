"""Tests of the runner's parts, each given its input directly.

`test_runner.py` runs them. Every row has the whole answer: what is found is
compared as a list, so a fault that is missed and one too many both show.
"""

import os
import pathlib
import re
import struct
import tempfile
import unittest
from unittest import mock

import run
from runner import check, elf, fixture, text, tree
from runner_tree import ACCEPTED, HELP, PATH_CASE, REJECTED, TWO_ERRORS

SPECIFICATION = pathlib.Path(__file__).resolve().parents[2] / "docs/specification/language-v0.1.md"

LOAD, DYNAMIC, INTERP, NOTE, STACK = 1, 2, 3, 4, 0x6474E551
EXECUTE, WRITE, READ = 1, 2, 4
SEGMENT = ("kind", "flags", "offset", "address", "in_file", "in_memory", "align")
# A program with 512 bytes of headers and code and 16 of data, which take 32
# in memory. The code is entered at its last byte.
CODE = (LOAD, READ | EXECUTE, 0, 0x400000, 0x200, 0x200, 0x1000)
DATA = (LOAD, READ | WRITE, 0x200, 0x401200, 0x10, 0x20, 0x1000)
NO_EXECUTION = (STACK, READ | WRITE, 0, 0, 0, 0, 16)
RIGHT = (CODE, DATA, NO_EXECUTION)
LENGTH = 0x210


def but(segment, **changes):
    """The segment with those of its values changed."""
    return tuple(changes.get(name, value) for name, value in zip(SEGMENT, segment, strict=True))


def elf_file(segments=RIGHT, sections=(), **changes):
    """The bytes of an ELF file with these program headers after its header,
    and after its contents a section header of each type in `sections`."""
    values = dict(ident=b"\x7fELF\x02\x01\x01", kind=2, machine=62, version=1, entry=0x4001FF, table=64,
                  section_table=LENGTH if sections else 0, flags=0, size=64, entry_size=56, count=len(segments),
                  section_size=64, section_count=len(sections), names=0) | changes
    ident = values.pop("ident").ljust(16, b"\0")
    data = ident + struct.pack("<HHIQQQIHHHHHH", *values.values())
    for kind, flags, offset, address, in_file, in_memory, align in segments:
        data += struct.pack("<IIQQQQQQ", kind, flags, offset, address, address, in_file, in_memory, align)
    data = data.ljust(LENGTH, b"\0")
    return data + b"".join(struct.pack("<II", 0, kind) + bytes(56) for kind in sections)


NO_HEADERS = ["the program headers are missing or not in the file"]
NO_SECTIONS = ["the section headers are not in the file"]
BAD_STACK = ["it has no PT_GNU_STACK, or several, or one that makes the stack executable"]
OVERLAP = ["the loadable segments overlap or are not in the order of their addresses"]
ANOTHER_FORM = ["not a 64-bit little-endian ELF file of version 1"]


def misfit(address, align):
    return [f"segment 1 at address {address:#x} and offset 0x200 does not fit its alignment {align:#x}"]


ELF_FILES = (
    ("nothing wrong", elf_file(), []),
    ("sections that are not dynamic", elf_file(sections=(0, 1, 2, 3)), []),
    ("another kind of segment", elf_file((*RIGHT, (NOTE, READ, 0, 0, 16, 16, 4))), []),
    ("another magic number", elf_file(ident=b"\x7fELG\x02\x01\x01"), ["not an ELF file"]),
    ("shorter than its header", elf_file()[:63], ["not an ELF file"]),
    ("32 bits", elf_file(ident=b"\x7fELF\x01\x01\x01"), ANOTHER_FORM),
    ("big-endian", elf_file(ident=b"\x7fELF\x02\x02\x01"), ANOTHER_FORM),
    ("version 0 in the identification", elf_file(ident=b"\x7fELF\x02\x01\x00"), ANOTHER_FORM),
    ("AArch64", elf_file(machine=183), ["machine 183, expected 62 (x86-64)"]),
    ("ET_DYN, a shared object", elf_file(kind=3), ["type 3, expected 2 (ET_EXEC)"]),
    ("ET_REL, an object file", elf_file(kind=1), ["type 1, expected 2 (ET_EXEC)"]),
    ("version 0", elf_file(version=0), ["version 0 and a header of 64 bytes, expected 1 and 64"]),
    ("a header of 52 bytes", elf_file(size=52), ["version 1 and a header of 52 bytes, expected 1 and 64"]),
    ("no program headers", elf_file(count=0), NO_HEADERS),
    ("program headers of 32 bytes", elf_file(entry_size=32), NO_HEADERS),
    ("program headers that end after the file", elf_file(table=LENGTH - 3 * 56 + 1), NO_HEADERS),
    ("an interpreter", elf_file((*RIGHT, (INTERP, READ, 0, 0, 16, 16, 1))),
     ["it has a PT_INTERP: it asks for an interpreter"]),
    ("a dynamic segment", elf_file((*RIGHT, (DYNAMIC, READ, 0, 0, 16, 16, 8))),
     ["it has a PT_DYNAMIC: it asks for dynamic linking"]),
    ("no word on the stack", elf_file((CODE, DATA)), BAD_STACK),
    ("two words on the stack", elf_file((*RIGHT, NO_EXECUTION)), BAD_STACK),
    ("an executable stack", elf_file((CODE, DATA, but(NO_EXECUTION, flags=READ | WRITE | EXECUTE))), BAD_STACK),
    ("a segment that ends one byte after the file", elf_file((CODE, but(DATA, in_file=0x11), NO_EXECUTION)),
     ["segment 1 goes past the end of the file"]),
    ("segments that touch in memory", elf_file((but(CODE, in_memory=0x1200), DATA, NO_EXECUTION)), []),
    ("segments that overlap in memory alone", elf_file((but(CODE, in_memory=0x1201), DATA, NO_EXECUTION)), OVERLAP),
    ("segments in the other order", elf_file((DATA, CODE, NO_EXECUTION)), OVERLAP),
    ("an entry in the data", elf_file(entry=0x401200), ["the entry 0x401200 is not in an executable segment"]),
    ("an entry one byte after the code", elf_file(entry=0x400200), ["the entry 0x400200 is not in an executable segment"]),
    ("an entry one byte before the code", elf_file(entry=0x3FFFFF), ["the entry 0x3fffff is not in an executable segment"]),
    ("code that cannot be read", elf_file((but(CODE, flags=EXECUTE), DATA, NO_EXECUTION)), ["segment 0 has the flags 0x1"]),
    ("a flag that does not exist", elf_file((CODE, but(DATA, flags=READ | WRITE | 8), NO_EXECUTION)),
     ["segment 1 has the flags 0xe"]),
    ("code that can be written", elf_file((but(CODE, flags=READ | WRITE | EXECUTE), DATA, NO_EXECUTION)),
     ["segment 0 can be both written and executed"]),
    ("more in the file than in memory", elf_file((CODE, but(DATA, in_memory=0xF), NO_EXECUTION)),
     ["segment 1 is larger in the file than in memory"]),
    ("the last address of a program", elf_file((CODE, but(DATA, address=0x7FFFFFFFE200, in_memory=0xE00), NO_EXECUTION)), []),
    ("one address more", elf_file((CODE, but(DATA, address=0x7FFFFFFFE200, in_memory=0xE01), NO_EXECUTION)),
     ["segment 1 goes past the addresses a program may use"]),
    ("an alignment below a page", elf_file((CODE, but(DATA, align=0x800), NO_EXECUTION)), misfit(0x401200, 0x800)),
    ("an alignment that is no power of two", elf_file((CODE, but(DATA, address=0x402200, align=0x3000), NO_EXECUTION)),
     misfit(0x402200, 0x3000)),
    ("an address that does not fit the offset", elf_file((CODE, but(DATA, address=0x401300), NO_EXECUTION)),
     misfit(0x401300, 0x1000)),
    ("section headers that end after the file", elf_file(sections=(0, 1), section_table=LENGTH + 1), NO_SECTIONS),
    ("section headers of 40 bytes", elf_file(sections=(0, 1), section_size=40), NO_SECTIONS),
    ("a dynamic section", elf_file(sections=(0, 6)), ["it has a dynamic section"]),
)


class ElfTest(unittest.TestCase):
    def test_each_file(self):
        for name, data, faults in ELF_FILES:
            with self.subTest(name):
                self.assertEqual(elf.problems(data), faults)


def without(text, key):
    """The text of a fixture without the line of that key."""
    return re.sub(rf"(?m)^{key}:.*\n", "", text, count=1)


NOT_THE_STREAM = "neither `empty` nor `line TEXT`: 'nothing'"
AFTER = "`after` is `unchanged` or `executable NAME`"
PATH = "`path` belongs to status 1, and only there"
ERROR = "`error` belongs to status 1, and only there"
OUTPUT = "`output` is `executable` with status 0 and `none` with status 1"
SOURCES = "the source is the file beside it, or `source`, or `generate`: exactly one of them"
NOTHING_WRITTEN = "a program is accepted or rejected, with nothing on standard output"

# Each has a source beside it, as a program needs; and what is refused.
PROGRAMS = (
    ("no section", without(ACCEPTED, "section"), "`section` is missing"),
    ("no reason", without(ACCEPTED, "why"), "`why` is missing"),
    ("no status", without(ACCEPTED, "compiler"), "`compiler` is missing"),
    ("no word on standard output", without(ACCEPTED, "compiler-stdout"), "`compiler-stdout` is missing"),
    ("sections in words", ACCEPTED.replace("5.3", "exit"), "not a list of sections: 'exit'"),
    ("status 3", ACCEPTED.replace("compiler: 0", "compiler: 3"), "no fixture can expect status 3"),
    ("status 2", without(REJECTED, "error").replace("compiler: 1", "compiler: 2"), NOTHING_WRITTEN),
    ("an error with status 0", ACCEPTED + "error: 1:1 syntax\n", ERROR),
    ("status 1 without an error", without(REJECTED, "error"), ERROR),
    ("an error at column 0", REJECTED.replace("2:3", "2:0"), "not `LINE:COLUMN KIND`: '2:0 invalid-token'"),
    ("the usage from a source", ACCEPTED.replace("compiler-stdout: empty", "compiler-stdout: usage"), NOTHING_WRITTEN),
    ("no output with status 0", ACCEPTED.replace("output: executable", "output: none"), OUTPUT),
    ("an output with status 1", REJECTED.replace("output: none", "output: executable"), OUTPUT),
    ("no word on the output", without(ACCEPTED, "output"), OUTPUT),
    ("a program that is not built", REJECTED + "program: 7\n", "`program` is given, but nothing is built"),
    ("a status over 255", ACCEPTED.replace("program: 7", "program: 256"), "not an exit status: 256"),
    ("another word for a stream", ACCEPTED.replace("program-stdout: empty", "program-stdout: nothing"), NOT_THE_STREAM),
    ("three errors", TWO_ERRORS.replace("errors: 2", "errors: 3"), "`errors` is 2, and only with status 1"),
    ("two errors with status 0", "errors: 2\n" + ACCEPTED, "`errors` is 2, and only with status 1"),
    ("a source beside it and another", "source: examples/factorial.vtx\n" + ACCEPTED, SOURCES),
    ("a source beside it and pieces", "generate: 1 x text\n" + ACCEPTED, SOURCES),
    ("no space after the colon", ACCEPTED.replace("program: 7", "program:7"), "line 6: no space after the colon"),
)
COMMAND_LINES = (
    ("another word for the directory", HELP.replace("unchanged", "changed"), AFTER),
    ("no word on the directory", without(HELP, "after"), AFTER),
    ("status 1 without a path", without(PATH_CASE, "path"), PATH),
    ("a path with status 0", HELP + "path: a.vtx\n", PATH),
    ("another word for standard output", HELP.replace("usage\nafter", "help\nafter"),
     "`compiler-stdout` is `empty`, `usage` or `/dev/full`"),
    ("a key of a program", HELP + "output: none\n", "line 7: not a key of this kind of fixture: 'output: none'"),
)


class MalformedTest(unittest.TestCase):
    """What `run.py` refuses, by the reason: nothing is read as something
    else, and nothing is passed over."""

    def refused(self, files):
        with tempfile.TemporaryDirectory(prefix="vertex-runner-test-") as directory:
            for name, data in files.items():
                (pathlib.Path(directory) / name).write_bytes(data)
            return fixture.read_all(pathlib.Path(directory))

    def test_each_program(self):
        for name, expected, reason in PROGRAMS:
            with self.subTest(name):
                self.assertEqual(self.refused({"one.expect": expected.encode(), "one.vtx": b"text\n"}),
                                 ([], [f"one.expect: {reason}"]))

    def test_each_command_line(self):
        for name, expected, reason in COMMAND_LINES:
            with self.subTest(name):
                self.assertEqual(self.refused({"one.case": expected.encode()}), ([], [f"one.case: {reason}"]))

    def test_source_beside_a_command_line(self):
        """A command line has no source of its own, so the file belongs to
        nothing."""
        self.assertEqual(self.refused({"one.case": HELP.encode(), "one.vtx": b"text\n"})[1],
                         ["one.vtx: a source without an expected result"])

    def test_file_that_is_no_fixture(self):
        fixtures, problems = self.refused({"one.expect": ACCEPTED.encode(), "one.vtx": b"text\n", "notes.txt": b"text\n"})
        self.assertEqual(([one.name for one in fixtures], problems), (["one"], ["notes.txt: not a fixture"]))


class EscapedCharactersTest(unittest.TestCase):
    def test_every_character_against_the_table_of_section_6_2(self):
        """The table itself is read, but for the backslash, which a message
        may hold, and the line feed, which ends each line. All of it is below
        U+FFFF."""
        specification = SPECIFICATION.read_text(encoding="utf-8")
        table = specification.split("| Characters | Why |\n| --- | --- |\n", 1)[1].split("\n\n", 1)[0]
        ranges = re.findall(r"U\+([0-9A-F]{4})(?: to U\+([0-9A-F]{4}))?", "\n".join(row.split("|")[1] for row in table.split("\n")))
        self.assertEqual(len(ranges), 13)
        listed = {point for low, high in ranges for point in range(int(low, 16), int(high or low, 16) + 1)}
        every = "".join(chr(point) for point in range(0x10000) if not 0xD800 <= point <= 0xDFFF)
        self.assertEqual({ord(one) for one in text.unescaped_characters(every.encode())}, listed - {0x5C, 0x0A})


class KindsTest(unittest.TestCase):
    def test_every_kind_of_the_table_of_section_6_2(self):
        specification = SPECIFICATION.read_text(encoding="utf-8")
        table = specification.split("| Kind | Reported for | Position |\n| --- | --- | --- |\n", 1)[1].split("\n\n", 1)[0]
        kinds = re.findall(r"^\| `([a-z-]+)` \|", table, re.MULTILINE)
        self.assertEqual((len(kinds), len(table.split("\n"))), (14, 14))
        self.assertEqual([kind.decode() for kind in check.KINDS], kinds)


class RawByteTest(unittest.TestCase):
    def test_byte_of_an_argument(self):
        """One of a well-formed sequence is none, on either side."""
        for name, written, argument, answer in (
                ("escaped", b"no `a\\x{ff}`\n", b"a\xff", False),
                ("as it is", b"no `a\xff`\n", b"a\xff", True),
                ("the least one", b"no `a\x80`\n", b"a\x80", True),
                ("the second of two", b"no `\\x{ff}\xfe`\n", b"\xff\xfe", True),
                ("a sequence cut off", b"no `\xe2\x82`\n", b"\xe2\x82", True),
                ("the last byte of one", b"no `\\x{e2}\x82`\n", b"\xe2\x82", True),
                ("an encoded surrogate", b"no `\xed\xa0\x80`\n", b"\xed\xa0\x80", True),
                ("another byte", b"\xe9chec `a\\x{ff}`\n", b"a\xff", False),
                ("in a character that is written", "\u00e9 `\\x{c3}`\n".encode(), b"\xc3", False),
                ("in a character of the argument", b"\xc3 `\xc3\xa9`\n", b"\xc3\xa9", False),
                ("in the compiler's own words", b"\xff, no `a\\x{ff}`\n", b"a\xff", True),
                ("an argument that is UTF-8", b"\xff `ab`\n", b"ab", False)):
            with self.subTest(name):
                self.assertIs(text.has_raw_byte(written, argument), answer)


class LineFeedTest(unittest.TestCase):
    def test_line_feed_of_an_argument(self):
        """A compiler may write several lines, and end one anywhere. Only
        both sides of the argument's line feed, at the end of a line and at
        the start of the next, are that line feed."""
        for name, written, argument, answer in (
                ("escaped", b"no `a\\u{a}b`\n", b"a\nb", False),
                ("as it is", b"no `a\nb`\n", b"a\nb", True),
                ("not quoted", b"no such file\nusage\n", b"a\nb", False),
                ("a line that ends as the argument's does", b"no `a\nusage\n", b"a\nb", False),
                ("a line that begins as the argument's does", b"no\nb\n", b"a\nb", False),
                ("the second of two", b"no `a\\u{a}b\nc`\n", b"a\nb\nc", True),
                ("what is beside it escaped", b"a\\u{1b}\n\\u{202e}b\\x{ff}\n", b"a\x1b\n\xe2\x80\xaeb\xff", True),
                ("what is beside it as it is", b"a\x1b\n\xe2\x80\xaeb\xff\n", b"a\x1b\n\xe2\x80\xaeb\xff", True),
                ("what is beside it left out", b"a\nb\n", b"a\x1b\n\xe2\x80\xaeb\xff", True),
                ("what is beside it replaced", b"a\xef\xbf\xbd\nb\n", b"a\xff\nb", True),
                ("a line that is indented", b"no `a\n  b`\n", b"a\nb", False),
                ("a space before it", b"no `a \nb`\n", b"a\nb", False),
                ("a space within a line of it", b"no `a c\nb`\n", b"ac\nb", False),
                ("a backslash and an escape put in", b"no `a\\\n\\u{9}b`\n", b"a\nb", True),
                ("in the compiler's own words", b"a\nb is no command\n", b"a\nb", True),
                ("an argument that looks escaped", b"\\u{5c}u{41}\nb\n", b"\\u{41}\nb", True),
                ("an argument that ends with one", b"no `a\nusage\n", b"a\n", False),
                ("an argument without one", b"a\nb\n", b"ab", False)):
            with self.subTest(name):
                self.assertIs(text.has_raw_line_feed(written, argument), answer)


class DirectoryTest(unittest.TestCase):
    def test_target_of_a_link(self):
        """Seen by itself, since another link can have the inode of the one
        before it, and most often has another."""
        with tree.Directory() as directory:
            directory.make("symlink link one")
            directory.make("symlink other two")
            entries = directory.entries()
        self.assertEqual((entries[b"link"].content, entries[b"other"].content), ("a link to 'one'", "a link to 'two'"))


class NeedsTest(unittest.TestCase):
    """What a machine without them would answer. The tests change neither."""

    def test_an_ordinary_user(self):
        for user, answer in ((0, False), (1000, True)):
            with self.subTest(user), mock.patch("os.geteuid", return_value=user):
                self.assertIs(run._available("an ordinary user"), answer)

    def test_dev_full_is_a_device(self):
        for path, answer in (("/dev/null", True), (__file__, False), ("/nothing", False)):
            stat, exists = os.stat, os.path.exists
            with (self.subTest(path), mock.patch("os.stat", lambda _, path=path: stat(path)),
                  mock.patch("os.path.exists", lambda _, path=path: exists(path))):
                self.assertIs(run._available("/dev/full"), answer)

    def test_file_with_another_size_than_its_length(self):
        """The file of the kernel does. Another with its content has a size,
        one with the size 0 has no content, and /dev/null is no regular file."""
        with tempfile.NamedTemporaryFile() as plain, tempfile.NamedTemporaryFile() as empty:
            plain.write(b"Linux\n")
            plain.flush()
            for path, answer in ((run.NO_SIZE, True), (plain.name, False), (empty.name, False), ("/dev/null", False), ("/nothing", False)):
                with self.subTest(path), mock.patch.object(run, "NO_SIZE", path):
                    self.assertIs(run._available(path), answer)

    def test_anything_else(self):
        self.assertIs(run._available("a blue moon"), False)
