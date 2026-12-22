"""Tests of the runner itself: that it passes what is right, and that it
fails on each thing it exists to notice.

    orchestration/capped python3 -I tests/conformance/test_runner.py

The executables under test are the stand-ins of `stand_in.py`, never a
compiler. Each test runs `run.py` as a user would and reads its status and
what it printed.
"""

import hashlib
import os
import pathlib
import re
import signal
import subprocess
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import stand_in  # noqa: E402  (found only after the line above, since Python runs with -I)
from runner import fixture  # noqa: E402

ACCEPTED = """section: 5.3
why: the stand-in's program exits with 7
compiler: 0
compiler-stdout: empty
output: executable
program: 7
program-stdout: empty
program-stderr: empty
"""
TRAPS = ACCEPTED.replace("program: 7", "program: 70").replace(
    "program-stderr: empty", "program-stderr: line vertex: trap: division by zero")
SEVENTY = ACCEPTED.replace("program: 7", "program: 70")
REJECTED = """section: 6.2
why: the @ is the third byte of line 2
compiler: 1
error: 2:3 invalid-token
compiler-stdout: empty
output: none
"""
USAGE_ERROR = """section: 6.1
why: no such command
make: file ok.vtx text\\n
argument: frob
argument:
compiler: 2
compiler-stdout: empty
after: unchanged
"""
HELP = """section: 6.1
why: the usage
argument: --help
compiler: 0
compiler-stdout: usage
after: unchanged
"""
REPLACES = """section: 6.1
why: the link is replaced and its target kept
make: file ok.vtx text\\n
make: file target older\\n
make: symlink out target
argument: build
argument: ok.vtx
argument: -o
argument: out
umask: 077
compiler: 0
compiler-stdout: empty
after: executable out
program: 7
program-stdout: empty
program-stderr: empty
"""
PATH_CASE = """section: 6.2
why: the path as the stand-in writes it
make: file a.vtx one\\nxx@
argument: check
argument: a.vtx
compiler: 1
error: 2:3 invalid-token
path: a.vtx
compiler-stdout: empty
after: unchanged
"""


class RunnerTest(unittest.TestCase):
    """One directory of fixtures and one stand-in for each test."""

    def setUp(self):
        self._scratch = tempfile.TemporaryDirectory(prefix="vertex-runner-test-")
        self.addCleanup(self._scratch.cleanup)
        self.scratch = pathlib.Path(self._scratch.name)
        self.fixtures = self.scratch / "fixtures"
        self.fixtures.mkdir()

    def add(self, name, expected, source=None):
        path = self.fixtures / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(expected, encoding="utf-8")
        if source is not None:
            path.with_suffix(".vtx").write_bytes(source)

    def add_all(self):
        self.add("5.3-exit/seven.expect", ACCEPTED, b"text\n")
        self.add("5.2-traps/trap.expect", TRAPS, b"TRAP\n")
        self.add("6.2-diagnostics/rejected.expect", REJECTED, b"one\nxx@\n")
        self.add("6.1-command/usage-error.case", USAGE_ERROR)
        self.add("6.1-command/help.case", HELP)
        self.add("6.1-command/replaces.case", REPLACES)
        self.add("6.2-diagnostics/path.case", PATH_CASE)

    def run_with(self, defect="none", *options, **start):
        vertex = self.scratch / "vertex"
        vertex.write_text(stand_in.script(defect), encoding="utf-8")
        vertex.chmod(0o755)
        return self.run_on(vertex, *options, **start)

    def run_on(self, vertex, *options, **start):
        run = subprocess.run(
            [sys.executable, "-I", str(HERE / "run.py"), "--fixtures", str(self.fixtures), *options, str(vertex)],
            stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=120, check=False, **start)
        self.output = run.stdout + run.stderr
        self.last = (run.stdout.strip().split("\n") or [""])[-1]
        if os.environ.get("SHOW"):
            print(f"--- {self.id()}, status {run.returncode}\n{self.output}", file=sys.stderr)
        return run.returncode

    def assert_noticed(self, defect, fixture, *words, **start):
        """The runner fails, for that fixture and for that reason. Returns
        what it said of the fixture."""
        self.assertEqual(self.run_with(defect, "--time-limit", "3", **start), 1, self.output)
        self.assertIn(f"FAIL  {fixture}\n", self.output)
        failure = self.output.split(f"FAIL  {fixture}\n", 1)[1]
        reasons = failure[:failure.find("\n\n")] if "\n\n" in failure else failure
        for word in words:
            self.assertIn(word, reasons)
        self.assertIn("result: FAILED", self.last)
        return reasons


