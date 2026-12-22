#!/usr/bin/env python3
"""VTX-034: the rows of issue #102, and issue #98's rows at a limit on open
files, recounted from stored rows. It runs no program.

Inputs, read only:
  E66's rows: try-092/mx-out.tar.gz of vertex-evidence/VTX-026/, extracted;
    the argument is its directory mx/ (with out/ and out-release/).
  E70's rows: try-093/rows-e69-e70.tar.gz, extracted; the argument is e70-l.txt.

Usage: python3 -I VTX-034-rows.py MX_DIR E70_L_TXT

A row is paired with the same binary's row whose state has descriptor 2
usable ("u") and everything else the same: environment, configuration or
filter, limit, command line, build. Only rows with descriptor 2 closed ("c")
or open only as a path ("p") are paired. The five command lines that name
descriptor 2 are left out, as issue #102 and the summary leave them out.

The expected counts below were typed from docs/handoffs/evidence/
VTX-026-matrix-summary.md ("Issue #102, open"; "Which rows depart from C13")
and issue #102 before this script first ran. Any other count, a malformed
row or a duplicate key ends it with status 1 and a line "rows: FAIL: ...".
"""
import collections
import os
import re
import sys

NAMES_TWO = {
    "check /dev/stderr",
    "check l2",
    "build ok.vtx -o l2",
    "build bad.vtx -o l2",
    "build missing.vtx -o l2",
}
CASE_DIR = re.compile(r"/tmp/[^ |]*?/priv/c[0-9]+")
LIMITS = {"n1", "n2", "n3", "n4", "n5"}
USAGE = {"--help", "-h"}  # the command lines that read no source and write no output

# Expected, written before the first run.
EXPECT = {
    # E66, both binaries alike: 2 with 2 unusable, 0 or 1 with it usable.
    ("e66", "2:01", "debug", "base"): {("dev", "n4"): 34, ("dev", "n5"): 27},
    ("e66", "2:01", "debug", "b2r"): {("dev", "n4"): 34, ("dev", "n5"): 27},
    ("e66", "2:01", "release", "base"): {("dev", "n4"): 34},
    ("e66", "2:01", "release", "b2r"): {("dev", "n4"): 34},
    # E66, B2R alone: 0 or 1 with 2 unusable, 2 with it usable.
    ("e66", "01:2", "debug", "b2r"): {("dev", "n4"): 18, ("dev", "n5"): 3},
    ("e66", "01:2", "release", "b2r"): {("dev", "n4"): 18},
    # E66, limit 3: 2 against the loader's 127 (issue #94).
    ("e66", "2:127", "debug", "b2r"): {("dev", "n3"): 60, ("absent", "n3"): 60},
    ("e66", "2:127", "release", "b2r"): {("dev", "n3"): 60, ("absent", "n3"): 60},
    ("e66", "2:127", "debug", "base"): {("dev", "n3"): 15},
    ("e66", "2:127", "release", "base"): {("dev", "n3"): 15},
}
EXPECT_E66_BASE_EQ_B2R = 95  # rows a binary, 2 against 0 or 1, row for row
EXPECT_E70 = {
    "none 2:0 base": {("uup", "4"): 6, ("pup", "5"): 6, ("upp", "5"): 4, ("ppp", "6"): 4},
    "none 2:0 b2r": {("uup", "4"): 6, ("pup", "5"): 6, ("upp", "5"): 4, ("ppp", "6"): 4},
    "none 01:2 b2r": {("pup", "4"): 6, ("upp", "4"): 4, ("ppp", "5"): 4},
    "none 2:127 b2r": {("uuc", "3"): 6, ("puc", "3"): 6},
    "none 2:127 base": {("uuc", "3"): 6},
}
EXPECT_98_AT_LIMIT = {"alone": 12, "with 0 or 1": 78}  # 134 against 2
EXPECT_102_UNDER_98 = {"alone": 12, "with 0 or 1": 54}  # 2 against 0
EXPECT_ROW_B = {("debug", "dev", "n1"): 100, ("debug", "dev", "n2"): 100,
                ("debug", "absent", "n1"): 180, ("debug", "absent", "n2"): 300}


def fail(message):
    print("rows: FAIL: " + message)
    sys.exit(1)


