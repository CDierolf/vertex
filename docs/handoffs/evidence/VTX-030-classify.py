# VTX-030: E66's matrix, the statically linked command with an entry of its
# own (NEW) against VTX-026's command (HEAD), every row whole, each
# difference put in a class.
#
#   python3 -I VTX-030-classify.py SPEC DIR HEAD NEW [ENV...]
#
# Rows are read, and checked, by VTX-026-streams.py's own `load` (the same
# directory), so a malformed or missing row fails the run with status 2
# before anything is compared. ENV, if given, limits the run to those
# environments of SPEC (to compare an environment once it is finished).
#
# Classes, written before any row of the matrix was compared (2026-12-21):
#   preload   the configuration is excl, cloexecerr or cloexeckill, which
#             name a library by LD_PRELOAD: a statically linked program
#             loads none, so NEW's row there should equal NEW's own row
#             under free, whole (but for the number of the case directory,
#             which a command line naming it carries into standard error;
#             set aside after the first run, 2026-12-21, found 36 such rows
#             in dev and nothing else; and, corrected after the run on prog,
#             2026-12-21, found 36 more, the same number inside the N: field,
#             where it is base64 and was not set aside: that field is now
#             decoded before the number is set aside); the run checks that it
#             does and counts the keys where it does not as "preload, not
#             free's", and prints for each how NEW's row there differs from
#             NEW's row under free (before that second correction it printed
#             how NEW's row differs from HEAD's, which says nothing of the
#             class);
#   loader    the configuration is n1, n2 or n3, where HEAD's loader cannot
#             open its libraries (127): NEW has no loader;
#   other     any other difference: none is expected.
# For each class it prints the count, the pairs of statuses HEAD to NEW,
# and for "other" and "preload, not free's" every row. Status 1 if "other"
# or "preload, not free's" holds a row, else 0.
import base64
import collections
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import importlib.util  # noqa: E402

_spec = importlib.util.spec_from_file_location(
    'streams', os.path.join(os.path.dirname(os.path.abspath(__file__)), 'VTX-026-streams.py'))
streams = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(streams)

PRELOAD = {'excl', 'cloexecerr', 'cloexeckill'}
LOADER = {'n1', 'n2', 'n3'}


CASE_NUMBER = re.compile(rb'/priv/c[0-9]+/')


def same_as_free(a, b):
    """As `same`, with the case directory's number set aside: a command line
    that names the case directory names a different one under each
    configuration (VTX-026-mx-matrix.sh numbers them in order)."""
    def null(field):
        return field if field == '-' else CASE_NUMBER.sub(b'/priv/c@/', base64.b64decode(field, validate=True))

    def norm(row):
        return (row['status'], CASE_NUMBER.sub(b'/priv/c@/', row['out'] or b''),
                CASE_NUMBER.sub(b'/priv/c@/', row['err'] or b''),
                tuple(CASE_NUMBER.sub(b'/priv/c@/', f.encode()) for f in row['e66'][3:]), row['files'], null(row['null']))
    return norm(a) == norm(b)


def same(a, b):
    return (a['status'], a['out'], a['err'], a['e66'][3:], a['files'], a['null']) == \
           (b['status'], b['out'], b['err'], b['e66'][3:], b['files'], b['null'])


def main(argv):
    spec_name, directory, head, new = argv[:4]
    spec = streams.SPECS[spec_name]()
    envs = argv[4:] or sorted(spec)
    classes = collections.defaultdict(list)
    rows_total = equal = 0
    for env in envs:
        rh = streams.load(f'{directory}/{env}-{head}.txt', env, head, spec[env], None)
        rn = streams.load(f'{directory}/{env}-{new}.txt', env, new, spec[env], None)
        for key in sorted(rh):
            rows_total += 1
            config = key[1]
            if config in PRELOAD:
                free = (key[0], 'free', key[2], key[3])
                if not same_as_free(rn[key], rn[free]):
                    classes["preload, not free's"].append((key, rn[free], rn[key]))
            if same(rh[key], rn[key]):
                equal += 1
                continue
            cls = 'preload' if config in PRELOAD else 'loader' if config in LOADER else 'other'
            classes[cls].append((key, rh[key], rn[key]))
    print(f'{spec_name} {directory} {" ".join(envs)}: {new} against {head}, {rows_total} rows, {equal} equal whole')
    for cls in ('preload', 'loader', 'other', "preload, not free's"):
        items = classes.get(cls, [])
        pairs = collections.Counter((h['status'], n['status']) for _, h, n in items)
        by_config = collections.Counter(k[1] for k, _, _ in items)
        names = f'{new} under free -> {new}' if cls == "preload, not free's" else f'{head} -> {new}'
        print(f'  {cls}: {len(items)} rows; statuses {names}: '
              + ', '.join(f'{a}->{b} x{c}' for (a, b), c in sorted(pairs.items()))
              + f'; by configuration: {dict(sorted(by_config.items()))}')
        if cls == "preload, not free's":
            print(f'    (each: {new} under free against {new} under the configuration)')
        if cls in ('other', "preload, not free's"):
            report = []
            for key, h, n in items:
                streams.compare(key, h, n, report)
            for line in report:
                print('    ' + line[:400])
    return 1 if classes.get('other') or classes.get("preload, not free's") else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