class RightTest(RunnerTest):
    def test_passes_when_everything_is_right(self):
        self.add_all()
        self.assertEqual(self.run_with(), 0, self.output)
        self.assertIn("result: PASSED; 7 of 7 fixtures ran, 7 passed, 0 failed, 0 skipped", self.last)

    def test_prints_the_hash_of_the_executable_first(self):
        self.add_all()
        self.run_with()
        digest = hashlib.sha256((self.scratch / "vertex").read_bytes()).hexdigest()
        self.assertTrue(self.output.startswith(f"sha256: {digest} "), self.output)

    def test_says_in_the_last_line_that_the_official_check_is_not_done(self):
        self.add_all()
        self.run_with()
        self.assertIn("official executable: NOT CHECKED", self.last)
        self.assertIn("VTX-035", self.last)

    def test_accepts_further_lines_and_further_diagnostics(self):
        self.add("a/rejected.expect", REJECTED.replace("2:3 invalid-token", "1:1 syntax"), b"one\nxx@\n")
        self.assertEqual(self.run_with("second-header-is-right"), 0, self.output)


class DiagnosticTest(RunnerTest):
    def setUp(self):
        super().setUp()
        self.add("a/rejected.expect", REJECTED, b"one\nxx@\n")

    def test_wrong_status(self):
        self.assert_noticed("status", "a/rejected", "check", "exit status 2, expected 1")

    def test_accepted_source_that_is_invalid(self):
        self.assert_noticed("accepts-invalid", "a/rejected", "exit status 0, expected 1")

    def test_missing_diagnostic(self):
        self.assert_noticed("no-diagnostic", "a/rejected", "no diagnostic")

    def test_nothing_on_standard_error(self):
        self.assert_noticed("nothing-written", "a/rejected", "no diagnostic")

    def test_wrong_column(self):
        self.assert_noticed("column", "a/rejected", "rejected.vtx:2:4: error[invalid-token]", "rejected.vtx:2:3:")

    def test_wrong_line(self):
        self.assert_noticed("line", "a/rejected", "rejected.vtx:3:3: error[invalid-token]")

    def test_wrong_kind(self):
        self.assert_noticed("kind", "a/rejected", "error[syntax]")

    def test_wrong_path(self):
        self.assert_noticed("path", "a/rejected", "./rejected.vtx:2:3:")

    def test_right_header_that_is_not_the_first(self):
        self.assert_noticed("second-header-is-right", "a/rejected", "rejected.vtx:1:1: error[syntax]")

    def test_output_left_behind(self):
        self.assert_noticed("output-left-behind", "a/rejected", "build", "'out': new")

    def test_temporary_file_left_behind(self):
        self.assert_noticed("temporary-file-left-behind", "a/rejected", "build", "'.tmp-1': new")

    def test_check_and_build_that_differ(self):
        self.assert_noticed("build-says-something-else", "a/rejected", "same on standard error")

    def test_control_character_on_standard_error(self):
        self.assert_noticed("raw-tab", "a/rejected", "U+0009")

    def test_words_on_standard_output(self):
        self.assert_noticed("writes-to-standard-output", "a/rejected", "standard output")

    def test_signal(self):
        self.assert_noticed("signal", "a/rejected", "SIGSEGV")

    def test_time_limit(self):
        self.assert_noticed("hangs", "a/rejected", "still running after 3 s")


