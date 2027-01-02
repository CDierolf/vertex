"""Tests of the runner itself: that it passes what is right, and that it
fails on each thing it exists to notice.

    orchestration/capped python3 -I tests/conformance/test_runner.py

The executables under test are the stand-ins of `stand_in.py`, never a
compiler. Each test runs a copy of `run.py` as a user would, in a tree of its
own with fixtures of its own and a stand-in for the recipe that knows the
official executable, and reads its status and what it printed.
`test_official.py` does the same with real executables and the real recipe.
"""

import hashlib
import os
import pathlib
import re
import shutil
import signal
import subprocess
import sys
import time
import unittest

sys.dont_write_bytecode = True
if os.environ.get("PROBE") != "1":
    # The probe: the real tests run beside it, and it ends before the machine does.
    shot = str(pathlib.Path(__file__).resolve().parents[2] / "orchestration" / "probe_snapshot.sh")
    subprocess.run([shot, "before the tests of the runner", "long"])
    real = subprocess.Popen([sys.executable, "-I", *sys.argv], env={**os.environ, "PROBE": "1"}, start_new_session=True)
    begun = time.monotonic()
    while time.monotonic() - begun < 22 and real.poll() is None:
        time.sleep(2)
        subprocess.run([shot, f"{time.monotonic() - begun:.0f} s into them"])
    subprocess.run([shot, "the last", "long"])
    if real.poll() is None:
        os.killpg(real.pid, signal.SIGKILL)
    sys.exit("the probe ends here, on purpose")
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import stand_in  # noqa: E402  (found only after the line above, since Python runs with -I)
import test_parts  # noqa: E402
import test_wrong_passes  # noqa: E402
from runner import fixture  # noqa: E402
from runner_tree import (ACCEPTED, HELP, PATH_CASE, REJECTED, REPLACES, SEVENTY, TRAPS, TWO_ERRORS,  # noqa: E402
                         USAGE_ERROR, RunnerTest)


class RightTest(RunnerTest):
    def test_passes_when_everything_is_right(self):
        self.add_all()
        self.assertEqual(self.run_with(), 0, self.output)
        self.assertIn(": PASSED; 7 of 7 fixtures ran, 7 passed, 0 failed, 0 skipped; ", self.conformance)
        self.assertTrue(self.apart.endswith(": PASSED; 1 of 1 fixtures ran, 1 passed, 0 failed, 0 skipped"), self.apart)
        digest = hashlib.sha256((self.scratch / "vertex").read_bytes()).hexdigest()
        self.assertEqual(self.last, "result: PASSED; conformance fixtures PASSED, two errors PASSED; "
                                    f"on the official executable, sha-256 {digest}")

    def test_prints_the_hash_of_the_executable_first(self):
        self.add_all()
        self.run_with()
        digest = hashlib.sha256((self.scratch / "vertex").read_bytes()).hexdigest()
        self.assertTrue(self.output.startswith(f"sha256: {digest} "), self.output)

    def test_accepts_further_lines_and_further_diagnostics(self):
        self.add("a/rejected.expect", REJECTED.replace("2:3 invalid-token", "1:1 syntax"), b"one\nxx@\n")
        self.add("first.expect", TWO_ERRORS.replace("2:3 invalid-token", "1:1 syntax"), directory=self.two_errors)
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
        self.assert_noticed("hangs", "a/rejected", "still running after 0.2 s", seconds=0.2)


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
        self.assertIn(f"; traps run again: {closed} with standard error closed, {broken} with a broken pipe; ", self.conformance)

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

    def test_trap_that_makes_a_file(self):
        """Each does so in one of the two runs alone."""
        for defect, run in (("trap-writes-a-file-when-closed", CLOSED), ("trap-writes-a-file-on-a-broken-pipe", BROKEN)):
            with self.subTest(run):
                said = self.assert_noticed(defect, "a/trap")
                self.assertEqual(said.strip(), f"{run}: 'behind': new, a regular file")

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
        self.assertIn(": FAILED, no fixture ran; ", self.conformance)

    def test_directory_that_does_not_exist(self):
        self.fixtures.rmdir()
        self.assertEqual(self.run_with(), 2, self.output)
        self.assertIn("not a directory of fixtures", self.output)

    def test_skipped_fixture_is_counted_and_named(self):
        self.add("a/accepted.expect", ACCEPTED, b"text\n")
        self.add("a/other.case", HELP.replace("argument:", "needs: a blue moon\nargument:"))
        self.assertEqual(self.run_with(), 3, self.output)
        self.assertIn("skip  a/other: needs a blue moon", self.output)
        self.assertIn(": INCOMPLETE; 1 of 2 fixtures ran, 1 passed, 0 failed, 1 skipped", self.conformance)
        self.assertEqual(self.last, "result: INCOMPLETE; conformance fixtures INCOMPLETE, two errors PASSED")

    def test_only_skipped_fixtures(self):
        self.add("a/other.case", HELP.replace("argument:", "needs: a blue moon\nargument:"))
        self.assertEqual(self.run_with(), 1, self.output)
        self.assertIn(": FAILED, no fixture ran; ", self.conformance)

    def test_names_of_the_fixtures_that_did_not_pass_are_repeated_at_the_end(self):
        """`checks.sh` shows the last 40 lines, and there is a line for each
        fixture. So one line names all that failed, and one all that were
        skipped, of both sets."""
        self.add("a/one.case", PATH_CASE.replace("2:3", "2:4"))
        self.add("a/two.case", PATH_CASE.replace("2:3", "2:5"))
        self.add("a/other.case", HELP.replace("argument:", "needs: a blue moon\nargument:"))
        self.add("first.expect", TWO_ERRORS.replace("2:3", "2:6"), directory=self.two_errors)
        self.add("second.expect", "needs: a blue moon\n" + TWO_ERRORS, b"one\nxx@ @\n", self.two_errors)
        for number in range(45):
            self.add(f"b/{number}.case", PATH_CASE)
        self.assertEqual(self.run_with(), 1, self.output)
        self.assertEqual(self.output.rstrip().split("\n")[-5:-3],
                         ["failed: a/one, a/two, two-errors/first", "skipped: a/other, two-errors/second"])

    def test_no_name_is_repeated_when_all_pass(self):
        self.add_all()
        self.assertEqual(self.run_with(), 0, self.output)
        self.assertNotRegex(self.output, "(?m)^(failed|skipped): ")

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


