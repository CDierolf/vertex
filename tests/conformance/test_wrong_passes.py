"""Tests that nothing wrong is passed: one for each of the defects that a
runner with one line changed passed (the mutator's report on 6a34823), and
for each that the runner itself passed (the reviewer's report on f4b0370, and
R125-GPT-1, ChatGPT's review of 2db5d02).

`test_runner.py` runs them. In each, only one thing is wrong, and a runner
that does not look there says PASSED.
"""

import os
import shutil

import stand_in
from runner_tree import ACCEPTED, HELP, PATH_CASE, REJECTED, REPLACES, TRAPS, USAGE_ERROR, RunnerTest

OVERFLOW = TRAPS.replace("division by zero", "integer overflow in division")
# An argument with ESC, a line feed, U+202E, a backslash and a byte that is no
# part of a UTF-8 sequence.
ODD_ARGUMENT = USAGE_ERROR.replace("argument: frob\n", "argument: frob\\x1b[2J\\n\\xe2\\x80\\xae\\x5cok\\xff\n")
CHECKS = PATH_CASE.replace("one\\nxx@", "text\\n").replace(
    "compiler: 1\nerror: 2:3 invalid-token\npath: a.vtx\n", "compiler: 0\n")
ODD_SOURCE = PATH_CASE.replace("argument: a.vtx", "argument: a\\x1b[2J\\x0ab\\xff.vtx").replace(
    "compiler: 1\nerror: 2:3 invalid-token\npath: a.vtx\n", "compiler: 2\n")
NOT_READABLE = "its owner may not read it, its mode is {}, so the runner cannot look into it"


class SecondBuildTest(RunnerTest):
    """The first build, and what it built, are right in all of these but the
    last two. The second is held to what the first is (R125-GPT-1)."""

    def setUp(self):
        super().setUp()
        self.add("a/accepted.expect", ACCEPTED, b"text\n")

    def assert_only(self, defect, fault):
        """That one fault is all that the runner says of the fixture."""
        self.assertEqual(self.assert_noticed(defect, "a/accepted").strip(), fault)

    def test_second_build_that_fails_after_writing_the_same(self):
        self.assert_only("second-build-fails-after-writing",
                         "second build: exit status 1, expected 0; on standard error ''")

    def test_second_build_that_writes_no_output(self):
        self.assert_only("second-build-writes-no-output", "second build: 'out': there is no output")

    def test_builds_that_differ_after_the_first_pages(self):
        self.assert_noticed("differs-late-between-builds", "a/accepted", "two builds of the same source differ")

    def test_second_build_that_writes_one_byte_more(self):
        size = len(stand_in.elf())
        self.assert_only("second-build-writes-one-byte-more",
                         f"two builds of the same source differ: {size} and {size + 1} bytes, first at {size}")

    def test_second_build_that_leaves_the_output_empty(self):
        size = len(stand_in.elf())
        self.assert_only("second-build-writes-an-empty-output",
                         f"two builds of the same source differ: {size} and 0 bytes, first at 0")

    def test_second_build_of_a_program_that_traps(self):
        """The two further runs of the program do not stand in for it."""
        self.add("a/trap.expect", TRAPS, b"TRAP\n")
        said = self.assert_noticed("second-build-fails-after-writing", "a/trap")
        self.assertEqual(said.strip(), "second build: exit status 1, expected 0; on standard error ''")

    def test_second_output_that_its_owner_may_not_read(self):
        self.assert_only("second-build-not-readable", f"second build: 'out': {NOT_READABLE.format('0100')}")

    def test_second_build_that_changes_the_mode_of_its_directory(self):
        self.assert_only("second-build-directory-with-mode-0755", "second build: '.': its mode was 0700, is 0755")

    def test_second_build_whose_output_may_not_be_executed(self):
        self.assert_only("second-build-not-executable", "second build: 'out': not executable, its mode is 0644")

    def test_second_build_that_ignores_the_umask(self):
        self.assert_only("second-build-ignores-the-umask", "second build: 'out': its mode is 0777 under the umask 022")

    def test_second_build_that_writes_to_standard_output(self):
        self.assert_only("second-build-writes-to-standard-output",
                         "second build: standard output has 'hello\\n', expected nothing")

    def test_second_build_that_warns(self):
        reasons = self.assert_noticed("second-build-warns", "a/accepted",
                                      "second build: standard error has 'accepted.vtx:1:1: warning: an unused variable\\n'")
        self.assertEqual(len(reasons.strip().split("\n")), 1, reasons)

    def test_second_build_that_leaves_another_file(self):
        self.assert_only("second-build-second-file", "second build: 'out.map': new, a regular file")

    def test_second_build_that_changes_the_source(self):
        reasons = self.assert_noticed("second-build-changes-the-source", "a/accepted",
                                      "second build: 'accepted.vtx': it held 5 bytes, ")
        self.assertEqual(len(reasons.strip().split("\n")), 1, reasons)

    def test_second_output_that_is_a_link_to_the_right_bytes(self):
        self.assert_only("second-build-output-is-a-link",
                         "second build: 'out': the output path does not name a regular file")

    def test_second_output_that_is_a_fifo(self):
        """It is not opened: nobody writes to it, so that would never end."""
        self.assert_only("second-build-output-is-a-fifo",
                         "second build: 'out': the output path does not name a regular file")

    def test_first_output_that_is_a_link(self):
        """No second build is made: the fault is said once."""
        self.assert_only("output-is-a-link", "build: 'out': the output path does not name a regular file")

    def test_first_output_that_is_a_fifo(self):
        self.assert_only("output-is-a-fifo", "build: 'out': the output path does not name a regular file")


