"""The expected results of VTX-028's second step, Y1 put forward for
acceptance, written before any text was changed: what the answer to each of
the guardian's seven points on `dc8835c` (pull request #110, comment
7857861867) and to R110-GPT-1 (review 6440995837) must make true, as checks
over the texts. A check of a phrase shows only that the words are there or
gone; the record's sections say why.

Extended, before the texts changed again, for the reports on `f955397`
(pull request #111): R111-1 and R111-2 (the reviewer agent, comment
7915294463) and the guardian agent's points on l.265, l.339, point 2 and
section 6 (comment 7915302775). Those checks are marked "#111". One earlier
expectation changes with them: section 5.2's filter sentence no longer says
"acts on the trap's calls", which reaches seccomp's ALLOW and LOG.

Extended again, before the texts changed, for the coordinator's request on
`0166590`: the choice section's list did not have a signal that another
process, the terminal or the kernel sends as the trap's write returns
(SIGTERM, SIGXCPU, a timer), which option 3 keeps and Y1 does not, nor each
option's outcome for every signal of the guardian agent's section 1 on
`f955397`; and a tracer that changes a call's arguments was not named among
what stays outside. Those checks are marked "#0166590". They were run, and
failed, before the texts changed; at the coordinator's request they are
committed with the texts, in one commit.

usage: python3 -I accept-checks.py <specification on main> <specification> <record> <handoff>

Prints one line for each check, "pass" or "FAIL", and exits 1 if any failed.
"""

import sys

OLD_IN_RECORD_ONLY_UNDER_REVIEW = [
    # point 3: the words that promised 70 against a signal arriving before step 1
    "a signal the trap does not block",
    # point 4: false of a refused exit_group
    "which the routine ignores",
    # point 6: true of SIGXFSZ only
    "With Y1 the case no longer arises",
    # R110-GPT-1: a promise of the message's length
    "the part before the limit appears",
    "the message is cut off where the limit falls",
    # #111, the guardian on l.265: reaches ALLOW and LOG
    "acts on the trap's calls",
    # #111, the guardian on l.339: section 5.3 does state a status
    "Section 5.3 states no such guarantee",
    # #111, R111-1: the SIGKILL reason given for SIGINT too
    "Withdraw 70 for SIGIO, SIGUSR1 and SIGINT, because each comes only because some process chose",
    # #111, R111-2: option 2's fourth text
    "at the ends of its first and third sentences",
]
GONE_FROM_SPEC = [
    # #0166590: a tracer is named in the record, and l.265 is not widened for it
    "tracer",
    "a signal the trap does not block",
    "the part before the limit appears",
    "A filter on system calls can end the process too",
    "nothing else (T1):",
    # #111
    "acts on the trap's calls",
]
IN_SECTION_5_2 = [
    # point 3
    "not blocked when it arrives",
    "before step 1",
    # point 4, narrowed by #111 (the guardian on l.265)
    "keeps one of the trap's calls from being executed, or ends or signals the process at one of them",
    # point 5
    "A trap does three things and nothing else (T1, Y1):",
    "1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, ignoring the result;",
    # R110-GPT-1: the status kept, the prefix capped, best effort kept
    "It is 70 as well under a limit on the size of the files a process may write",
    "at most the part before the limit",
    "The exit status is the guarantee and the message is best effort.",
]
UNCHANGED_SECTIONS = ["### 5.3 Program exit", "### 6.3 Compiler exit status"]
HEADER = [
    "the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0014.",
    "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0014 in `docs/decisions/`.",
]

failed = []


def check(name, ok):
    print("%s  %s" % ("pass" if ok else "FAIL", name))
    if not ok:
        failed.append(name)


def sections(text):
    """The text cut before each line that begins with '#', keyed by that line."""
    out, key, lines = {}, "", []
    for line in text.split("\n"):
        if line.startswith("#"):
            out[key] = "\n".join(lines)
            key, lines = line, []
        lines.append(line)
    out[key] = "\n".join(lines)
    return out


def record_parts(record):
    """The record before its '## Review' section, and that section on."""
    head, _, review = record.partition("\n## Review\n")
    return head, review


def quoted(record):
    return {line.strip()[2:] for line in record.split("\n") if line.strip().startswith("> ")}