class TwoErrorsTest(RunnerTest):
    """Section 6.2 allows a conformance fixture one error. Those with two are
    run, and counted apart."""

    def test_failure_with_two_errors_alone(self):
        """A compiler that reports the last error is right wherever there is
        one."""
        self.add_all()
        said = self.assert_noticed("reports-the-last-error", "two-errors/first", "check: the first diagnostic is 'first.vtx:2:5: ")
        self.assertIn("build: ", said)
        self.assertIn(": PASSED; 7 of 7 fixtures ran, 7 passed, 0 failed, 0 skipped; ", self.conformance)
        self.assertIn(": FAILED; 1 of 1 fixtures ran, 0 passed, 1 failed, 0 skipped", self.apart)
        self.assertEqual(self.last, "result: FAILED; conformance fixtures PASSED, two errors FAILED")

    def test_failure_of_a_conformance_fixture_alone(self):
        self.add_all()
        self.assert_noticed("program-status", "5.3-exit/seven")
        self.assertIn(": FAILED; 7 of 7 fixtures ran, 5 passed, 2 failed, 0 skipped; ", self.conformance)
        self.assertIn(": PASSED; 1 of 1 fixtures ran, 1 passed, 0 failed, 0 skipped", self.apart)
        self.assertEqual(self.last, "result: FAILED; conformance fixtures FAILED, two errors PASSED")

    def test_two_errors_do_not_stand_in_for_conformance_fixtures(self):
        self.assertEqual(self.run_with(), 1, self.output)
        self.assertIn(": FAILED, no fixture ran; 0 of 0 fixtures ran", self.conformance)
        self.assertEqual(self.last, "result: FAILED; conformance fixtures FAILED, two errors PASSED")

    def test_none_with_two_errors(self):
        self.add_all()
        for path in self.two_errors.iterdir():
            path.unlink()
        self.assertEqual(self.run_with(), 1, self.output)
        self.assertIn(": FAILED, no fixture ran; 0 of 0 fixtures ran", self.apart)
        self.assertEqual(self.last, "result: FAILED; conformance fixtures PASSED, two errors FAILED")

    def test_skipped_fixture_with_two_errors(self):
        self.add_all()
        self.add("skipped.expect", "needs: a blue moon\n" + TWO_ERRORS, b"one\nxx@ @\n", self.two_errors)
        self.assertEqual(self.run_with(), 3, self.output)
        self.assertIn("skip  two-errors/skipped: needs a blue moon", self.output)
        self.assertIn(": INCOMPLETE; 1 of 2 fixtures ran, 1 passed, 0 failed, 1 skipped", self.apart)
        self.assertEqual(self.last, "result: INCOMPLETE; conformance fixtures PASSED, two errors INCOMPLETE")

    def test_failure_outweighs_a_skipped_fixture(self):
        self.add("a/other.case", HELP.replace("argument:", "needs: a blue moon\nargument:"))
        self.add("a/accepted.expect", ACCEPTED, b"text\n")
        self.assertEqual(self.run_with("reports-the-last-error"), 1, self.output)
        self.assertEqual(self.last, "result: FAILED; conformance fixtures INCOMPLETE, two errors FAILED")

    def assert_refused(self, file, reason):
        self.assertEqual(self.run_with(), 2, self.output)
        self.assertIn(f"{file}: {reason}", self.output)
        self.assertEqual(self.last, "result: REFUSED; these files are not fixtures, so none was run")
        self.assertNotIn("pass  ", self.output)

    def test_conformance_fixture_with_two_errors(self):
        self.add_all()
        self.add("6.2-diagnostics/two.expect", TWO_ERRORS, b"one\nxx@ @\n")
        self.assert_refused("6.2-diagnostics/two.expect", "`errors: 2` keeps it out of the conformance fixtures")

    def test_rejected_source_without_the_mark(self):
        self.add_all()
        self.add("one.expect", REJECTED, b"one\nxx@\n", self.two_errors)
        self.assert_refused("two-errors/one.expect", "not marked `errors: 2`")

    def test_accepted_source_among_those_with_two_errors(self):
        self.add_all()
        self.add("none.expect", ACCEPTED, b"text\n", self.two_errors)
        self.assert_refused("two-errors/none.expect", "not marked `errors: 2`")

    def test_command_line_among_those_with_two_errors(self):
        self.add_all()
        self.add("line.case", PATH_CASE, directory=self.two_errors)
        self.assert_refused("two-errors/line.case", "not marked `errors: 2`")

    def test_source_without_an_expected_result_among_those_with_two_errors(self):
        self.add_all()
        (self.two_errors / "alone.vtx").write_bytes(b"@@\n")
        self.assert_refused("two-errors/alone.vtx", "a source without an expected result")

    def test_directory_that_does_not_exist(self):
        self.add_all()
        self.assertEqual(self.run_with("none", "--two-errors", str(self.scratch / "nothing")), 2, self.output)
        self.assertIn("not a directory of fixtures", self.output)