class ModeTest(RunnerTest):
    """An output whose owner may not read it cannot be looked into, and in a
    directory that keeps its owner out nothing can be read, taken away or
    removed. Neither may end the run before the fixtures that come later have
    run."""

    def setUp(self):
        super().setUp()
        self.add("a/accepted.expect", ACCEPTED, b"text\n")
        self.add("b/rejected.expect", REJECTED, b"one\nxx@\n")

    def assert_goes_on(self, defect, *faults, **start):
        said = self.assert_noticed(defect, "a/accepted", *faults, **start)
        self.assertIn("pass  b/rejected\n", self.output)
        self.assertNotIn("Traceback", self.output)
        return [line.strip() for line in said.strip().split("\n")]

    def test_output_that_its_owner_may_only_execute(self):
        fault = f"build: 'out': {NOT_READABLE.format('0100')}"
        self.assertEqual(self.assert_goes_on("not-readable"), [fault])

    def test_output_without_any_mode(self):
        self.assertEqual(self.assert_goes_on("without-any-mode"),
                         ["build: 'out': not executable, its mode is 0000",
                          f"build: 'out': {NOT_READABLE.format('0000')}"])

    def test_output_that_its_group_may_read_and_its_owner_not(self):
        self.assertEqual(self.assert_goes_on("readable-by-its-group"), [f"build: 'out': {NOT_READABLE.format('0140')}"])

    def test_build_that_changes_the_mode_of_its_directory(self):
        """Each step finds the directory as it was at first, so each says
        what it did itself, and nothing else is wrong."""
        for mode in ("0755", "0500", "0100", "0600", "0400", "0000"):
            with self.subTest(mode):
                self.assertEqual(self.assert_goes_on(f"directory-with-mode-{mode}"),
                                 [f"{step}: '.': its mode was 0700, is {mode}" for step in ("build", "second build")])

    def test_check_that_changes_the_mode_of_its_directory(self):
        self.assertEqual(self.assert_goes_on("check-opens-the-directory-to-all"), ["check: '.': its mode was 0700, is 0755"])

    def test_program_that_changes_the_mode_of_its_directory(self):
        self.assertEqual(self.assert_goes_on("program-opens-the-directory-to-all"),
                         ["program: '.': its mode was 0700, is 0755"])

    def test_command_line_that_changes_the_mode_of_its_directory(self):
        self.add("a/replaces.case", REPLACES)
        self.assert_noticed("directory-with-mode-0500", "a/replaces", "vertex: '.': its mode was 0700, is 0500")
        self.assertNotIn("Traceback", self.output)

    def test_step_that_takes_its_directory_away(self):
        """Review R135-4. The fixture ends there. What is found under the
        directory's name is not the runner's: it is not read or removed."""
        scratch = self.scratch / "tmp"
        scratch.mkdir()
        for defect, left in (("check-removes-its-directory", 0), ("renames-its-directory", 1),
                             ("puts-another-directory-in-its-place", 2), ("puts-a-link-in-its-place", 2)):
            with self.subTest(defect):
                said = self.assert_goes_on(defect, env={**os.environ, "TMPDIR": str(scratch)})
                self.assertEqual(said, ["'.': a step took the directory it ran in away, or put something else in its place"])
                self.assertEqual(len([*scratch.iterdir()]), left)
                shutil.rmtree(scratch)
                scratch.mkdir()

    def test_fixture_that_shuts_its_own_directory(self):
        """That is the mode each step gives back, and the directory is removed
        at the end all the same."""
        for mode in ("0500", "0300"):
            with self.subTest(mode):
                self.add("a/check.case", CHECKS.replace("argument: check", f"make: mode . {mode}\nargument: check", 1))
                self.assertEqual(self.run_with(), 0, self.output)
                self.assertNotIn("Traceback", self.output)

    def test_directory_in_the_directory_that_keeps_its_owner_out(self):
        """What it holds is compared, and its mode stays."""
        shut = REPLACES.replace(
            "make: file target", "make: directory sub\nmake: file sub/kept text\\n\nmake: mode sub {}\nmake: file target")
        for mode in ("0000", "0600"):
            with self.subTest(mode):
                self.add("a/replaces.case", shut.format(mode))
                self.assertEqual(self.run_with(), 0, self.output)
        self.add("a/replaces.case", shut.replace("make: mode sub {}\n", "make: directory sub/sub\nmake: mode sub/sub 0000\nmake: mode sub 0000\n"))
        self.assertEqual(self.run_with(), 0, self.output)
        self.add("a/replaces.case", shut.format("0700"))
        self.assert_noticed("fills-and-shuts-a-subdirectory", "a/replaces", "vertex: 'sub/left-behind': new, a regular file",
                            "vertex: 'sub': its mode was 0700, is 0600")