class BuiltTest(RunnerTest):
    def setUp(self):
        super().setUp()
        self.add("a/accepted.expect", ACCEPTED, b"text\n")

    def test_rejected_source_that_is_valid(self):
        self.assert_noticed("rejects-valid", "a/accepted", "exit status 1, expected 0")

    def test_diagnostic_with_status_zero(self):
        self.assert_noticed("diagnostic-with-status-0", "a/accepted", "a diagnostic")

    def test_check_that_writes_a_file(self):
        self.assert_noticed("check-writes-a-file", "a/accepted", "check", "'left-behind': new")

    def test_second_file_beside_the_output(self):
        self.assert_noticed("second-file", "a/accepted", "'out.map': new")

    def test_output_that_may_not_be_executed(self):
        self.assert_noticed("not-executable", "a/accepted", "not executable")

    def test_mode_outside_the_umask(self):
        self.assert_noticed("ignores-the-umask", "a/accepted", "umask")

    def test_wrong_program_status(self):
        self.assert_noticed("program-status", "a/accepted", "program", "exit status 8, expected 7")

    def test_program_ended_by_a_signal(self):
        self.assert_noticed("program-signal", "a/accepted", "program", "SIGILL")

    def test_program_that_does_not_end(self):
        self.assert_noticed("program-hangs", "a/accepted", "program", "still running after 3 s")

    def test_missing_trap_message(self):
        self.add("a/accepted.expect", ACCEPTED.replace("program-stderr: empty", "program-stderr: line some text"))
        self.assert_noticed("none", "a/accepted", "program", "standard error")

    def test_interpreter(self):
        self.assert_noticed("interp", "a/accepted", "PT_INTERP")

    def test_dynamic_segment(self):
        self.assert_noticed("dynamic", "a/accepted", "PT_DYNAMIC")

    def test_segment_that_can_be_written_and_executed(self):
        self.assert_noticed("writable-code", "a/accepted", "written and executed")

    def test_executable_stack(self):
        self.assert_noticed("executable-stack", "a/accepted", "PT_GNU_STACK")

    def test_no_word_on_the_stack(self):
        self.assert_noticed("no-stack-header", "a/accepted", "PT_GNU_STACK")

    def test_segment_past_the_end_of_the_file(self):
        self.assert_noticed("segment-past-the-end", "a/accepted", "past the end of the file")

    def test_entry_outside_the_code(self):
        self.assert_noticed("entry-outside", "a/accepted", "entry")

    def test_another_architecture(self):
        self.assert_noticed("another-architecture", "a/accepted", "machine")

    def test_output_that_is_no_program(self):
        self.assert_noticed("not-a-program", "a/accepted", "not an ELF file", "cannot be started")

    def test_two_builds_that_differ(self):
        self.assert_noticed("differs-between-builds", "a/accepted", "two builds")


CLOSED = "program with standard error closed"
BROKEN = "program with a broken pipe as standard error"


class TrapTest(RunnerTest):
    """The two further runs of a program that traps (ADR-0005, Validation)."""

    def setUp(self):
        super().setUp()
        self.add("a/trap.expect", TRAPS, b"TRAP\n")

    def assert_runs(self, closed, broken):
        self.assertIn(f"; traps run again: {closed} with standard error closed, {broken} with a broken pipe; ", self.last)

    def test_right_trap(self):
        self.assertEqual(self.run_with(), 0, self.output)
        self.assert_runs(1, 1)

    def test_trap_that_sigpipe_kills(self):
        """Only a program that starts with SIGPIPE neither ignored nor
        blocked, and a pipe without a reader, can be killed this way."""
        said = self.assert_noticed("trap-does-not-block-sigpipe", "a/trap", f"{BROKEN}: ended by SIGPIPE, expected 70")
        self.assertEqual(said.count("program"), 1, "the ordinary run and the closed one are right")
        self.assert_runs(1, 1)

    def test_trap_that_sigpipe_kills_under_a_parent_that_ignores_it(self):
        def ignored():
            signal.signal(signal.SIGPIPE, signal.SIG_IGN)
        self.assert_noticed("trap-does-not-block-sigpipe", "a/trap", f"{BROKEN}: ended by SIGPIPE, expected 70",
                            restore_signals=False, preexec_fn=ignored)

    def test_trap_that_sigpipe_kills_under_a_parent_that_blocks_it(self):
        def blocked():
            signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGPIPE})
        self.assert_noticed("trap-does-not-block-sigpipe", "a/trap", f"{BROKEN}: ended by SIGPIPE, expected 70",
                            preexec_fn=blocked)

    def test_trap_with_another_status_when_closed(self):
        """The stand-in's program exits with 71 only where its write gives
        EBADF, so it did start with descriptor 2 closed."""
        said = self.assert_noticed("trap-exits-71-when-closed", "a/trap", f"{CLOSED}: exit status 71, expected 70")
        self.assertEqual(said.count("program"), 1, "the ordinary run and the one with the pipe are right")

    def test_trap_that_turns_to_standard_output(self):
        message = "standard output has 'vertex: trap: division by zero\\n', expected ''"
        said = self.assert_noticed("trap-turns-to-standard-output", "a/trap", f"{CLOSED}: {message}")
        self.assertIn(f"{BROKEN}: {message}", said)

    def test_status_seventy_is_no_trap(self):
        self.add("a/trap.expect", SEVENTY, b"SEVENTY\n")
        self.assertEqual(self.run_with(), 0, self.output)
        self.assert_runs(0, 0)

    def test_the_fixture_says_no_trap_and_the_program_traps(self):
        self.add("a/trap.expect", SEVENTY, b"TRAP\n")
        self.assert_noticed("none", "a/trap", "program: standard error has 'vertex: trap: division by zero")
        self.assert_runs(0, 0)

    def test_the_fixture_says_trap_and_the_program_does_not(self):
        self.add("a/trap.expect", TRAPS, b"SEVENTY\n")
        self.assert_noticed("none", "a/trap", "program: standard error has '', expected 'vertex: trap: division by zero")
        self.assert_runs(1, 1)

    def test_trap_of_a_command_line(self):
        self.add("a/build.case", REPLACES.replace("text\\n", "TRAP\\n").replace("program: 7\n", "program: 70\n").replace(
            "program-stderr: empty", "program-stderr: line vertex: trap: division by zero"))
        self.assertEqual(self.run_with(), 0, self.output)
        self.assert_runs(2, 2)

    def test_no_run_is_made_without_a_program(self):
        self.assertEqual(self.run_with("rejects-valid"), 1, self.output)
        self.assert_runs(0, 0)