class OfficialTest(RunnerTest):
    """Conformance is passed on the official executable and on no other. The
    stand-in for `vertex` is right in all of these, and every fixture passes."""

    def setUp(self):
        super().setUp()
        self.add_all()

    def assert_not_conformance(self, *words, options=()):
        self.assertEqual(self.run_with("none", *options), 4, self.output)
        self.assertIn(": NOT CONFORMANCE; 7 of 7 fixtures ran, 7 passed, 0 failed, 0 skipped; ", self.conformance)
        for word in words:
            self.assertIn(word, self.conformance)
        self.assertEqual(self.last, "result: NOT CONFORMANCE; conformance fixtures NOT CONFORMANCE, two errors PASSED")

    def test_the_official_executable(self):
        self.assertEqual(self.run_with(), 0, self.output)
        self.assertTrue(self.conformance.endswith("; executable: the official one"), self.conformance)

    def test_executable_that_the_recipe_refuses(self):
        self.set_recipe(stand_in.recipe("check: %s: it names a program interpreter (PT_INTERP)", 1,
                                        "printf 'check: %s: it needs a shared library: libc.so.6\\n' \"$2\" >&2"))
        self.assert_not_conformance("; executable: NOT THE OFFICIAL ONE: it names a program interpreter (PT_INTERP); "
                                    "it needs a shared library: libc.so.6")

    def test_recipe_whose_check_fails_to_run(self):
        self.set_recipe("#!/bin/sh\necho 'release build: readelf is needed (binutils)' >&2\nexit 1\n")
        self.assert_not_conformance("; executable: NOT CHECKED: ", "exit status 1", "readelf is needed")

    def test_recipe_that_is_not_there(self):
        self.recipe.unlink()
        self.assert_not_conformance("; executable: NOT CHECKED: ", "it cannot be started: No such file or directory")

    def test_recipe_that_may_not_be_run(self):
        self.recipe.chmod(0o644)
        self.assert_not_conformance("; executable: NOT CHECKED: ", "it cannot be started: Permission denied")

    def test_recipe_that_refuses_the_question(self):
        self.set_recipe("#!/bin/sh\nexit 64\n")
        self.assert_not_conformance("; executable: NOT CHECKED: ", "exit status 64")

    def test_recipe_that_a_signal_ends_after_its_answer(self):
        self.set_recipe(stand_in.recipe(more="kill -KILL $$"))
        self.assert_not_conformance("; executable: NOT CHECKED: ", "ended by SIGKILL")

    def test_recipe_that_ends_with_0_and_says_nothing(self):
        self.set_recipe("#!/bin/sh\nexit 0\n")
        self.assert_not_conformance("; executable: NOT CHECKED: ", "exit status 0")

    def test_recipe_that_answers_for_another_file(self):
        self.set_recipe(stand_in.recipe("check: /another%.0s: linked statically, and entered at vertex_entry, 0x401000"))
        self.assert_not_conformance("; executable: NOT CHECKED: ", "/another")

    def test_recipe_that_says_yes_and_a_fault_beside_it(self):
        self.set_recipe(stand_in.recipe(more="echo 'check: something: is wrong' >&2"))
        self.assert_not_conformance("; executable: NOT CHECKED: ", "something: is wrong")

    def test_recipe_that_says_yes_and_ends_with_1(self):
        self.set_recipe(stand_in.recipe(more="exit 1"))
        self.assert_not_conformance("; executable: NOT CHECKED: ", "exit status 1")

    def test_recipe_that_says_more_before_its_yes(self):
        self.set_recipe("#!/bin/sh\necho 'it was hard to tell'\n"
                        "printf 'check: %s: linked statically, and entered at vertex_entry, 0x401000\\n' \"$2\"\n")
        self.assert_not_conformance("; executable: NOT CHECKED: ", "it was hard to tell")

    def test_recipe_that_says_more_after_its_yes(self):
        self.set_recipe(stand_in.recipe(more="echo 'but it has no symbols'"))
        self.assert_not_conformance("; executable: NOT CHECKED: ", "but it has no symbols")

    def test_recipe_that_says_the_linkage_is_another(self):
        self.set_recipe(stand_in.recipe("check: %s: linked dynamically, and entered at vertex_entry, 0x401000"))
        self.assert_not_conformance("; executable: NOT CHECKED: ", "linked dynamically")

    def test_recipe_that_says_the_entry_is_another(self):
        self.set_recipe(stand_in.recipe("check: %s: linked statically, and entered at _start, 0x401000"))
        self.assert_not_conformance("; executable: NOT CHECKED: ", "entered at _start")

    def test_recipe_that_answers_for_a_file_whose_name_the_pattern_would_match(self):
        """Asked about `v.x`, it answers about `vyx` beside it."""
        self.set_recipe("#!/bin/sh\nprintf 'check: %s/vyx: linked statically, and entered at vertex_entry, 0x401000\\n' "
                        "\"$(dirname \"$2\")\"\n")
        vertex = self.scratch / "v.x"
        vertex.write_text(stand_in.script(), encoding="utf-8")
        vertex.chmod(0o755)
        self.assertEqual(self.run_on(vertex), 4, self.output)
        self.assertIn("; executable: NOT CHECKED: ", self.conformance)

    def test_findings_that_are_not_the_recipe_s_plain_no(self):
        """Each is no yes either way; the report must not give as a finding
        of the recipe what it did not find."""
        finding = "check: %s: its entry address is 0"
        for name, recipe in (("with another status", stand_in.recipe(finding, 1, "exit 2")),
                             ("with words on standard output", stand_in.recipe(finding, 1, "echo and so on")),
                             ("beside a line on something else", stand_in.recipe(finding, 1, "echo 'readelf: no' >&2"))):
            with self.subTest(name):
                self.set_recipe(recipe)
                self.assert_not_conformance("; executable: NOT CHECKED: ", "its entry address is 0")

    def test_the_real_recipe_on_what_is_no_executable_file_of_the_system(self):
        self.set_recipe((HERE.parents[1] / "orchestration/release-build.sh").read_text(encoding="utf-8"))
        self.assert_not_conformance("; executable: NOT THE OFFICIAL ONE: not a 64-bit ELF executable for x86-64")

    def test_other_fixtures_than_the_repository_s(self):
        """A run of a part of the fixtures passes that part, and says so."""
        part = self.scratch / "part"
        shutil.copytree(self.fixtures, part)
        self.assert_not_conformance("; executable: the official one; fixtures: NOT THE REPOSITORY'S",
                                    options=("--fixtures", str(part)))

    def test_other_fixtures_with_two_errors_than_the_repository_s(self):
        part = self.scratch / "part"
        shutil.copytree(self.two_errors, part)
        self.assert_not_conformance("; fixtures: NOT THE REPOSITORY'S", options=("--two-errors", str(part)))

    def test_failure_outweighs_another_executable(self):
        self.set_recipe(stand_in.recipe("check: %s: its entry address is 0", 1))
        self.assertEqual(self.run_with("program-status"), 1, self.output)
        self.assertIn(": FAILED; 7 of 7 fixtures ran, 5 passed, 2 failed, 0 skipped; ", self.conformance)
        self.assertIn("NOT THE OFFICIAL ONE: its entry address is 0", self.conformance)
        self.assertEqual(self.last, "result: FAILED; conformance fixtures FAILED, two errors PASSED")

    def test_failure_with_two_errors_on_another_executable(self):
        self.set_recipe(stand_in.recipe("check: %s: its entry address is 0", 1))
        self.assertEqual(self.run_with("reports-the-last-error"), 1, self.output)
        self.assertEqual(self.last, "result: FAILED; conformance fixtures NOT CONFORMANCE, two errors FAILED")

    def test_skipped_fixture_on_another_executable(self):
        self.set_recipe(stand_in.recipe("check: %s: its entry address is 0", 1))
        self.add("a/other.case", HELP.replace("argument:", "needs: a blue moon\nargument:"))
        self.assertEqual(self.run_with(), 3, self.output)
        self.assertIn("NOT THE OFFICIAL ONE: its entry address is 0", self.conformance)
        self.assertEqual(self.last, "result: INCOMPLETE; conformance fixtures INCOMPLETE, two errors PASSED")


    def test_skipped_fixture_with_two_errors_on_another_executable(self):
        """What was not run outweighs what the executable is."""
        self.set_recipe(stand_in.recipe("check: %s: its entry address is 0", 1))
        self.add("skipped.expect", "needs: a blue moon\n" + TWO_ERRORS, b"one\nxx@ @\n", self.two_errors)
        self.assertEqual(self.run_with(), 3, self.output)
        self.assertEqual(self.last, "result: INCOMPLETE; conformance fixtures NOT CONFORMANCE, two errors INCOMPLETE")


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

    def test_link_to_the_executable(self):
        """The report and the question to the recipe name the file, not the
        link, which may point elsewhere the next day."""
        self.add_all()
        vertex = self.scratch / "vertex"
        link = self.scratch / "link"
        link.symlink_to(vertex)
        self.assertEqual(self.run_with(), 0, self.output)
        direct = self.output
        self.assertEqual(self.run_on(link), 0, self.output)
        self.assertEqual(self.output, direct)
        self.assertIn(f" {vertex.resolve()} (", direct.split("\n", 1)[0])

    def test_start_that_does_not_depend_on_the_caller(self):
        """The stand-in works only in the environment and with the standard
        input that the runner promises."""
        self.add_all()
        self.assertEqual(self.run_with("wants-its-own-environment", env=os.environ | {"VERTEX_OTHER": "1"}), 0, self.output)
        with open(__file__, "rb") as other:
            self.assertEqual(self.run_with("wants-dev-null", stdin=other), 0, self.output)

    def test_time_limit_when_none_is_given(self):
        run = subprocess.run([sys.executable, "-I", str(HERE / "run.py"), "--help"], stdin=subprocess.DEVNULL,
                             capture_output=True, text=True, timeout=60, check=False)
        self.assertRegex(run.stdout, r"how long one process may run \(default:\s+60\)")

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
        self.assertEqual(self.last, "result: REFUSED; the executable changed during the run")
        self.assertNotIn("PASSED", self.output)