class ProgramTest(RunnerTest):
    """The program exits with 7 and writes nothing, as the fixture says."""

    def setUp(self):
        super().setUp()
        self.add("a/accepted.expect", ACCEPTED, b"text\n")

    def test_program_that_leaves_a_file(self):
        self.assert_noticed("program-writes-a-file", "a/accepted", "program: 'left-behind': new, a regular file")

    def test_program_that_closes_its_streams_and_does_not_end(self):
        self.assert_noticed("program-closes-its-streams-and-waits", "a/accepted",
                            "program: still running after 2 s, expected 7", seconds=2)

    def test_program_whose_child_keeps_its_streams_open(self):
        self.assert_noticed("program-leaves-a-child", "a/accepted",
                            "program: still running after 2 s, expected 7", seconds=2)


class SourceTest(RunnerTest):
    """`build` does what it has to, and something to the source beside it."""

    def assert_seen(self, defect, *words):
        self.add("a/accepted.expect", ACCEPTED, b"text\n")
        self.assert_noticed(defect, "a/accepted", *(f"build: 'accepted.vtx': {some}" for some in words))

    def test_source_with_other_text(self):
        self.assert_seen("changes-the-source", "it held 5 bytes, ")

    def test_source_written_again_with_the_same_text(self):
        self.assert_seen("writes-the-source-again", "it held 5 bytes, ")

    def test_source_replaced_by_a_copy(self):
        self.assert_seen("replaces-the-source", "another file under the same name")

    def test_source_with_another_mode(self):
        self.assert_seen("changes-the-mode-of-the-source", "its mode was 0644, is 0600")

    def test_source_that_is_gone(self):
        """A rejected one, since there is no second build that would miss it."""
        self.add("a/rejected.expect", REJECTED, b"one\nxx@\n")
        self.assert_noticed("removes-the-source", "a/rejected", "build: 'rejected.vtx': gone")

    def test_file_left_in_a_subdirectory(self):
        self.add("a/replaces.case", REPLACES.replace("make: file target", "make: directory sub\nmake: file target"))
        self.assert_noticed("writes-into-a-subdirectory", "a/replaces", "vertex: 'sub/left-behind': new, a regular file")


