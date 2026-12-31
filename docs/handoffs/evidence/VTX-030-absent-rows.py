"""VTX-030, the review of pull request #114 at d8b37b4 (the reviewer agent's N8).

The static command's rows where head's loader gives 127 and static gives 134,
compared between `dev` and `absent`, read-only, in E66's matrix as VTX-030 ran
it (ADR-0015, V4):

    orchestration/capped /usr/bin/python3 -I VTX-030-absent-rows.py <vertex-evidence>/VTX-030/rows

It reads rows/mx/{dev,absent}-{head,static}.txt (debug) and
rows/mx-release/{dev,absent}-{head,static}.txt (release), and writes nothing.
A row is "env | config | state | command line | status | ...". Two rows are
paired by configuration, state and command line. The number of the case
directory (".../priv/cN") is set aside, since it counts the cases of one run,
and the runs of `dev` and `absent` differ in their configurations. "The rest"
is every field from the status on, with that number set aside.

Expected, written on 2026-12-22 before the first run:
- debug: head 127 and static 134 in 280 rows in `dev` and 280 in `absent`, the
  same keys in both, in 14 pairs of state and limit (limit 1: pcc pcp pcu ppc
  puc ucc ucp ucu upc uuc; limit 2: ppc puc upc uuc), 20 command lines each.
  In each pair every descriptor below the limit is open (u or p), and one at
  or above it is closed. Static's `dev` row equals its `absent` row, the rest
  whole, in 280 of 280, each 134(sig6) with both streams empty.
- debug, head's own 134 at limits 1 and 2 in `absent` (ADR-0016's row 12
  there): 480 rows in 24 pairs, each with a descriptor below the limit
  closed; static equals head there, the rest whole, in 480 of 480.
- release: the same in 200 rows in `dev` and 200 in `absent`, the 10 pairs at
  limit 1 above, 20 command lines each; `dev` equals `absent` in 200 of 200.
  Head's own 134 at limit 1 in `absent`: 180 rows in 9 pairs, a descriptor
  below the limit closed in each; static equals head in 180 of 180.
"""
import os
import re
import sys
from collections import Counter

CASE = re.compile(r"/priv/c[0-9]+")
LIMITS = ("n1", "n2")


def read_rows(path):
    """Rows of one file, keyed by configuration, state and command line."""
    rows = {}
    with open(path, encoding="utf-8", errors="surrogateescape") as f:
        for line in f:
            if line.startswith("#"):
                continue
            line = CASE.sub("/priv/c#", line.rstrip("\n"))
            parts = line.split(" | ", 4)
            if len(parts) != 5:
                sys.exit(f"a row without five fields in {path}: {line[:80]}")
            _env, config, state, command, rest = parts
            key = (config, state, command)
            if key in rows:
                sys.exit(f"two rows for {key} in {path}")
            rows[key] = rest
    return rows


def status(rest):
    return rest.split(" | ", 1)[0]


def streams_empty(rest):
    fields = rest.split(" | ")
    return (len(fields) == 9 and fields[1] == "out[]" and fields[2] == "err[]"
            and fields[5] == "O:" and fields[6] == "E:")


def limit(config):
    return int(config[1:])


def one_cause(state, n):
    """Every descriptor below the limit open, one at or above it closed."""
    return "c" not in state[:n] and "c" in state[n:]


def pairs_text(keys):
    count = Counter((k[0], k[1]) for k in keys)
    return ", ".join(f"{c} {s} {v}" for (c, s), v in sorted(count.items()))


def loader_rows(head, static):
    return sorted(k for k in static if k[0] in LIMITS
                  and status(head[k]) == "127" and status(static[k]).startswith("134"))


def report(build, folder):
    base = os.path.join(ROWS, folder)
    dh, ds, ah, as_ = (read_rows(os.path.join(base, f"{e}-{b}.txt"))
                       for e in ("dev", "absent") for b in ("head", "static"))
    dev, absent = loader_rows(dh, ds), loader_rows(ah, as_)
    print(f"{build}: head 127 and static 134 at limits 1 and 2: `dev` {len(dev)} rows, "
          f"`absent` {len(absent)}; the same keys in both: {'yes' if dev == absent else 'no'}")
    pairs = sorted({(k[0], k[1]) for k in dev + absent})
    print(f"{build}:   pairs ({len(pairs)}), rows in `dev`: {pairs_text(dev)}")
    print(f"{build}:   pairs, rows in `absent`: {pairs_text(absent)}")
    ok = sum(one_cause(s, limit(c)) for c, s in pairs)
    print(f"{build}:   every descriptor below the limit open, one at or above it closed: "
          f"{ok} of {len(pairs)} pairs")
    same = sum(k in as_ and as_[k] == ds[k] for k in dev)
    print(f"{build}:   static's `dev` row equals its `absent` row, the rest whole: "
          f"{same} of {len(dev)}")
    for env, keys, rows in (("dev", dev, ds), ("absent", absent, as_)):
        empty = sum(status(rows[k]) == "134(sig6)" and streams_empty(rows[k]) for k in keys)
        print(f"{build}:   134(sig6) with both streams empty, `{env}`: {empty} of {len(keys)}")
    own = sorted(k for k in ah if k[0] in LIMITS and status(ah[k]).startswith("134"))
    own_pairs = sorted({(k[0], k[1]) for k in own})
    below = sum(not one_cause(s, limit(c)) and "c" in s[:limit(c)] for c, s in own_pairs)
    equal = sum(as_.get(k) == ah[k] for k in own)
    print(f"{build}: head's own 134 at limits 1 and 2 in `absent`: {len(own)} rows in "
          f"{len(own_pairs)} pairs ({pairs_text(own)})")
    print(f"{build}:   a descriptor below the limit closed: {below} of {len(own_pairs)} pairs; "
          f"static equals head, the rest whole: {equal} of {len(own)}")


if len(sys.argv) != 2:
    sys.exit("usage: VTX-030-absent-rows.py <vertex-evidence>/VTX-030/rows")
ROWS = sys.argv[1]
report("debug", "mx")
report("release", "mx-release")