class TheFixturesTest(unittest.TestCase):
    """The fixtures of the repository, read and not run."""

    @classmethod
    def setUpClass(cls):
        cls.fixtures, cls.problems = fixture.read_all(HERE / "fixtures")
        cls.two_errors, cls.problems_of_two = fixture.read_all(HERE / "two-errors", two_errors=True)
        cls.specification = (HERE.parents[1] / "docs/specification/language-v0.1.md").read_text(encoding="utf-8")

    def test_every_file_is_a_fixture(self):
        self.assertEqual(self.problems + self.problems_of_two, [])
        self.assertGreater(len(self.fixtures), 0)
        self.assertGreater(len(self.two_errors), 0)

    def test_there_are_as_many_as_counts_txt_says(self):
        self.assertEqual(fixture.stated_counts(HERE / "counts.txt"),
                         {"fixtures": len(self.fixtures), "two-errors": len(self.two_errors)})

    def test_every_section_exists(self):
        sections = set(re.findall(r"(?m)^#+ (\d+(?:\.\d+)?)\.? ", self.specification))
        for one in self.fixtures + self.two_errors:
            with self.subTest(one.name):
                self.assertLessEqual(set(one.section.split(", ")), sections)

    def test_every_kind_of_section_6_2_is_expected_somewhere_and_no_other(self):
        table = self.specification.split("| Kind | Reported for | Position |", 1)[1].split("\n\n", 1)[0]
        kinds = set(re.findall(r"(?m)^\| `([a-z-]+)` \|", table))
        self.assertEqual(len(kinds), 14)
        self.assertEqual({one.error.kind for one in self.fixtures if one.error}, kinds)

    def test_every_fixture_the_document_names_exists(self):
        names = {one.name for one in self.fixtures + self.two_errors}
        document = (HERE / "FIXTURES.md").read_text(encoding="utf-8")
        named = set(re.findall(r"`(\d[\d.]*-[a-z-]+/[a-z0-9-]+)`", document))
        self.assertGreater(len(named), 20)
        self.assertEqual(named - names, set())

    def test_those_with_two_errors_test_the_order_of_errors(self):
        for one in self.two_errors:
            with self.subTest(one.name):
                self.assertIn("6.2", one.section.split(", "))