def spec_checks(base, spec, record):
    old, new = sections(base), sections(spec)
    s52 = new.get("### 5.2 Traps", "")
    check("the specification has the same headings", list(old) == list(new))
    for title in UNCHANGED_SECTIONS:
        check("points 1 and 7: %s is unchanged" % title, old.get(title) == new.get(title))
    # Corrected after the first run on the changed texts: the header lies in
    # the title's section, which was not left out here and so was compared
    # whole. The title's section is now compared without lines 4 and 5.
    title = next(k for k in old if k.startswith("# "))
    others = [k for k in old if k not in ("", title, "### 5.2 Traps")]
    check("nothing changes outside the header and section 5.2", all(old[k] == new.get(k) for k in others))
    kept_old, kept_new = old[title].split("\n"), new.get(title, "").split("\n")
    check("in the title's section, only lines 4 and 5 change",
          len(kept_old) == len(kept_new) and [i for i, (a, b) in enumerate(zip(kept_old, kept_new)) if a != b] == [3, 4])
    for phrase in GONE_FROM_SPEC:
        check("gone from the specification: %s" % phrase, phrase not in spec)
    for phrase in IN_SECTION_5_2:
        check("in section 5.2 once: %s" % phrase, s52.count(phrase) == 1)
    check("point 5: no '(T1)' alone in section 5.2", "(T1)" not in s52)
    for line in HEADER:
        check("the header: %s" % line[:60], any(line in kept for kept in spec.split("\n")[3:5]))
    added = [line for line in spec.split("\n") if line and line not in base.split("\n")]
    quotes = quoted(record)
    check("every changed line of the specification (%d) is quoted in the record verbatim" % len(added),
          bool(added) and all(line in quotes or line.startswith(("Decision authority:", "Decision records:"))
                              for line in added))


def record_checks(record):
    head, review = record_parts(record)
    check("the record has a '## Review' section", bool(review))
    for phrase in OLD_IN_RECORD_ONLY_UNDER_REVIEW:
        check("outside 'Review', the record no longer says: %s" % phrase, phrase not in head)
    check("status: put forward for acceptance, not 'Status: Proposed.'",
          head.startswith("# ") and "\nStatus: put forward for acceptance" in head)
    check("point 1: the record says Y1 narrows nothing C13 promises", "narrows nothing that C13 promises" in head)
    beyond = sections(record).get("## Beyond the question", "")
    check("point 7: 'Beyond the question' names section 5.3", "section 5.3" in beyond)
    for signal in ("SIGQUIT", "SIGSEGV", "SIGSYS", "SIGXCPU", "SIGABRT"):
        check("point 6: 'Beyond the question' names %s for core files" % signal, signal in beyond)
    told = sections(record).get("## Which row accepts it, and what the owner is told", "")
    check("point 2: the owner is told that withdrawing 70 for SIGIO, SIGUSR1 and SIGINT is a choice",
          "SIGIO, SIGUSR1 and SIGINT" in told and "choice" in told)
    check("point 4: the record cites R11, the run of a refused exit_group", "R11" in head)
    check("point 4: the record gives the bytes after exit_group (76 65, jbe)", "76 65" in head)
    record_checks_111(record, head)
    record_checks_window(record, head)
    check("R110-GPT-1 and the guardian's points are answered under 'Review'",
          all(k in review for k in ("R110-GPT-1", "Point 1", "Point 7")))


def paragraph(text, start):
    """The line that begins with `start`, or ''."""
    return next((line for line in text.split("\n") if line.startswith(start)), "")


def record_checks_111(record, head):
    parts = sections(record)
    choice = parts.get("### Withdrawing 70 where option 3 keeps it: a choice", "")
    advice = paragraph(choice, "**Recommendation: Y1's treatment.**")
    check("#111 R111-1: the recommendation gives SIGINT its own reason, R12's condition",
          "SIGINT" in advice and "R12" in advice)
    check("#111 R111-1: the recommendation says option 3 closes the fifth row (R8, 300 of 300)",
          "300 of 300" in advice and "fifth row" in advice)
    check("#111 R111-1: the SIGKILL reason is the fourth row's", "fourth row" in advice and "SIGKILL" in advice)
    option2 = parts.get("### Option 2: leave the routine as it is, and say so in section 5.2", "")
    quotes2 = [line.strip()[2:] for line in option2.split("\n") if line.strip().startswith("> ")]
    check("#111 R111-2: option 2 quotes a third text that names SIGPIPE alone before step 1",
          any("SIGPIPE among them when it arrives before step 1" in q for q in quotes2))
    check("#111 R111-2: option 2's texts do not name SIGXFSZ as blocked", not any("SIGXFSZ among them" in q for q in quotes2))
    fifth3 = paragraph(head, "- **Section 5.3 is not touched either.**")
    check("#111 l.339: the reason for section 5.3 names its status, the result modulo 256", "modulo 256" in fifth3)
    check("#111 point 2: the signals during the wait are not counted as withdrawn", "not a withdrawal" in choice)
    check("#111 point 2: the middle mask is weighed", "middle mask" in choice and "SIGHUP" in choice and "SIGTTIN" in choice)
    check("#111 section 6: the record says the output departs from section 5.2 until the third step",
          "Between acceptance and the implementing step" in head and "departs from section 5.2" in head)