class CountsTest(RunnerTest):
    """A fixture that is lost, or in the other set, fails nothing. The
    repository says in `counts.txt` how many there are. There are 7 here, and
    1 with two errors."""

    def setUp(self):
        super().setUp()
        self.add_all()

    def assert_refused(self, reason):
        self.assertEqual(self.run_with(), 2, self.output)
        self.assertEqual(self.last, f"result: REFUSED; {reason}; none was run")
        self.assertNotIn("pass  ", self.output)

    def test_lost_conformance_fixture(self):
        self.state("fixtures: 8\ntwo-errors: 1\n")
        self.assert_refused("fixtures/ has 7 fixtures, and counts.txt says 8")

    def test_conformance_fixture_that_is_not_counted_yet(self):
        self.state("fixtures: 6\ntwo-errors: 1\n")
        self.assert_refused("fixtures/ has 7 fixtures, and counts.txt says 6")

    def test_lost_fixture_with_two_errors(self):
        self.state("fixtures: 7\ntwo-errors: 2\n")
        self.assert_refused("two-errors/ has 1 fixtures, and counts.txt says 2")

    def test_fixture_in_the_other_set(self):
        self.state("fixtures: 6\ntwo-errors: 2\n")
        self.assert_refused("fixtures/ has 7 fixtures, and counts.txt says 6; two-errors/ has 1 fixtures, and counts.txt says 2")

    def test_counts_that_cannot_be_read(self):
        form = "counts.txt: not the two lines `fixtures: NUMBER` and `two-errors: NUMBER`"
        for name, text in (("nothing", ""), ("one line", "fixtures: 7\n"), ("another order", "two-errors: 1\nfixtures: 7\n"),
                           ("no number", "fixtures: seven\ntwo-errors: 1\n"), ("a third line", "fixtures: 7\ntwo-errors: 1\nmore: 1\n")):
            with self.subTest(name):
                self.state(text)
                self.assert_refused(form)
        self.counts.unlink()
        self.assertEqual(self.run_with(), 2, self.output)
        self.assertRegex(self.last, "^result: REFUSED; counts.txt: .*No such file or directory.*; none was run$")

    def test_other_directories_are_not_counted(self):
        """They are no conformance in any case, whatever they hold."""
        part = self.scratch / "part"
        self.add("seven.expect", ACCEPTED, b"text\n", part)
        self.assertEqual(self.run_with("none", "--fixtures", str(part)), 4, self.output)
        self.assertIn("; 1 of 1 fixtures ran, 1 passed, 0 failed, 0 skipped; ", self.conformance)

    def test_the_repository_s_directory_under_another_name_is_counted(self):
        self.state("fixtures: 8\ntwo-errors: 1\n")
        link = self.scratch / "link"
        link.symlink_to(self.fixtures)
        self.assertEqual(self.run_with("none", "--fixtures", str(link)), 2, self.output)
        self.assertEqual(self.last, "result: REFUSED; fixtures/ has 7 fixtures, and counts.txt says 8; none was run")

    def test_the_other_set_is_counted_when_one_is_given(self):
        part = self.scratch / "part"
        self.add("seven.expect", ACCEPTED, b"text\n", part)
        self.state("fixtures: 7\ntwo-errors: 2\n")
        self.assertEqual(self.run_with("none", "--fixtures", str(part)), 2, self.output)
        self.assertEqual(self.last, "result: REFUSED; two-errors/ has 1 fixtures, and counts.txt says 2; none was run")