class CommandTest(RunnerTest):
    def test_usage_error_that_changes_the_directory(self):
        self.add("a/usage.case", USAGE_ERROR)
        self.assert_noticed("reads-on-a-usage-error", "a/usage", "'left-behind': new")

    def test_control_character_in_a_usage_error(self):
        self.add("a/usage.case", USAGE_ERROR)
        self.assert_noticed("raw-escape", "a/usage", "U+001B")

    def test_usage_that_does_not_show_the_forms(self):
        self.add("a/help.case", HELP)
        self.assert_noticed("empty-usage", "a/help", "usage")

    def test_output_written_through_a_link(self):
        self.add("a/replaces.case", REPLACES)
        self.assert_noticed("writes-in-place", "a/replaces", "'target': ", "'out': the output path does not name")

    def test_entry_that_cannot_be_made(self):
        self.add("a/usage.case", USAGE_ERROR.replace("make: file ok.vtx", "make: spoon ok.vtx"))
        self.assert_noticed("none", "a/usage", "cannot be made")

    def test_path_in_a_diagnostic(self):
        self.add("a/path.case", PATH_CASE)
        self.assert_noticed("path", "a/path", "./a.vtx:2:3:")


class FixturesTest(RunnerTest):
    """The runner's own input: nothing is passed over in silence."""

    def assert_refused(self, *words):
        self.assertEqual(self.run_with(), 2, self.output)
        for word in words:
            self.assertIn(word, self.output)
        self.assertNotIn("pass  ", self.output)

    def test_no_fixture_at_all(self):
        self.assertEqual(self.run_with(), 1, self.output)
        self.assertIn("result: FAILED; no fixture ran", self.last)

    def test_directory_that_does_not_exist(self):
        self.fixtures.rmdir()
        self.assertEqual(self.run_with(), 2, self.output)
        self.assertIn("not a directory of fixtures", self.output)

    def test_skipped_fixture_is_counted_and_named(self):
        self.add("a/accepted.expect", ACCEPTED, b"text\n")
        self.add("a/other.case", HELP.replace("argument:", "needs: a blue moon\nargument:"))
        self.assertEqual(self.run_with(), 3, self.output)
        self.assertIn("skip  a/other: needs a blue moon", self.output)
        self.assertIn("result: INCOMPLETE; 1 of 2 fixtures ran, 1 passed, 0 failed, 1 skipped", self.last)

    def test_only_skipped_fixtures(self):
        self.add("a/other.case", HELP.replace("argument:", "needs: a blue moon\nargument:"))
        self.assertEqual(self.run_with(), 1, self.output)
        self.assertIn("result: FAILED; no fixture ran", self.last)

    def test_source_without_an_expected_result(self):
        self.add_all()
        (self.fixtures / "a").mkdir()
        (self.fixtures / "a/lost.vtx").write_bytes(b"text\n")
        self.assert_refused("a/lost.vtx")

    def test_expected_result_without_a_source(self):
        self.add("a/accepted.expect", ACCEPTED)
        self.assert_refused("a/accepted", "source")

    def test_key_that_does_not_exist(self):
        self.add("a/accepted.expect", ACCEPTED + "progam: 7\n", b"text\n")
        self.assert_refused("a/accepted", "progam")

    def test_key_that_is_missing(self):
        self.add("a/accepted.expect", ACCEPTED.replace("program: 7\n", ""), b"text\n")
        self.assert_refused("a/accepted", "program")

    def test_key_given_twice(self):
        self.add("a/accepted.expect", ACCEPTED + "program: 8\n", b"text\n")
        self.assert_refused("a/accepted", "program")

    def test_source_that_is_not_the_bytes_given(self):
        self.add("a/accepted.expect", "bytes: 74 65 78 74 0d 0a\n" + ACCEPTED, b"text\n")
        self.assert_refused("a/accepted", "bytes")

    def test_generated_source_of_another_length(self):
        self.add("a/accepted.expect", "length: 5\ngenerate: 2 x ab\n" + ACCEPTED)
        self.assert_refused("a/accepted", "length")

    def test_generated_source(self):
        self.add("a/rejected.expect", "length: 9\ngenerate: 1 x \\x0a\ngenerate: 3 x \\x20a\ngenerate: 1 x @\\n\n"
                 + REJECTED.replace("2:3", "2:7"))
        self.assertEqual(self.run_with(), 0, self.output)


