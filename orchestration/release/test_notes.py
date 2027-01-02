"""Tests of the release's text and of the facts about the host in it."""

import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import host  # noqa: E402  (Python runs with -I, which leaves this directory out)
import notes  # noqa: E402
from components import Refused  # noqa: E402

ENTRIES = [{"id": "CVE-1", "about": "one thing", "fixed_by_glibc": None, "assessment": "not affected", "accepted": None},
           {"id": "CVE-2", "about": "another", "fixed_by_glibc": "a commit", "assessment": "no way; some doubt", "accepted": "CVE-2, by the owner (2027-01-02)"}]
MANIFEST = {"version": "0.1.0", "empty": "", "none": None, "yes": True, "a": {"b": {"zero": 0, "words": "some {{version}} words"}}, "list": ["x"],
            "c_library": {"open": ENTRIES, "open_asked": "2026-12-31"}}


class Filled(unittest.TestCase):
    def test_strings_and_numbers_by_their_path(self):
        self.assertEqual(notes.filled("v{{version}}, {{a.b.zero}} of {{version}}\n", MANIFEST), "v0.1.0, 0 of 0.1.0\n")

    def test_a_value_is_not_filled_again(self):
        self.assertEqual(notes.filled("{{a.b.words}}", MANIFEST), "some {{version}} words")

    def test_the_open_entries(self):
        self.assertEqual(notes.filled("Of it:\n\n{{open_entries}}\n", MANIFEST),
                         "Of it:\n\nThese entries on its security had no fix from Ubuntu on 2026-12-31. Each line says two things that stand apart: this project's own assessment "
                         "of the entry for this executable, and whether the project's owner accepted it: by its name, on the day given, and for the assessment shown here:\n\n"
                         "- CVE-1: one thing. Assessment: not affected. Accepted: no\n"
                         "- CVE-2: another. glibc has fixed it, and Ubuntu has not taken the fix over. Assessment: no way; some doubt. Accepted: CVE-2, by the owner (2027-01-02)\n")

    # Second computation, SC-5: the words for a list stood there without one, and with "on no day".
    def test_no_open_entries(self):
        self.assertEqual(notes.filled("{{open_entries}}", {"c_library": {"open": [], "open_asked": "2026-12-31"}}),
                         "On 2026-12-31 there was no entry on its security without a fix from Ubuntu.")
        self.assertEqual(notes.filled("{{open_entries}}", {"c_library": {"open": None, "open_asked": None}}),
                         "Nobody has asked which entries on its security have no fix from Ubuntu: this version is not for a release.")

    def test_a_field_without_a_value(self):
        for name in ("unknown", "a.unknown", "version.more", "a", "a.b", "list", "list.0", "empty", "none", "yes", "", " version", "a..b"):
            with self.subTest(name):
                with self.assertRaises(Refused) as caught:
                    notes.filled(f"{{{{version}}}} {{{{{name}}}}}", MANIFEST)
                self.assertEqual(str(caught.exception), f"release-notes.md: {{{{{name}}}}}: the manifest has no such value")

    def test_braces_that_are_left_over(self):
        for text in ("{{version", "version}}", "{{version}} }}", "{{ver{sion}}", "{{{version}}}"):
            with self.subTest(text), self.assertRaises(Refused):
                notes.filled(text, MANIFEST)


class Host(unittest.TestCase):
    def test_how_it_ran(self):
        for said, words in (("none", "native, bare"), ("microsoft", "native, under a hypervisor of the same ISA (microsoft)"),
                            ("kvm", "native, under a hypervisor of the same ISA (kvm)")):
            with self.subTest(said):
                self.assertEqual(host.execution(said, "x86_64"), words)

    def test_an_emulator_or_no_answer_is_not_native(self):
        for said, machine in (("qemu", "x86_64"), ("bochs", "x86_64"), ("", "x86_64"), ("vm-other", "x86_64"), ("none", "aarch64"), ("two words", "x86_64")):
            with self.subTest(said, machine=machine), self.assertRaises(Refused):
                host.execution(said, machine)

    def test_the_processor(self):
        self.assertEqual(host.cpu("processor\t: 0\nmodel name\t: One CPU @ 2 GHz\n\nprocessor\t: 1\nmodel name\t: One CPU @ 2 GHz\n"), "One CPU @ 2 GHz")
        self.assertEqual(host.cpu("model name\t: B\nmodel name\t: A\n"), "A and B")
        for text in ("", "model name\t:\n", "model name\t: \n", "processor\t: 0\n"):
            with self.subTest(text), self.assertRaises(Refused):
                host.cpu(text)

    def test_this_host(self):
        try:
            read = host.read()
        except Refused as reason:  # no systemd here, or an emulator
            self.assertIn("how this machine runs", str(reason))
            return
        self.assertEqual(sorted(read), ["cpu", "execution", "kernel", "os"])
        self.assertTrue(all(read.values()))


if __name__ == "__main__":
    unittest.main()
