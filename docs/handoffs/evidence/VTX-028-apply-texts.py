"""Applies ADR-0014's texts to a copy of the specification and checks them:
each old text or anchor occurs exactly once in the specification, and each
new text occurs verbatim in the record (as a quoted line, "> " removed).
Writes the changed copy and prints what it checked; `diff -u` shows the rest.

y1 is the text put forward for acceptance (VTX-028's second step); option3
is the text Y1 would take if the owner chose option 3's treatment of the
signals a process arranges; option2 is the text put forward if Y1 were
refused.

usage: python3 -I apply_texts.py <specification> <record> <answer: y1|option3|option2> <output>
"""

import sys

LEAD_OLD = "A trap does three things and nothing else (T1):"
LEAD_Y1 = "A trap does three things and nothing else (T1, Y1):"
ITEM1_OLD = "1. blocks SIGPIPE with `rt_sigprocmask`, ignoring the result;"
ITEM1_Y1 = "1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, ignoring the result;"
ITEM1_OPTION3 = "1. blocks every signal that `rt_sigprocmask` can block, ignoring the result;"
STATUS_OLD = (
    "The status is 70 whether standard error is open, closed, or a pipe whose reader has gone; "
    "in the last two cases no message appears."
)
STATUS_Y1 = [
    "It is 70 as well under a limit on the size of the files a process may write (`RLIMIT_FSIZE`, "
    "which `ulimit -f` sets).",
    "Where the limit applies to standard error, it caps how much of the message can be written: at most "
    "the part before the limit, and nothing when the write would start at or past it (Y1).",
]
WAITS = (
    "The guarantee holds once the `write` returns: the write is blocking, so a trap waits as long as "
    "any write to standard error would."
)
SUCH_A_SIGNAL = (
    "Such a signal can come from another process, from the terminal or from the kernel, for example SIGKILL "
    "from the out-of-memory killer, SIGXCPU at a limit on processor time, or a timer set before the program "
    "started; or the write can raise it because a process asked the system to signal the program when what "
    "it writes to changes, as `O_ASYNC` with `F_SETOWN` does."
)
FILTER = (
    "The status is not specified either when a filter on system calls keeps one of the trap's calls from being "
    "executed, or ends or signals the process at one of them (Y1)."
)
OUTSIDE = [
    "A signal that is not blocked when it arrives can still end the process, SIGPIPE and SIGXFSZ among them "
    "when they arrive before step 1, and the status is then not specified.",
    SUCH_A_SIGNAL,
    FILTER,
]
OUTSIDE_OPTION3 = [
    "A signal that is not blocked when it arrives can still end the process, and the status is then not "
    "specified: SIGKILL, which no process can block, and any signal that arrives before step 1.",
    "While the trap waits on its write, only SIGKILL can end the process and only SIGSTOP can stop it, and "
    "a trap in a background job writes its message to its terminal even when the terminal's TOSTOP setting "
    "would stop the job.",
    FILTER,
]
# Option 2 blocks SIGPIPE alone and would cite the record, Y1 being refused
# (R111-2, pull request #111).
OUTSIDE_OPTION2 = [
    "A signal that is not blocked when it arrives can still end the process, SIGPIPE among them when it "
    "arrives before step 1, and the status is then not specified.",
    SUCH_A_SIGNAL,
    FILTER.replace("(Y1)", "(ADR-0014)"),
]
STATUS_OPTION2 = (
    "The status is 70 whether standard error is open, closed, or a pipe whose reader has gone, except as "
    "the next paragraph says; when it is closed or the reader has gone, no message appears."
)
LIMIT_OPTION2 = (
    "Under a limit on the size of the files a process may write (`RLIMIT_FSIZE`, which `ulimit -f` sets), "
    "when standard error is a file the limit applies to and the trap's write would start at or past the "
    "limit, the operating system may end the process instead of letting the write fail, as Linux does with "
    "the signal SIGXFSZ unless the process that started the program ignores or blocks it. The process then "
    "exits with none of the statuses of this section and no message appears. A limit that falls inside the "
    "message cuts the write short, and the status is 70 (ADR-0014)."
)
C13_OLD = "This is the rule of section 5.2 for a trap."
C13_OPTION2 = "This is the rule of section 5.2 for a trap, except for what section 5.2 says of a limit on file size."
AUTHORITY_OLD = "the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012."
AUTHORITY_NEW = "the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0014."
RECORDS_OLD = "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0012 in `docs/decisions/`."
RECORDS_NEW = "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0014 in `docs/decisions/`."


def once(text, old):
    count = text.count(old)
    print("%d occurrence(s) of: %s" % (count, old[:70]))
    if count != 1:
        sys.exit("not exactly once")


def plan(answer):
    """The new texts that must be the record's, and the replacements."""
    if answer in ("y1", "option3"):
        item1, outside = (ITEM1_Y1, OUTSIDE) if answer == "y1" else (ITEM1_OPTION3, OUTSIDE_OPTION3)
        news = [LEAD_Y1, item1] + STATUS_Y1 + outside
        steps = [
            (LEAD_OLD, LEAD_Y1),
            (ITEM1_OLD, item1),
            (STATUS_OLD, "\n".join([STATUS_OLD] + STATUS_Y1)),
            (WAITS, "\n".join([WAITS] + outside)),
        ]
        return news, steps
    if answer == "option2":
        news = [STATUS_OPTION2, LIMIT_OPTION2, C13_OPTION2] + OUTSIDE_OPTION2
        steps = [
            (STATUS_OLD, STATUS_OPTION2),
            (WAITS, WAITS + "\n" + "\n".join(OUTSIDE_OPTION2) + "\n\n" + LIMIT_OPTION2),
            (C13_OLD, C13_OPTION2),
        ]
        return news, steps
    sys.exit("unknown answer")


def main():
    spec_path, record_path, answer, out = sys.argv[1:5]
    spec = open(spec_path).read()
    record = open(record_path).read()
    quoted = {line.strip()[2:] for line in record.splitlines() if line.strip().startswith("> ")}
    news, steps = plan(answer)
    for new in news:
        print("in the record verbatim: %s: %s" % (new in quoted, new[:70]))
        if new not in quoted:
            sys.exit("a new text is not the record's")
    for old, new in steps + [(AUTHORITY_OLD, AUTHORITY_NEW), (RECORDS_OLD, RECORDS_NEW)]:
        once(spec, old)
        spec = spec.replace(old, new)
    open(out, "w").write(spec)


main()
