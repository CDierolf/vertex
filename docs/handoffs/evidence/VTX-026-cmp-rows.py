# VTX-026, the implementing step: compares the rows of the smaller runs
# (secure-execution mode, E67's), whose lines are
#   LABEL | KEY... | STATUS | everything else, both streams whole among it
# with K key fields. Lines not beginning with one of the labels are ignored.
#   python3 -I VTX-026-cmp-rows.py FILE K BASE NEW...
# For each key, each NEW row is compared with BASE's whole, as written (no
# normalisation: the runs put each binary under the same path). Where BASE's
# status is 134 it counts NEW's statuses instead. Status 2, with a line
# "cmp-rows: FAIL: ...", on a row with too few fields, a duplicate key, or a
# key one label has and another lacks; 1 if any row differs where BASE does
# not give 134; else 0.
import collections, sys


def main(path, k, base, news):
    labels = [base] + news
    rows = {}
    for n, line in enumerate(open(path, encoding='utf-8', errors='strict'), 1):
        parts = line.rstrip('\n').split(' | ')
        if parts[0] not in labels:
            continue
        if len(parts) < k + 2:
            print(f'cmp-rows: FAIL: {path}:{n}: {len(parts)} fields')
            return 2
        key = (parts[0], tuple(parts[1:k + 1]))
        if key in rows:
            print(f'cmp-rows: FAIL: {path}:{n}: duplicate key {key}')
            return 2
        rows[key] = (parts[k + 1], ' | '.join(parts[k + 1:]))
    keys = {key for _, key in rows}
    for label in labels:
        lacking = [key for key in keys if (label, key) not in rows]
        if lacking:
            print(f'cmp-rows: FAIL: {label} lacks {len(lacking)} keys, first {sorted(lacking)[0]}')
            return 2
    status = 0
    for new in news:
        runs = differ = 0
        aborts = collections.Counter()
        for key in sorted(keys):
            b, r = rows[(base, key)], rows[(new, key)]
            if b[0].startswith('134'):
                aborts[r[0]] += 1
                continue
            runs += 1
            if b != r:
                differ += 1
                status = 1
                print(f'DIFFERS: {" | ".join(key)}: {base} {b[1][:300]!r} against {new} {r[1][:300]!r}')
        print(f'{path}: {len(keys)} keys; {new} against {base}: {runs} where {base} does not give 134, '
              f'{differ} differ whole; where {base} gives 134, {new} gives {dict(sorted(aborts.items()))}')
    return status


if __name__ == '__main__':
    sys.exit(main(sys.argv[1], int(sys.argv[2]), sys.argv[3], sys.argv[4:]))