class ExecutableTest(RunnerTest):
    def test_executable_that_does_not_exist(self):
        self.add_all()
        self.assertEqual(self.run_on(self.scratch / "nothing"), 2, self.output)
        self.assertIn("not an executable file", self.output)

    def test_file_that_is_not_executable(self):
        self.add_all()
        vertex = self.scratch / "plain"
        vertex.write_text("text", encoding="utf-8")
        self.assertEqual(self.run_on(vertex), 2, self.output)
        self.assertIn("not an executable file", self.output)

    def test_no_argument(self):
        run = subprocess.run([sys.executable, "-I", str(HERE / "run.py")], capture_output=True, text=True, timeout=60, check=False)
        self.assertEqual(run.returncode, 2)
        self.assertIn("usage: ", run.stderr)

    def test_executable_that_changes_during_the_run(self):
        self.add_all()
        vertex = self.scratch / "vertex"
        text = stand_in.script().replace("def main(arguments):", "def main(arguments):\n    open(__file__, 'a').write('#')")
        vertex.write_text(text, encoding="utf-8")
        vertex.chmod(0o755)
        self.assertEqual(self.run_on(vertex), 2, self.output)
        self.assertIn("changed", self.last)


class TheFixturesTest(unittest.TestCase):
    """The fixtures of the repository, read and not run."""

    @classmethod
    def setUpClass(cls):
        cls.fixtures, cls.problems = fixture.read_all(HERE / "fixtures")
        cls.specification = (HERE.parents[1] / "docs/specification/language-v0.1.md").read_text(encoding="utf-8")

    def test_every_file_is_a_fixture(self):
        self.assertEqual(self.problems, [])
        self.assertGreater(len(self.fixtures), 0)

    def test_every_section_exists(self):
        sections = set(re.findall(r"(?m)^#+ (\d+(?:\.\d+)?)\.? ", self.specification))
        for one in self.fixtures:
            with self.subTest(one.name):
                self.assertLessEqual(set(one.section.split(", ")), sections)

    def test_every_kind_of_section_6_2_is_expected_somewhere_and_no_other(self):
        table = self.specification.split("| Kind | Reported for | Position |", 1)[1].split("\n\n", 1)[0]
        kinds = set(re.findall(r"(?m)^\| `([a-z-]+)` \|", table))
        self.assertEqual(len(kinds), 14)
        self.assertEqual({one.error.kind for one in self.fixtures if one.error}, kinds)

    def test_every_fixture_the_document_names_exists(self):
        names = {one.name for one in self.fixtures}
        document = (HERE / "FIXTURES.md").read_text(encoding="utf-8")
        named = set(re.findall(r"`(\d[\d.]*-[a-z-]+/[a-z0-9-]+)`", document))
        self.assertGreater(len(named), 20)
        self.assertEqual(named - names, set())

    def test_only_the_order_of_errors_is_tested_with_two(self):
        for path in (HERE / "fixtures").rglob("*.expect"):
            with self.subTest(path.name):
                two = "\nerrors: 2\n" in path.read_text(encoding="utf-8")
                self.assertEqual(two, path.parent.name == "6.2-first-error")


if __name__ == "__main__":
    unittest.main()