def read_e66(mx_dir):
    rows = {}
    for build, sub in (("debug", "out"), ("release", "out-release")):
        directory = os.path.join(mx_dir, sub)
        for name in sorted(os.listdir(directory)):
            match = re.fullmatch(r"([a-z0-9]+)-(base|b2r)\.txt", name)
            if not match:
                continue
            with open(os.path.join(directory, name), encoding="utf-8", errors="replace") as handle:
                for line in handle:
                    line = line.rstrip("\n")
                    if not line or line.startswith("#"):
                        continue
                    fields = line.split(" | ")
                    if len(fields) < 9:
                        fail(f"malformed E66 row in {name}: {line[:80]}")
                    env, config, state, command, status = fields[:5]
                    if env != match.group(1) or not re.fullmatch(r"[ucp]{3}", state):
                        fail(f"unexpected E66 row in {name}: {line[:80]}")
                    key = (build, match.group(2), env, config, state, CASE_DIR.sub("@D", command))
                    if key in rows:
                        fail(f"duplicate E66 key {key}")
                    # E66 writes an end by a signal as "134(sig6)"; E70 as "134".
                    rows[key] = status.split("(")[0]
    return rows


def read_e70(path):
    rows = {}
    with open(path, encoding="utf-8", errors="replace") as handle:
        for line in handle:
            line = line.rstrip("\n")
            if not line:
                continue
            fields = line.split(" | ")
            if len(fields) < 9 or not re.fullmatch(r"[ucp]{3}", fields[1]):
                fail(f"malformed E70 row: {line[:80]}")
            binary, state, flt, limit, command, status = fields[:6]
            build = "release" if binary.endswith("-release") else "debug"
            key = (build, binary.replace("-release", ""), flt, limit, state, command)
            if key in rows:
                fail(f"duplicate E70 key {key}")
            rows[key] = status
    return rows


def pairs(rows, state_at, command_at):
    """Yields (key, status, paired status) for every row with 2 unusable."""
    for key, status in rows.items():
        state, command = key[state_at], key[command_at]
        if state[2] == "u" or command in NAMES_TWO:
            continue
        pair = key[:state_at] + (state[:2] + "u",) + key[state_at + 1:]
        if pair not in rows:
            fail(f"no pair for {key}")
        yield key, status, rows[pair]


def kind(status, paired):
    if status == paired:
        return None
    if status == "2" and paired in ("0", "1"):
        return "2:01"
    if status in ("0", "1") and paired == "2":
        return "01:2"
    return f"{status}:{paired}"


def check(label, found, expected):
    if dict(found) != expected:
        fail(f"{label}: found {dict(sorted(found.items()))}, expected {expected}")
    print(f"{label}: {sum(expected.values())} {dict(sorted(found.items()))} as expected")


def print_usage(run, usage):
    """Prints, counted and not asserted, the rows above whose command line is
    --help or -h. No count was written for these before the script ran."""
    print(f"{run}: of the rows above, those of --help and -h (counted, not asserted):")
    for key, count in sorted(usage.items()):
        print(f"  {' '.join(key)}: {count}")
    if not usage:
        print("  none")


def e66(mx_dir):
    rows = read_e66(mx_dir)
    print(f"E66: {len(rows)} rows read")
    found = collections.defaultdict(collections.Counter)
    alike = collections.defaultdict(set)
    other = collections.Counter()
    usage = collections.Counter()
    for key, status, paired in pairs(rows, 4, 5):
        build, binary, env, config, state, command = key
        if config not in LIMITS and config != "free":
            continue
        k = kind(status, paired)
        if k is None:
            continue
        if k in ("2:01", "01:2", "2:127"):
            found[("e66", k, build, binary)][(env, config)] += 1
            if command in USAGE:
                usage[("e66", k, build, binary, command)] += 1
            if k == "2:01":
                alike[binary].add((build, env, config, state, command))
        else:
            other[(build, binary, env, config, k)] += 1
    for label, expected in EXPECT.items():
        check(" ".join(label), found.pop(label, collections.Counter()), expected)
    if any(found.values()):
        fail(f"E66 rows not expected: {dict(found)}")
    if alike["base"] != alike["b2r"] or len(alike["b2r"]) != EXPECT_E66_BASE_EQ_B2R:
        fail("E66: the 2-against-0-or-1 rows are not the same for both binaries")
    print(f"e66 2:01 row for row in both binaries: {len(alike['b2r'])} a binary, as expected")
    print_usage("e66", usage)
    print("e66 other pairs that differ, no filter (limits and free), by build, binary, environment, config, kind:")
    for key, count in sorted(other.items()):
        print(f"  {' '.join(key)}: {count}")
    row_b = collections.Counter()
    for (build, binary, env, config, state, command), status in rows.items():
        if binary == "b2r" and config in ("n1", "n2") and status == "134":
            row_b[(build, env, config)] += 1
    debug_b = {k: v for k, v in row_b.items() if k[0] == "debug"}
    check("e66 b2r 134 at limits 1 and 2 (row B), debug", debug_b, EXPECT_ROW_B)
    print(f"e66 b2r 134 at limits 1 and 2, release (no expectation written): {dict(sorted(row_b.items()))}")
    by_state = collections.Counter()
    for (build, binary, env, config, state, command), status in rows.items():
        if binary == "b2r" and config in ("n1", "n2") and status == "134":
            by_state[(build, env, config, state)] += 1
    print("  by state:", ", ".join(f"{' '.join(k)} {v}" for k, v in sorted(by_state.items())))
    # Found by the first run, which failed on "134(sig6)": with no filter, at
    # limits 1 and 2, an abort with 2 unusable against 2 with it usable. No
    # count was written for these before that run, so none is asserted.
    abort = collections.Counter()
    same = collections.defaultdict(set)
    for key, status, paired in pairs(rows, 4, 5):
        build, binary, env, config, state, command = key
        if config in ("n1", "n2") and status == "134" and paired == "2":
            abort[(build, binary, env, config, "alone" if state[:2] == "uu" else "with 0 or 1", state)] += 1
            same[binary].add((build, env, config, state, command))
    print("e66 134 against 2 at limits 1 and 2, no filter (counted, not asserted):")
    for key, count in sorted(abort.items()):
        print(f"  {' '.join(key)}: {count}")
    verdict = "the same rows" if same["base"] == same["b2r"] else "NOT the same rows"
    print(f"  today's and B2R: {verdict}, {len(same['base'])} and {len(same['b2r'])}")


