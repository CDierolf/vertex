"""Applies ADR-0014's texts to a copy of the specification and checks them:
each old text or anchor occurs exactly once in the specification, and each
new text occurs verbatim in the record (as a quoted line, "> " removed).
Writes the changed copy and prints what it checked; `diff -u` shows the rest.

usage: python3 -I apply_texts.py <specification> <record> <answer: y1|option2> <output>
"""

import sys

ITEM1_OLD = "1. blocks SIGPIPE with `rt_sigprocmask`, ignoring the result;"
ITEM1_Y1 = "1. blocks SIGPIPE and SIGXFSZ with one `rt_sigprocmask`, ignoring the result;"
STATUS_OLD = (
    "The status is 70 whether standard error is open, closed, or a pipe whose reader has gone; "
    "in the last two cases no message appears."
)
STATUS_Y1 = (
    "It is 70 as well when a limit on the size of the files a process may write (`RLIMIT_FSIZE`, "
    "which `ulimit -f` sets) stops the write to standard error short of the whole message: the part "
    "before the limit appears, and nothing when the write would start at or past the limit (Y1)."
)
WAITS = (
    "The guarantee holds once the `write` returns: the write is blocking, so a trap waits as long as "
    "any write to standard error would."
)
OUTSIDE = [
    "A signal the trap does not block can still end the process, and the status is then not specified.",
    "Such a signal can come from another process, from the terminal or from the kernel, for example SIGKILL "
    "from the out-of-memory killer, SIGXCPU at a limit on processor time, or a timer set before the program "
    "started; or the write can raise it because a process asked the system to signal the program when what "
    "it writes to changes, as `O_ASYNC` with `F_SETOWN` does.",
    "A filter on system calls can end the process too (Y1).",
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


def main():
    spec_path, record_path, answer, out = sys.argv[1:5]
    spec = open(spec_path).read()
    record = open(record_path).read()
    quoted = {line.strip()[2:] for line in record.splitlines() if line.strip().startswith("> ")}
    if answer == "y1":
        news = [ITEM1_Y1, STATUS_Y1] + OUTSIDE
        steps = [
            (ITEM1_OLD, ITEM1_Y1),
            (STATUS_OLD, STATUS_OLD + "\n" + STATUS_Y1),
            (WAITS, WAITS + "\n" + "\n".join(OUTSIDE)),
        ]
    else:
        news = [STATUS_OPTION2, LIMIT_OPTION2, C13_OPTION2] + OUTSIDE
        steps = [
            (STATUS_OLD, STATUS_OPTION2),
            (WAITS, WAITS + "\n" + "\n".join(OUTSIDE) + "\n\n" + LIMIT_OPTION2),
            (C13_OLD, C13_OPTION2),
        ]
    for new in news:
        print("in the record verbatim: %s: %s" % (new in quoted, new[:70]))
        if new not in quoted:
            sys.exit("a new text is not the record's")
    for old, new in steps + [(AUTHORITY_OLD, AUTHORITY_NEW), (RECORDS_OLD, RECORDS_NEW)]:
        once(spec, old)
        spec = spec.replace(old, new)
    open(out, "w").write(spec)


main()
