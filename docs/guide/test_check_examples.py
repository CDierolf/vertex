#!/usr/bin/env python3
"""Tests of check_examples.py, on pages made for them and a stand-in `vertex`.

    python3 -I docs/guide/test_check_examples.py

The stand-in is a shell script: it needs no build, and it shows which
`vertex` ran. `check` prints its name, and `build` writes a program that
ends with status 3, or one that does not end when the source says `endless`.
"""
import importlib.util
import os
import subprocess
import sys
import tempfile
import unittest
from contextlib import redirect_stdout
from io import StringIO
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent / "check_examples.py"
STAND_IN = """#!/bin/sh
case $1 in
check) echo "checked by NAME" ;;
build)
    if grep -q endless "$2"; then body='while :; do :; done'; else body='exit 3'; fi
    printf '#!/bin/sh\\n%s\\n' "$body" >"$4"
    chmod +x "$4" ;;
esac
"""
BUILD = "$ vertex build a.vtx -o a\n$ ./a\n$ echo $?\n3\n"


def page(session, program="a program\n", tags=("vertex", "console")):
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
             str(text.count("```vertex\n")) if count is None else count], text=True,
            env={**os.environ, "PATH": before + os.environ["PATH"]}, timeout=60,
            stdout=subprocess.PIPE, stderr=subprocess.STDOUT, check=False)
        return done.returncode, done.stdout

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

    def test_a_program_that_was_not_built_fails(self):
        self.assertEqual(self.check(page("$ vertex check a.vtx\nchecked by given\n$ ./a\n"))[0], 1)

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
                status, output = self.check(page(BUILD) + "\n" + text)
                self.assertEqual(status, 2, output)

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

    def test_a_program_that_does_not_end_is_stopped(self):
        specification = importlib.util.spec_from_file_location("check_examples", SCRIPT)
        module = importlib.util.module_from_spec(specification)
        specification.loader.exec_module(module)
        module.SECONDS = 1
        guide = self.root / "page.md"
        guide.write_text(page(BUILD, "endless\n"), encoding="utf-8")
        with redirect_stdout(StringIO()) as output:
            status = module.main([str(self.vertex), str(guide), "1"])
        self.assertEqual(status, 1)
        self.assertIn("stopped after 1 second", output.getvalue())


if __name__ == "__main__":
    unittest.main()