class StandardErrorTest(RunnerTest):
    """What the compiler writes there. `check` and `build` with status 0:
    nothing (section 6.2, Q2). `--help` and `-h`: what they like (ADR-0010,
    "Follow-up"). And no line of any of them that is not escaped (section 6.2,
    C5)."""

    def test_warning_for_an_accepted_source(self):
        self.add("a/accepted.expect", ACCEPTED, b"text\n")
        warning = "standard error has 'accepted.vtx:1:1: warning: an unused variable\\n', and section 6.2"
        said = self.assert_noticed("warns", "a/accepted", f"check: {warning}")
        self.assertIn(f"build: {warning}", said)

    def test_warning_for_an_accepted_command_line(self):
        self.add("a/replaces.case", REPLACES)
        self.assert_noticed("warns", "a/replaces", "vertex: standard error has 'ok.vtx:1:1: warning: ")

    def test_line_that_is_no_warning(self):
        """Section 6.2 excludes it too, whatever it says (Q2)."""
        self.add("a/accepted.expect", ACCEPTED, b"text\n")
        self.add("a/check.case", CHECKS)
        self.add("a/replaces.case", REPLACES)
        line = ("standard error has 'vertex: no error found\\n', and section 6.2 lets `check` and `build` write nothing there "
                "with status 0 (Q2)")
        for fixture, step in (("a/accepted", "check"), ("a/accepted", "build"), ("a/check", "vertex"), ("a/replaces", "vertex")):
            with self.subTest(fixture, step=step):
                self.assert_noticed("speaks", fixture, f"{step}: {line}")

    def test_line_beside_the_usage(self):
        """Of its text only rule 2 of section 6.2 is asked, so a byte that is
        no argument's may stand there. The last line has the form of a header
        and no kind of the table."""
        for option in ("--help", "-h"):
            self.add(f"a/{option.strip('-')}.case", HELP.replace("--help", option))
        for defect in ("line-beside-the-usage", "byte-beside-the-usage", "form-beside-the-usage"):
            with self.subTest(defect):
                self.assertEqual(self.run_with(defect), 0, self.output)

    def test_line_beside_the_usage_that_is_not_escaped(self):
        self.add("a/help.case", HELP)
        for defect, words in (("escape-beside-the-usage", "standard error has U+001B, not escaped"),
                              ("header-beside-the-usage", "a diagnostic where none can be: 'ok.vtx:1:1: error[syntax]: x'")):
            with self.subTest(defect):
                self.assert_noticed(defect, "a/help", f"vertex: {words}")

    def test_arguments_that_are_escaped(self):
        self.add("a/usage.case", ODD_ARGUMENT)
        self.add("a/source.case", ODD_SOURCE)
        self.assertEqual(self.run_with(), 0, self.output)

    def test_line_feed_of_an_argument_as_it_is(self):
        """Whether the characters beside it are escaped, or are left out."""
        self.add("a/usage.case", ODD_ARGUMENT)
        self.add("a/source.case", ODD_SOURCE)
        for defect in ("raw-line-feed", "only-the-line-feed"):
            for fixture in ("a/usage", "a/source"):
                with self.subTest(defect, fixture=fixture):
                    self.assert_noticed(defect, fixture, "vertex: standard error has a line feed of an argument, not escaped")

    def test_byte_of_an_argument_as_it_is(self):
        self.add("a/usage.case", ODD_ARGUMENT)
        self.add("a/source.case", ODD_SOURCE)
        for fixture in ("a/usage", "a/source"):
            with self.subTest(fixture):
                self.assert_noticed("raw-byte", fixture, "vertex: standard error has a byte of an argument, not escaped")

    def test_byte_of_the_compilers_own_words(self):
        """Rule 1 is for the arguments. For the rest of such a line C5 has
        rule 2 alone."""
        self.add("a/usage.case", ODD_ARGUMENT)
        self.add("a/source.case", ODD_SOURCE)
        self.assertEqual(self.run_with("byte-of-its-own"), 0, self.output)

    def test_byte_in_the_message_of_a_rejected_source(self):
        """How a message writes it, the specification does not say: rule 1 is
        for paths, and only rule 2 is for messages too. So nothing is
        asserted, whether the source has the byte or not, and with a path that
        has it as well."""
        self.add("a/none.expect", REJECTED, b"one\nxx@\n")
        self.add("a/source.expect", REJECTED, b"one\n\xffx@\n")
        self.add("a/path.case", PATH_CASE.replace("nxx@", "n\\xffx@").replace(" a.vtx", " a\\xff.vtx").replace(
            "path: a\\xff.vtx", "path: a\\x{ff}.vtx"))
        for defect in ("raw-byte-in-a-message", "quotes-the-source-as-it-is"):
            with self.subTest(defect):
                self.assertEqual(self.run_with(defect), 0, self.output)

    def test_line_with_the_form_of_a_header(self):
        """`error[syntax-of-usage]`, where no source has an error: that is no
        kind of the table, so the line is no diagnostic, and its form is the
        compiler's own (C5). With a kind of the table it is taken for one."""
        self.add("a/usage.case", USAGE_ERROR)
        self.add("a/source.case", ODD_SOURCE)
        self.assertEqual(self.run_with("form-of-its-own"), 0, self.output)
        for fixture in ("a/usage", "a/source"):
            with self.subTest(fixture):
                self.assert_noticed("diagnostic-with-status-2", fixture,
                                    "vertex: a diagnostic where none can be: 'ok.vtx:1:1: error[syntax]: ")

    def test_line_with_the_form_of_a_header_before_the_first(self):
        self.add("a/rejected.expect", REJECTED, b"one\nxx@\n")
        self.assertEqual(self.run_with("form-of-a-header-first"), 0, self.output)