def middle_mask():
    """The eight bytes of the middle mask: every signal from 1 to 64 but those
    of termination and job control, bit n - 1 for signal n."""
    import signal
    exempt = ("SIGHUP", "SIGINT", "SIGQUIT", "SIGTERM", "SIGCONT", "SIGTSTP", "SIGTTIN", "SIGTTOU")
    mask = (1 << 64) - 1
    for name in exempt:
        mask &= ~(1 << (int(getattr(signal, name)) - 1))
    return " ".join("%02x" % b for b in mask.to_bytes(8, "little"))


def record_checks_window(record, head):
    parts = sections(record)
    choice = parts.get("### Withdrawing 70 where option 3 keeps it: a choice", "")
    listed = choice.split("**What each costs")[0]
    check("#0166590: the choice's list has a signal sent as the write returns, SIGTERM, SIGXCPU and a timer, run as R13",
          all(w in listed for w in ("SIGTERM", "SIGXCPU", "timer", "R13")))
    table = [line for line in choice.split("\n") if line.startswith("|")]
    check("#0166590: the choice section has a table with a column each for Y1, option 3 and the middle mask",
          len(table) > 2 and all(w in table[0] for w in ("Y1", "Option 3", "middle mask")))
    for case in ("SIGKILL", "fourth row", "fifth row", "SIGTERM", "SIGXCPU", "timer", "before step 1",
                 "waits on its write", "filter"):
        check("#0166590: the table has a row for: %s" % case, any(case in line for line in table[2:]))
    check("#0166590: the middle mask's bytes in the record are the ones computed here (%s)" % middle_mask(),
          middle_mask() in choice)
    told = parts.get("## Which row accepts it, and what the owner is told", "")
    owner = paragraph(told, "- **that withdrawing 70 for")
    check("#0166590: the owner is told of SIGTERM, SIGXCPU and a timer as the write returns",
          all(w in owner for w in ("SIGTERM", "SIGXCPU", "timer")))
    outside = parts.get("### What stays outside any answer", "")
    check("#0166590: what stays outside names a tracer that changes a call's arguments",
          "tracer" in outside and "arguments" in outside)


def handoff_checks(handoff):
    check("the handoff gives what the third step owes: at, below and past the limit",
          "at, below and past the limit" in handoff)
    check("the handoff gives what the third step owes: both trap messages", "both trap messages" in handoff)
    check("the handoff gives regressions apart from controls", "control" in handoff and "regression" in handoff)
    check("#111 section 6: the handoff no longer says ADR-0011 and ADR-0012 left the records they amended unedited",
          "as ADR-0011 and ADR-0012 left the records they amended" not in handoff)
    check("#111 section 6: the handoff names #104's pointer and a pointer at ADR-0005 T1 as a follow-up",
          "e612d55" in handoff and "pointer" in handoff and "ADR-0005" in handoff)
    check("#111 R111-1: the handoff no longer gives the SIGKILL reason for all three",
          "which it cannot make unconditional (SIGKILL through the same route)" not in handoff)
    check("#0166590: the handoff gives R13 and the signals sent as the write returns",
          "R13" in handoff and "SIGTERM" in handoff and "SIGXCPU" in handoff)


def main():
    base_path, spec_path, record_path, handoff_path = sys.argv[1:5]
    base, spec = open(base_path).read(), open(spec_path).read()
    record, handoff = open(record_path).read(), open(handoff_path).read()
    spec_checks(base, spec, record)
    record_checks(record)
    handoff_checks(handoff)
    print("%d failed" % len(failed))
    sys.exit(1 if failed else 0)


main()
