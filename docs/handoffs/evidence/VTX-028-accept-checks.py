"""The expected results of VTX-028's second step, Y1 put forward for
acceptance, written before any text was changed: what the answer to each of
the guardian's seven points on `dc8835c` (pull request #110, comment
7857861867) and to R110-GPT-1 (review 6440995837) must make true, as checks
over the texts. A check of a phrase shows only that the words are there or
gone; the record's sections say why.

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
]
GONE_FROM_SPEC = [
    "a signal the trap does not block",
    "the part before the limit appears",
    "A filter on system calls can end the process too",
    "nothing else (T1):",
]
IN_SECTION_5_2 = [
    # point 3
    "not blocked when it arrives",
    "before step 1",
    # point 4
    "acts on the trap's calls",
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
    check("R110-GPT-1 and the guardian's points are answered under 'Review'",
          all(k in review for k in ("R110-GPT-1", "Point 1", "Point 7")))


def handoff_checks(handoff):
    check("the handoff gives what the third step owes: at, below and past the limit",
          "at, below and past the limit" in handoff)
    check("the handoff gives what the third step owes: both trap messages", "both trap messages" in handoff)
    check("the handoff gives regressions apart from controls", "control" in handoff and "regression" in handoff)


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
