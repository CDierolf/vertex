# VTX-030, the review of pull request #114 (F1): reads the rows of V2
# (rows/secure/secure-release.txt) and of the runs that answer the review
# (rows/secure2/*.txt), and prints what VTX-030-variants-run.sh's
# expectations are checked against. Every row is read and checked as
# VTX-030-cmp-secure.py reads it (ten fields, no duplicate key, a "# done"
# line in each file); a row is compared whole, as written.
#   python3 -I VTX-030-cmp-variants.py ROWS
# ROWS is rows/ of the evidence folder. Status 2 with "cmp-variants: FAIL"
# on a malformed file, else 0; it judges nothing, it counts.
import collections
import glob
import sys

OLD_ENVS = ['dev', 'nodev', 'nullonly', 'fullonly', 'nullfile']
FIFO_ENVS = ['fifo', 'fifonofull']


def read(path):
    rows, done = {}, False
    for n, line in enumerate(open(path, encoding='utf-8', errors='strict'), 1):
        if line.startswith('# done '):
            done = True
        if line.startswith('#'):
            continue
        parts = line.rstrip('\n').split(' | ')
        if len(parts) != 10:
            sys.exit(f'cmp-variants: FAIL: {path}:{n}: {len(parts)} fields')
        key = tuple(parts[:4])
        if key in rows:
            sys.exit(f'cmp-variants: FAIL: {path}:{n}: duplicate key {key}')
        rows[key] = parts[4:]
    if not done:
        sys.exit(f'cmp-variants: FAIL: {path}: no "# done" line')
    return rows


def kind(state):
    """Which descriptors are closed: 'none', '0 only', or '1 or 2'."""
    if 'c' not in state:
        return 'none'
    return '0 only' if state[1] != 'c' and state[2] != 'c' else '1 or 2'


def main(top):
    rows = read(f'{top}/secure/secure-release.txt')
    for path in sorted(glob.glob(f'{top}/secure2/*.txt')):
        if path.endswith('end-variants.txt'):
            continue
        for key, value in read(path).items():
            if key in rows:
                sys.exit(f'cmp-variants: FAIL: {path}: {key} also elsewhere')
            rows[key] = value
    labels = ['base', 'head', 'plainstatic', 'static', 'staticrw', 'staticnb']
    keys = sorted({k[1:] for k in rows})
    have = lambda l, k: (l,) + k in rows
    print('1. statuses, by environment and by the descriptors closed')
    for env in OLD_ENVS + FIFO_ENVS:
        for label in labels:
            ks = [k for k in keys if k[0] == env and have(label, k)]
            if not ks:
                continue
            by = collections.defaultdict(collections.Counter)
            for k in ks:
                by[kind(k[1])][rows[(label,) + k][0]] += 1
            print(f'  {env:10} {label:11} ' + '; '.join(
                f'{c}: ' + ', '.join(f'{s} x{n}' for s, n in sorted(by[c].items()))
                for c in ('none', '0 only', '1 or 2') if by[c]))
    print('2. pairs compared whole, row by row')

    def pair(a, b, env_a, env_b=None, show=0, where=lambda k: True):
        env_b = env_b or env_a
        ks = [k for k in keys if k[0] == env_a and have(a, k) and where(k)
              and have(b, (env_b,) + k[1:])]
        diff = [k for k in ks if rows[(a,) + k] != rows[(b, env_b) + k[1:]]]
        pairs = collections.Counter((rows[(b, env_b) + k[1:]][0], rows[(a,) + k][0]) for k in diff)
        print(f'  {a}/{env_a} against {b}/{env_b}: {len(ks)} rows, {len(diff)} differ whole'
              + (f'; statuses {b} -> {a}: ' + ', '.join(f'{x}->{y} x{n}' for (x, y), n in sorted(pairs.items())) if diff else ''))
        for k in diff[:show]:
            print(f'      {k[1]} | {k[2]}: {rows[(b, env_b) + k[1:]][0]} [{rows[(b, env_b) + k[1:]][2][:70]}] -> '
                  f'{rows[(a,) + k][0]} [{rows[(a,) + k][2][:70]}]')
        return diff
    for env in OLD_ENVS:
        pair('staticnb', 'static', env, show=5)
        pair('staticrw', 'static', env, show=40)
    for label in ('staticrw', 'staticnb', 'static', 'base', 'head', 'plainstatic'):
        pair(label, label, 'fifo', 'fifonofull', show=0, where=lambda k: label in ('staticrw', 'staticnb') or kind(k[1]) == 'none')
    starts = lambda k: kind(k[1]) != '1 or 2'
    for label in ('static', 'staticrw', 'staticnb', 'plainstatic', 'base'):
        pair(label, 'head', 'fifo', show=12, where=starts)
    print('3. where a FIFO is read: statuses of check /dev/stdin and check l2, fifo')
    for label in labels:
        c = collections.Counter((k[2], k[1][0] if k[2] == 'check /dev/stdin' else k[1][2], rows[(label,) + k][0])
                                for k in keys if k[0] == 'fifo' and have(label, k) and k[2] in ('check /dev/stdin', 'check l2'))
        print(f'  {label:11} ' + '; '.join(f'{a} (descriptor {d}) {s} x{n}' for (a, d, s), n in sorted(c.items())))
    return 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1]))