def e70(path):
    rows = read_e70(path)
    print(f"E70: {len(rows)} rows read")
    found = collections.defaultdict(collections.Counter)
    at_limit = collections.Counter()
    under_98 = collections.Counter()
    listing = []
    alike = collections.defaultdict(set)
    usage = collections.Counter()
    for key, status, paired in pairs(rows, 4, 5):
        build, binary, flt, limit, state, command = key
        k = kind(status, paired)
        if k is None:
            continue
        if flt == "none":
            if k in ("2:01", "01:2") or k == "2:127":
                name = "2:0" if k == "2:01" and paired == "0" else k
                found[f"none {name} {binary}"][(state, limit)] += 1
                if command in USAGE:
                    usage[("e70 none", name, build, binary, command)] += 1
                if name == "2:0":
                    alike[binary].add((build, limit, state, command))
            continue
        if binary != "b2r":
            continue
        today = rows.get((build, "base", flt, limit, state, command))
        if today is None:
            fail(f"no row of today's command for {key}")
        if today == "134" or today == status:
            continue
        alone = "alone" if state[:2] == "uu" else "with 0 or 1"
        if status == "134" and paired == "2" and limit != "-":
            at_limit[alone] += 1
            listing.append((state, flt, limit, command, build, today))
        if status == "2" and paired == "0":
            under_98[alone] += 1
            if command in USAGE:
                usage[("e70 #98's filters", "2:0", build, binary, command)] += 1
    for label, expected in EXPECT_E70.items():
        check("e70 " + label, found.pop(label, collections.Counter()), expected)
    if any(found.values()):
        fail(f"E70 rows not expected: {dict(found)}")
    if alike["base"] != alike["b2r"]:
        fail("E70: the 2-against-0 rows with no filter are not the same for both binaries")
    print(f"e70 none 2:0 row for row in both binaries: {len(alike['b2r'])} a binary, as expected")
    check("e70 #98 at a limit, 134 against 2", at_limit, EXPECT_98_AT_LIMIT)
    check("e70 #102 under #98's filters, 2 against 0", under_98, EXPECT_102_UNDER_98)
    print_usage("e70", usage)
    print("e70 #98 at a limit, row by row (state, filter, limit, command line, build, today's):")
    grouped = collections.defaultdict(list)
    for state, flt, limit, command, build, today in sorted(listing):
        grouped[(state, flt, limit)].append(f"{command} ({build}, today's {today})")
    for (state, flt, limit), items in sorted(grouped.items()):
        print(f"  {state} {flt} limit {limit}: " + "; ".join(items))


def main():
    if len(sys.argv) != 3:
        fail("usage: VTX-034-rows.py MX_DIR E70_L_TXT")
    e66(sys.argv[1])
    e70(sys.argv[2])
    print("rows: all as expected")


if __name__ == "__main__":
    main()