class TrapMessageTest(RunnerTest):
    """The two messages of section 5.2 have the same first 14 bytes."""

    def test_each_is_the_one_expected(self):
        self.add("a/overflow.expect", OVERFLOW, b"OVERFLOW\n")
        self.add("a/zero.expect", TRAPS, b"TRAP\n")
        self.assertEqual(self.run_with(), 0, self.output)

    def test_overflow_where_a_division_by_zero_is_expected(self):
        self.add("a/zero.expect", TRAPS, b"OVERFLOW\n")
        self.assert_noticed("none", "a/zero", "program: standard error has 'vertex: trap: integer overflow in division\\n', "
                                              "expected 'vertex: trap: division by zero\\n'")

    def test_division_by_zero_where_an_overflow_is_expected(self):
        self.add("a/overflow.expect", OVERFLOW, b"TRAP\n")
        self.assert_noticed("none", "a/overflow", "program: standard error has 'vertex: trap: division by zero\\n', "
                                                  "expected 'vertex: trap: integer overflow in division\\n'")


class CompilerTest(RunnerTest):
    def test_kind_that_only_begins_as_the_right_one(self):
        """No header, and a line that is one only by what its message has."""
        self.add("a/rejected.expect", REJECTED, b"one\nxx@\n")
        for defect in ("longer-kind", "longer-kind-before-a-header"):
            with self.subTest(defect):
                self.assert_noticed(defect, "a/rejected", "rejected.vtx:2:3: error[invalid-tokens]")

    def test_more_output_than_any_fixture_can_need(self):
        """The diagnostic comes first, and is right."""
        self.add("a/rejected.expect", REJECTED, b"one\nxx@\n")
        self.assert_noticed("writes-too-much", "a/rejected", "check: wrote more than 67108864 bytes, expected 1", seconds=20)

    def test_usage_that_lacks_one_word(self):
        self.add("a/help.case", HELP)
        for word in ("build", "check", "-o"):
            with self.subTest(word):
                self.assert_noticed(f"usage-lacks {word}", "a/help", "the usage on standard output does not show the two forms")

    def test_mode_that_only_the_usual_umask_allows(self):
        self.add("a/replaces.case", REPLACES)
        self.assert_noticed("always-the-same-mode", "a/replaces", "build: 'out': its mode is 0755 under the umask 077")
