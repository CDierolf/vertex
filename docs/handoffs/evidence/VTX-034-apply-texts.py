#!/usr/bin/env python3
"""VTX-034: apply ADR-0016's texts, wording A (V1, the owner's choice) and
wording B (an option not taken, kept so that its text stays checked), to
copies of the specification, in memory, and check them. It writes no file,
unless --write is given: then, with one SPEC, and only after every check
below has passed for both wordings, it writes wording A's result to OUT.
That is how VTX-034's second step applied V1 to the specification.

Usage: python3 -I VTX-034-apply-texts.py ADR SPEC [SPEC ...]
       python3 -I VTX-034-apply-texts.py --write OUT ADR SPEC

Each SPEC is a copy of docs/specification/language-v0.1.md: main's, and the
one at the head of pull request #111, whose header names ADR-0014. For each
wording and each copy it checks that:
  - every new text below is quoted in ADR (a line "> TEXT") exactly once;
  - each old text and each anchor occurs exactly once in the copy;
  - after the change each new text occurs exactly once, and C13's line is
    unchanged;
  - section 6.2 and every line that begins with "| `" are unchanged;
  - every changed line is in the header (lines 4 and 5) or in section 6.3;
  - for wording A, line 413 is the one the record quotes in full (a line
    "> " that holds C12's new sentence and is not that sentence alone), and
    it is C12's new sentence, then the general sentence, unchanged, so that
    its "Any other" still refers back to C12, then the sentence on --help
    and -h (the reviewer agent's G3 on 3c34905, and H2 on e5a716b: the order
    applied is the record's, not this script's). The record's prose that
    describes the order is not read;
and prints the lines marked "-" or "+". Any failure ends it with status 1
and a line "apply: FAIL: ...".
"""
import difflib
import itertools
import sys

HEADERS = {
    "main": [
        ("the Claude coordinator for ADR-0009, ADR-0010 and ADR-0012.",
         "the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0016."),
        ("Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010 and ADR-0012 in `docs/decisions/`.",
         "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0016 in `docs/decisions/`."),
    ],
    "#111": [
        ("the Claude coordinator for ADR-0009, ADR-0010, ADR-0012 and ADR-0014.",
         "the Claude coordinator for ADR-0009, ADR-0010, ADR-0012, ADR-0014 and ADR-0016."),
        ("Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012 and ADR-0014 in `docs/decisions/`.",
         "Decision records: ADR-0002 to ADR-0006, ADR-0008 to ADR-0010, ADR-0012, ADR-0014 and ADR-0016 in `docs/decisions/`."),
    ],
}
C13_LINE = (
    "The status does not depend on whether standard error can be written. When it is closed, "
    "or is a pipe whose reader has gone, the compiler exits with the status it would otherwise "
    "have exited with, and what it could not write is lost; a write that blocks makes the "
    "compiler wait, as any write would (C13). This is the rule of section 5.2 for a trap."
)
# V1's clause covers running out of open files either way, the process's limit
# or the system's table (the owner's answer on H1, 2026-12-21). Wording B, not
# taken, keeps the text it had then, which names RLIMIT_NOFILE only.
C13_FIRST = {
    "A": (
        "Where the compiler runs out of open files, at its limit on them (`RLIMIT_NOFILE`, "
        "which `ulimit -n` sets) or because the system's table of open files is full "
        "(`ENFILE`), the status can depend on whether standard error can be written, because "
        "a descriptor that is closed, or open only to name a file, when the compiler starts "
        "leaves room for another number of open files."
    ),
    "B": (
        "At a limit on the files the compiler may have open (`RLIMIT_NOFILE`, which `ulimit -n` "
        "sets), the status can depend on whether standard error can be written, because a "
        "descriptor that is closed, or open only to name a file, when the compiler starts "
        "leaves another number of descriptors free."
    ),
}
RUN_TWICE = (
    "Where the compiler is run twice the same way, except that standard error can be written "
    "in one run and not in the other, and "
)
IN_ONE_OR_BOTH = "keeps it from finishing its work in one of the two runs, or in both, "
C13_SECOND = {
    "A": RUN_TWICE + "running out of open files in either of those ways " + IN_ONE_OR_BOTH
         + "what it does in each run is what sections 6.1 to 6.3 allow, C12 among them, and "
         "the two need not agree (V1).",
    "B": RUN_TWICE + "that limit " + IN_ONE_OR_BOTH + "the status of each run is the one "
         "sections 6.1 to 6.3 give it, and the two need not agree; but the run in which "
         "standard error cannot be written is not ended by a signal where the other exits "
         "with a status (V1).",
}
C12_OLD = (
    "The memory and the time a compiler needs, and the threads and processes it starts, are not "
    "specified, and neither is what happens when it cannot have them or exceeds a limit set on "
    "them, except that, if it cannot finish its work for want of them, it does not exit with "
    "status 0 or 1 (C12)."
)
C12_A = (
    "The memory and the time a compiler needs, the threads and processes it starts, and how "
    "many files it has open are not specified, and neither is what happens when it cannot have them "
    "or exceeds a limit set on them, except that, if it cannot finish its work for want of "
    "them, it does not exit with status 0 or 1 (C12, V1)."
)
C2_A = (
    "When `vertex --help` or `vertex -h` cannot write the usage for want of the files it may "
    "have open, what it does is as C12 says, in place of C2's status 2 (V1)."
)
GENERAL = (
    "Any other failure to read the source or to write the output that the operating system "
    "reports to the compiler, such as a full disk or a quota, is status 2."
)
GENERAL_B = (
    "Any other failure to read the source or to write the output that the operating system "
    "reports to the compiler, such as a full disk, a quota or a limit on the files it may have "
    "open, is status 2 (V1)."
)
# The order G3 asks for on line 413. The order applied is read from the record.
ORDER_413 = (C12_A, GENERAL, C2_A)