class FilesTest(unittest.TestCase):
    def test_every_file_of_tests_is_run(self):
        """One that MODULES leaves out would fail nothing. The tests on real
        executables are a run of their own."""
        files = {path.stem for path in HERE.glob("test_*.py")} - {"test_runner", "test_official"}
        self.assertEqual({module.__name__ for module in MODULES} - {"__main__"}, files)


PROCESSES = 4
MODULES = (sys.modules["__main__"], test_parts, test_wrong_passes)


def every_test(suite):
    """The names of a suite's tests, as the command line takes them."""
    for one in suite:
        if isinstance(one, unittest.TestSuite):
            yield from every_test(one)
        else:
            yield one.id().removeprefix("__main__.")


def run_side_by_side(names):
    """Runs the tests in PROCESSES processes, and returns the exit status: 0
    only when every process passed and together they ran as many tests as
    there are names, and there are some. The tests share nothing, and mostly
    wait for the processes they start. No process is started without a name:
    it would run this function again."""
    started = time.monotonic()
    shares = [names[first::PROCESSES] for first in range(PROCESSES)]
    parts = [subprocess.Popen([sys.executable, "-I", __file__, *share], stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
             for share in shares if share]
    outputs = [part.communicate()[0] for part in parts]
    ran = sum(int(count) for output in outputs for count in re.findall(r"^Ran (\d+) tests? in ", output, re.MULTILINE))
    passed = 0 < ran == len(names) and all(part.returncode == 0 for part in parts)
    for output in outputs:
        last = output.rstrip().rsplit("\n", 1)[-1]
        if not passed or last != "OK":
            print(output)
    print(f"Ran {ran} tests of {len(names)} in {time.monotonic() - started:.1f} s, in {len(parts)} processes")
    print("OK" if passed else "FAILED")
    return 0 if passed else 1


if __name__ == "__main__":
    if len(sys.argv) > 1:
        unittest.main()
    load = unittest.defaultTestLoader.loadTestsFromModule
    sys.exit(run_side_by_side([name for module in MODULES for name in every_test(load(module))]))
