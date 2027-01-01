#!/usr/bin/env python3
"""Tests of check_examples.py, on pages made for them and a stand-in `vertex`.

    python3 -I docs/guide/test_check_examples.py

The stand-in is a shell script: it needs no build, and it shows which
`vertex` ran. `check` prints its name, and `build` makes a shell script of the
program. So each test shows what its program does.
"""
import importlib.util
import os
import subprocess
import sys
import tempfile
import time
import unittest
from contextlib import redirect_stderr, redirect_stdout
from io import StringIO
from itertools import permutations, product
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "check_examples.py"
STAND_IN = """#!/bin/sh
case $1 in
check) echo "checked by NAME" ;;
build) { echo "#!/bin/sh"; cat "$2"; } >"$4" && chmod +x "$4" ;;
esac
"""
START = "$ vertex build a.vtx -o a\n$ ./a\n"
BUILD = START + "$ echo $?\n3\n"


def page(session, program="exit 3\n", tags=("vertex", "console")):
    """A page with one example."""
    return f"# Title\n\n```{tags[0]}\n{program}```\n\nText.\n\n```{tags[1]}\n{session}```\n"


class CheckExamples(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = Path(scratch.name)
        self.vertex = self.stand_in("given")

    def stand_in(self, name):
        """A `vertex` in a directory `name`, which says that name."""
        path = self.root / name / "vertex"
        path.parent.mkdir()
        path.write_text(STAND_IN.replace("NAME", name), encoding="utf-8")
        path.chmod(0o755)
        return path

    def check(self, text, vertex=None, first_in_path=None, count=None):
        """The status and the output of the script for a page and the number
        of its examples, or `count`."""
        guide = self.root / "page.md"
        guide.write_text(text, encoding="utf-8")
        before = f"{first_in_path.parent}:" if first_in_path else ""
        done = subprocess.run(
            [sys.executable, "-I", SCRIPT, vertex or self.vertex, guide,
             str(text.count("```vertex\n")) if count is None else count],
            env={**os.environ, "PATH": before + os.environ["PATH"]}, timeout=60,
            input=b"input of the check\n", stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
            check=False)
        return done.returncode, done.stdout.decode("utf-8")

    def check_here(self, text, **limits):
        """The same in this process, which is faster and can set the limits."""
        specification = importlib.util.spec_from_file_location("check_examples", SCRIPT)
        module = importlib.util.module_from_spec(specification)
        specification.loader.exec_module(module)
        for name, value in limits.items():
            setattr(module, name, value)
        guide = self.root / "page.md"
        guide.write_text(text, encoding="utf-8")
        with redirect_stdout(StringIO()) as output, redirect_stderr(output):
            status = module.main([str(self.vertex), str(guide), str(text.count("```vertex\n"))])
        return status, output.getvalue()

    def test_a_right_page_passes(self):
        status, output = self.check(page(BUILD) + page("$ vertex check b.vtx\nchecked by given\n"))
        self.assertEqual(status, 0, output)
        self.assertIn("2 of 2 examples", output)

    def test_a_wrong_line_of_output_fails(self):
        for session in (BUILD.replace("3\n", "4\n"), BUILD + "more\n", "$ vertex check a.vtx\n"):
            with self.subTest(session=session):
                status, output = self.check(page(session))
                self.assertEqual(status, 1, output)
                self.assertIn("FAIL", output)

    def test_one_wrong_example_among_right_ones_fails(self):
        for place in range(3):
            with self.subTest(place=place):
                pages = [page(BUILD)] * 3
                pages[place] = page(BUILD.replace("3\n", "4\n"))
                status, output = self.check("".join(pages))
                self.assertEqual(status, 1, output)
                self.assertIn("2 of 3 examples", output)

    def test_what_is_printed_has_to_be_shown_exactly(self):
        for shown in ("Aa \n", "Aa\n\n", "aa\n", "\nAa\n", " Aa\n"):
            with self.subTest(shown=shown):
                self.assertEqual(self.check(page(START + shown, "echo Aa\n"))[0], 1)

    def test_an_example_does_not_see_the_files_of_another(self):
        other = page("$ vertex check a.vtx\nchecked by given\n$ ./a\n$ echo $?\n3\n")
        self.assertEqual(self.check(page(BUILD) + other)[0], 1)

    def test_a_signal_fails_unless_the_page_shows_the_status(self):
        for number, before in product((9, 11, 15), ("", "printed before it\n")):
            program = f"cat <<'END'\n{before}END\nkill -{number} $$\n"
            once, status_shown = "$ ./a\n" + before, f"$ echo $?\n{128 + number}\n"
            for session, expected in ((once, 1), (once + status_shown, 0),
                                      (once + once + status_shown, 1), (once + status_shown + once, 1)):
                with self.subTest(number=number, session=session):
                    status, output = self.check_here(
                        page("$ vertex build a.vtx -o a\n" + session, program))
                    self.assertEqual(status, expected, output)
                    self.assertEqual(f"./a: ended by signal {number}," in output, expected == 1)

    def test_a_status_above_128_is_not_a_signal_by_itself(self):
        for number, shown in product((137, 139, 143), (False, True)):
            with self.subTest(number=number, shown=shown):
                session = START + (f"$ echo $?\n{number}\n" if shown else "")
                self.assertEqual(self.check_here(page(session, f"exit {number}\n"))[0], 0)

    def test_the_lines_have_to_be_in_their_order(self):
        lines = ("first\n", "second\n", "third\n")
        for order in permutations(lines):
            with self.subTest(order=order):
                status, output = self.check_here(
                    page(START + "".join(order), "echo first\necho second\necho third\n"))
                self.assertEqual(status, 0 if order == lines else 1, output)

    def test_a_signal_that_ends_the_compiler_fails(self):
        self.vertex.write_text("#!/bin/sh\nkill -TERM $$\n", encoding="utf-8")
        self.assertEqual(self.check(page("$ vertex check a.vtx\n"))[0], 1)

    def test_the_status_of_a_program(self):
        for program, status in (("exit 3", 3), ("kill -KILL $$", 137), ("kill -TERM $$", 143)):
            with self.subTest(program=program):
                session = f"{START}$ echo $?\n{status}\n$ echo $?\n0\n"
                self.assertEqual(self.check(page(session, program + "\n"))[0], 0)

    def test_a_program_has_nothing_to_read(self):
        self.assertEqual(self.check(page(START, "cat\n"))[0], 0)

    def test_standard_error_is_read(self):
        session = START + "one\ntwo\n"
        self.assertEqual(self.check(page(session, "echo one\necho two >&2\n"))[0], 0)

    def test_a_program_that_was_not_built_fails_whatever_the_page_shows(self):
        for shown in ("", "(./a was not built)\n", "(./a was not built)\n$ echo $?\n127\n",
                      "$ echo $?\n0\n", "$ vertex build a.vtx -o a\n$ ./a\n"):
            with self.subTest(shown=shown):
                session = "$ vertex check a.vtx\nchecked by given\n$ ./a\n"
                status, output = self.check(page(session + shown))
                self.assertEqual(status, 1, output)
                self.assertIn("./a: not built", output)

    def test_a_program_that_does_not_end_fails_whatever_the_page_shows(self):
        programs = ("exec sleep 10", "exec sleep 10 >&- 2>&-", "while :; do echo; done")
        for program in programs:
            for shown in ("", "(stopped after 0.3 seconds)\n"):
                with self.subTest(program=program, shown=shown):
                    text = page(START + shown, program + "\n")
                    begin = time.monotonic()
                    status, output = self.check_here(text, SECONDS=0.3, BYTES=1 << 30)
                    self.assertLess(time.monotonic() - begin, 8)
                    self.assertEqual(status, 1, output[:200])
                    self.assertIn("./a: stopped after 0.3 seconds", output)

    def test_a_program_that_prints_too_much_fails_whatever_the_page_shows(self):
        for program, shown, expected in (
                ("echo 123456789", "123456789\n", 0), ("echo 1234567890", "1234567890\n", 1),
                ("echo 1234567890", "", 1), ("while :; do echo; done", "", 1)):
            with self.subTest(program=program, shown=shown):
                status, output = self.check_here(
                    page(START + shown, program + "\n"), SECONDS=5, BYTES=10)
                self.assertEqual(status, expected, output[:200])
                self.assertEqual("./a: printed more than 10 bytes" in output, expected == 1)

    def test_bytes_that_are_not_text_are_not_what_a_page_shows(self):
        self.assertEqual(self.check(page(START + "\ufffd\n", "printf '\\377\\n'\n"))[0], 1)

    def test_text_of_the_page_stays_text(self):
        # GitHub's runner takes a line that begins with `::`, after any blanks,
        # as a command to itself, and `##[` anywhere in a line.
        texts = ("::error::made", "  ::error::made", "\t::error::made", "##[error]made",
                 "x ##[error]made", "###[error]made", "9 of 9 examples print", "pass  a.vtx",
                 "\x1b[2Jmade", "x\r::error::made", "x\v::error::made", "x\x85::error::made",
                 "x\u2028::error::made", "\x9b2Jmade", "\u202emade", "\x00made", "\x7fmade", "\u00e9")
        for text in texts:
            prints = f"cat <<'END'\n{text}\nEND\n"
            pages = {
                "shown": (1, page(f"{BUILD}{text}\n")),
                "printed": (1, page(BUILD, prints)),
                "both": (1, page(f"{START}{text}\n$ echo $?\n1\n", prints)),
                "a command": (2, page(f"{BUILD}$ {text}\n")),
                "after ./a": (2, page(f"{BUILD}$ ./a {text}\n")),
                "no compiler": (2, page(f"$ ./a\n{text}\n")),
                "a fence": (2, page(BUILD) + f"```{text}\n"),
                "before a fence": (2, page(BUILD) + f"{text}```\n"),
            }
            for place, (expected, whole) in pages.items():
                with self.subTest(text=text, place=place):
                    status, output = self.check_here(whole)
                    self.assertEqual(status, expected, ascii(output))
                    self.assertNotRegex(output, r"[^\n -~]")
                    self.assertNotIn("##[", output)
                    begins = [line.lstrip() for line in output.split("\n")]
                    self.assertFalse([line for line in begins if line.startswith((text.strip(), "::"))])

    def test_only_the_vertex_it_is_given_runs(self):
        other = self.stand_in("other")
        odd = self.stand_in("with:colon")
        session = "$ vertex check a.vtx\nchecked by with:colon\n"
        self.assertEqual(self.check(page(session), odd, other)[0], 0)

    def test_a_vertex_that_cannot_run_is_refused(self):
        other = self.stand_in("other")
        self.vertex.chmod(0o644)
        status, output = self.check(page("$ vertex check a.vtx\nchecked by other\n"), None, other)
        self.assertEqual(status, 2, output)

    def test_an_example_cannot_drop_out(self):
        wrong = BUILD.replace("3\n", "4\n")
        tags = [("text", "text"), ("vertex ", "console "), ("vertex x", "console x"), ("", ""),
                ("Vertex", "Console"), ("vertex", "text"), ("text", "console")]
        pages = [page(wrong, tags=pair) for pair in tags]
        pages.append(page(wrong).replace("```", "~~~"))
        pages.append(page(wrong).replace("```", "  ```"))
        pages.append(page(wrong).replace("```", "> ```"))
        pages.append(page(wrong).replace("```", "- ```"))
        pages.append(page(wrong).replace("```", "````"))
        pages.append("```console\n" + wrong + "```\n")
        pages.append("```vertex\na program\n")
        for text in pages:
            with self.subTest(text=text):
                # With the number that is right when the second one drops out.
                status, output = self.check(page(BUILD) + "\n" + text, count="1")
                self.assertEqual(status, 2, output)

    def test_a_session_is_about_one_program(self):
        for other in ("$ vertex check b.vtx\n", "$ vertex build b.vtx -o b\n"):
            with self.subTest(other=other):
                self.assertEqual(self.check(page(BUILD + other))[0], 2)
                self.assertEqual(self.check(page(other + BUILD))[0], 2)

    def test_a_page_without_examples_is_refused(self):
        for count in ("0", "1"):
            with self.subTest(count=count):
                self.assertEqual(self.check("# Title\n", count=count)[0], 2)

    def test_the_page_has_the_number_of_examples_it_should_have(self):
        two = page(BUILD) + page(BUILD)
        self.assertEqual(self.check(two, count="2")[0], 0)
        for count in ("1", "3", "0", "", "-2", "2.0", "two", "\u0662"):
            with self.subTest(count=count):
                status, output = self.check(two, count=count)
                self.assertEqual(status, 2, output)
                self.assertNotIn("pass", output)

    def test_no_other_command_runs(self):
        made = self.root / "made"
        commands = [
            f"touch {made}", f"vertex check a.vtx; touch {made}", f"vertex check a.vtx && touch {made}",
            f"vertex check a.vtx >{made}", f"vertex check $(touch {made}).vtx",
            f"vertex check `touch {made}`.vtx", f"echo $? $(touch {made})", f"echo {made}",
            f"vertex build a.vtx -o {made}", "vertex build a.vtx -o ../made",
            "vertex build a.vtx -o", "vertex build ../a.vtx -o a", "vertex check /etc/a.vtx",
            "vertex check a/b.vtx", "vertex check -a.vtx", "vertex check 1.vtx", "vertex check a.b.vtx",
            "vertex build -a.vtx -o a", "vertex build a.vtx -o a.vtx", "vertex build a.vtx -o -a",
            "vertex build a.vtx -o a/b", "vertex build a.vtx -o 1", "vertex build a.vtx -o vertex/..",
            "./a/../b", "./a.vtx", "./-a", "./1", "./.", "./..", "./",
            "vertex --help", "vertex  check a.vtx", "vertex check a.vtx ", "./../given/vertex",
            f"./a {made}", "a", f"PATH={self.root} vertex check a.vtx", "", "./a\v", "./a\x85",
        ]
        for command in commands:
            with self.subTest(command=command):
                # The first example is right: nothing of the page may run
                # before all of it is accepted.
                status, output = self.check(page(BUILD) + page(f"{BUILD}$ {command}\n"))
                self.assertEqual(status, 2, output)
                self.assertNotIn("pass", output)
                self.assertFalse(made.exists())


if __name__ == "__main__":
    unittest.main()