def fail(message):
    print("apply: FAIL: " + message)
    sys.exit(1)


def once(text, haystack, what):
    count = haystack.count(text)
    if count != 1:
        fail(f"{what}: found {count} times: {text[:70]}")


def only_line(lines, predicate, what):
    found = [i for i, line in enumerate(lines) if predicate(line)]
    if len(found) != 1:
        fail(f"{what}: {len(found)} lines")
    return found[0]


def line_413(quoted):
    """Wording A's line 413 as the record quotes it in full, checked for its order."""
    full = [q for q in quoted if C12_A in q and q != C12_A]
    if len(full) != 1:
        fail(f"the record gives line 413 in full {len(full)} times")
    orders = [p for p in itertools.permutations(ORDER_413) if " ".join(p) == full[0]]
    if not orders:
        fail("line 413 as the record gives it is not C12's sentence, the general sentence "
             "and the sentence on --help, each once")
    if orders[0] != ORDER_413:
        fail("line 413 as the record gives it does not put the general sentence directly "
             "after C12's, and the sentence on --help after both (G3)")
    return full[0]


def apply(spec, wording, header, quoted):
    """Returns the changed text and the new texts it holds."""
    text = spec
    for old, new in HEADERS[header]:
        once(old, text, f"{wording} {header} header")
        text = text.replace(old, new)
    lines = text.split("\n")
    at = only_line(lines, lambda l: l == C13_LINE, "C13's line")
    lines[at + 1:at + 1] = [C13_FIRST[wording], C13_SECOND[wording]]
    at = only_line(lines, lambda l: l.startswith(C12_OLD), "C12's line")
    if lines[at] != C12_OLD + " " + GENERAL:
        fail("C12's line is not C12's sentence and the general sentence")
    if wording == "A":
        lines[at] = line_413(quoted)
        last = [C12_A, C2_A, lines[at]]
    else:
        lines[at], last = C12_OLD + " " + GENERAL_B, [GENERAL_B]
    news = [n for _, n in HEADERS[header]] + [C13_FIRST[wording], C13_SECOND[wording]] + last
    return "\n".join(lines), news


def section(text, start, end):
    return text.split(start, 1)[1].split(end, 1)[0]


def table_rows(text):
    return [line for line in text.split("\n") if line.startswith("| `")]


def marked_lines(spec, new):
    """The lines marked - or +, after checking each is in the header or 6.3."""
    old_lines, new_lines = spec.split("\n"), new.split("\n")
    first_63 = old_lines.index("### 6.3 Compiler exit status")
    first_7 = old_lines.index("## 7. Future features (non-normative)")
    marked = []
    matcher = difflib.SequenceMatcher(a=old_lines, b=new_lines, autojunk=False)
    for tag, i1, i2, j1, j2 in matcher.get_opcodes():
        if tag == "equal":
            continue
        touched = range(i1, max(i2, i1 + 1))
        if not all(i in (3, 4) or first_63 < i < first_7 for i in touched):
            fail(f"a change outside the header and section 6.3, at line {i1 + 1}")
        marked += [f"  - {i + 1}: {old_lines[i][:72]}" for i in range(i1, i2)]
        marked += [f"  + {j + 1}: {new_lines[j][:72]}" for j in range(j1, j2)]
    return marked


def check(spec_path, wording, quoted):
    with open(spec_path, encoding="utf-8") as handle:
        spec = handle.read()
    header = "#111" if "ADR-0012 and ADR-0014." in spec else "main"
    new, news = apply(spec, wording, header, quoted)
    for text in news:
        once(text, new, f"{wording} {header} new text")
    once(C13_LINE, new, "C13's line after the change")
    if section(spec, "### 6.2", "### 6.3") != section(new, "### 6.2", "### 6.3"):
        fail("section 6.2 changed")
    if table_rows(spec) != table_rows(new):
        fail("a line beginning with | ` changed")
    marked = marked_lines(spec, new)
    print(f"wording {wording} on {spec_path.rsplit('/', 1)[-1]} ({header}'s header): "
          f"{len(marked)} lines marked; C13's line, 6.2 and the table rows unchanged")
    print("\n".join(marked))
    return new, news


def arguments():
    """The output path or None, the record, and the copies of the specification."""
    args = sys.argv[1:]
    if args[:1] == ["--write"]:
        if len(args) != 4:
            fail("usage: VTX-034-apply-texts.py --write OUT ADR SPEC")
        return args[1], args[2], args[3:]
    if len(args) < 2:
        fail("usage: VTX-034-apply-texts.py [--write OUT] ADR SPEC [SPEC ...]")
    return None, args[0], args[1:]


def main():
    out, adr, specs = arguments()
    with open(adr, encoding="utf-8") as handle:
        quoted = [line[2:] for line in handle.read().split("\n") if line.startswith("> ")]
    applied = None
    for spec_path in specs:
        for wording in ("A", "B"):
            new, news = check(spec_path, wording, quoted)
            for text in news:
                if quoted.count(text) != 1:
                    fail(f"the record quotes this text {quoted.count(text)} times: {text[:70]}")
            if wording == "A":
                applied = new
    if out is not None:
        with open(out, "w", encoding="utf-8", newline="") as handle:
            handle.write(applied)
        print(f"apply: wording A written to {out.rsplit('/', 1)[-1]}")
    print("apply: all as expected")


if __name__ == "__main__":
    main()
