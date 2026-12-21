"""Reads matrix.py's rows and prints, for each case, the outcome of each
program side by side, marking the cases where any stand-in differs from
the real output.

usage: python3 -I compare.py <matrix.tsv>
"""

import sys

rows = [line.rstrip("\n").split("\t") for line in open(sys.argv[1])]
header, rows = rows[0], [r for r in rows[1:] if r[0] != "probe"]
programs = []
cases = {}
for r in rows:
    program, key = r[0], tuple(r[1:4])
    if program not in programs:
        programs.append(program)
    cases.setdefault(key, {})[program] = "%s, %s B" % (r[5], r[7].split(" ", 1)[0])
print("| standard error | limit | SIGXFSZ in the parent | " + " | ".join(programs) + " | differs |")
print("|" + " --- |" * (4 + len(programs)))
differ = 0
for key, outcome in cases.items():
    values = [outcome.get(p, "?") for p in programs]
    mark = "yes" if len(set(values)) > 1 else ""
    differ += bool(mark)
    print("| " + " | ".join(key) + " | " + " | ".join(values) + " | " + mark + " |")
print()
print("%d cases, %d where the programs differ" % (len(cases), differ))
