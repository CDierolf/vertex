"""Tests of what is read in the executable itself before it runs."""

import pathlib
import struct
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import protection  # noqa: E402  (Python runs with -I, which leaves this directory out)
from components import Refused  # noqa: E402

sys.path.append(str(HERE.parents[1] / "tests/conformance"))

import stand_in  # noqa: E402

READ, WRITE, EXECUTE = 4, 2, 1
STACK = "it has no PT_GNU_STACK, or several, or one that makes the stack executable"


def like_vertex(**changes):
    """A small file of the executable's own form: position-independent, with a
    dynamic section and no interpreter."""
    return stand_in.elf(**{"kind": 3, "extra": [stand_in.PT_DYNAMIC], **changes})


class Read(unittest.TestCase):
    def test_a_file_as_the_executable_is(self):
        self.assertEqual(protection.read(like_vertex()), {"writable_and_executable_segments": 0, "executable_stack": False})

    def test_a_file_made_wrong(self):
        for what, data, words in (
                ("writable code", like_vertex(load_flags=READ | WRITE | EXECUTE), "segment 0 can be both written and executed"),
                ("an executable stack", like_vertex(stack_flags=READ | WRITE | EXECUTE), STACK),
                ("no PT_GNU_STACK", like_vertex(stack=False), STACK),
                ("two PT_GNU_STACK", like_vertex(extra=[stand_in.PT_DYNAMIC, stand_in.PT_GNU_STACK]), STACK),
                ("an interpreter", like_vertex(extra=[stand_in.PT_DYNAMIC, stand_in.PT_INTERP]), "it has a PT_INTERP: it asks for an interpreter"),
                ("another machine", like_vertex(machine=183), "machine 183, expected 62 (x86-64)"),
                ("a type that is neither", like_vertex(kind=4), "type 4, expected 2 (ET_EXEC)"),
                ("cut short in its code", like_vertex()[:-1], "segment 0 goes past the end of the file"),
                ("cut short in its program headers", like_vertex()[:64 + 56 * 3 - 1], "the program headers are missing or not in the file"),
                ("cut short in its header", like_vertex()[:63], "not an ELF file"),
                ("empty", b"", "not an ELF file")):
            with self.subTest(what):
                with self.assertRaises(Refused) as caught:
                    protection.read(data)
                self.assertEqual(str(caught.exception), f"the executable from the archive: {words}")

    def test_every_fault_is_named(self):
        with self.assertRaises(Refused) as caught:
            protection.read(like_vertex(load_flags=READ | WRITE | EXECUTE, stack=False))
        self.assertEqual(str(caught.exception), f"the executable from the archive: {STACK}; segment 0 can be both written and executed")

    def test_a_segment_behind_the_first(self):
        """The fault is in the second of two loadable segments."""
        data = bytearray(like_vertex(extra=[stand_in.PT_DYNAMIC, stand_in.PT_LOAD]))
        at = 64 + 56 * 3
        self.assertEqual(struct.unpack_from("<I", data, at), (stand_in.PT_LOAD,))
        address = stand_in.BASE + 0x10000
        struct.pack_into("<IIQQQQQQ", data, at, stand_in.PT_LOAD, READ | WRITE, 0, address, address, 1, 1, 4096)
        self.assertEqual(protection.read(bytes(data))["writable_and_executable_segments"], 0)
        struct.pack_into("<I", data, at + 4, READ | WRITE | EXECUTE)
        with self.assertRaisesRegex(Refused, "segment 3 can be both written and executed"):
            protection.read(bytes(data))


if __name__ == "__main__":
    unittest.main()
