# VTX-030: compares the rows of VTX-030-secure.sh, binary against binary.
#   python3 -I VTX-030-cmp-secure.py FILE BASE NEW...
# A row is LABEL | ENV | STATE | ARGS | STATUS | the rest, both streams
# whole among it; the key is (ENV, STATE, ARGS). For each NEW and each
# environment it prints: the keys where BASE ends by a signal (134 or 139)
# and NEW's statuses there; the keys where BASE gives a status, and how many
# of NEW's rows differ there whole, as written (no normalisation: every
# binary ran as the same path in a directory of the same name), with each
# such row. Status 2 with "cmp-secure: FAIL: ..." on a malformed row, a
# duplicate key, a key one label lacks, or a missing "# done" line; else 0.
import collections
import sys


def read(path, labels):
    rows, done = {}, False
    for n, line in enumerate(open(path, encoding='utf-8', errors='strict'), 1):
        if line.startswith('# done '):
            done = True
        parts = line.rstrip('\n').split(' | ')
        if parts[0] not in labels:
            continue
        if len(parts) != 10:
            sys.exit(f'cmp-secure: FAIL: {path}:{n}: {len(parts)} fields')
        key = (parts[0], parts[1], parts[2], parts[3])
        if key in rows:
            sys.exit(f'cmp-secure: FAIL: {path}:{n}: duplicate key {key}')
        rows[key] = (parts[4], ' | '.join(parts[4:]))
    if not done:
        sys.exit(f'cmp-secure: FAIL: {path}: no "# done" line')
    return rows


def main(path, base, news):
    labels = [base] + news
    rows = read(path, labels)
    keys = sorted({key[1:] for key in rows})
    for label in labels:
        lacking = [key for key in keys if (label,) + key not in rows]
        if lacking:
            sys.exit(f'cmp-secure: FAIL: {label} lacks {len(lacking)} keys, first {lacking[0]}')
    print(f'{path}: {len(keys)} keys a binary')
    for new in news:
        by_env = collections.OrderedDict()
        for key in keys:
            b, r = rows[(base,) + key], rows[(new,) + key]
            env = by_env.setdefault(key[0], {'signal': collections.Counter(), 'runs': 0, 'differ': [],
                                             'base_signal': collections.Counter()})
            if b[0].startswith(('134', '139')):
                env['base_signal'][b[0]] += 1
                env['signal'][r[0]] += 1
                continue
            env['runs'] += 1
            if b != r:
                env['differ'].append((key, b, r))
        for env, c in by_env.items():
            print(f'  {new} against {base}, {env}: {base} ends by a signal in {sum(c["base_signal"].values())} '
                  f'{dict(sorted(c["base_signal"].items()))}, where {new} gives {dict(sorted(c["signal"].items()))}; '
                  f'{base} gives a status in {c["runs"]}, of which {len(c["differ"])} differ whole')
            for key, b, r in c['differ']:
                print(f'    DIFFERS {" | ".join(key)}: {base} {b[1][:230]!r}')
                print(f'    {" " * 8}{" " * len(" | ".join(key))}  {new} {r[1][:230]!r}')
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1], sys.argv[2], sys.argv[3:]))
