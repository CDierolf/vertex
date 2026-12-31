# VTX-026, the implementing step: the failure cases of VTX-026-recount.py on
# this step's rows (R75-GPT-6, R75e-2), written, with what each must give,
# before the recount was run on those rows (2026-12-18).
#
#   python3 -I VTX-026-recount-negative.py RECOUNT ROWS SCRATCH
#
# ROWS is this step's release matrix (dev-base.txt, dev-head.txt,
# absent-base.txt, absent-head.txt, thirteen fields a row). For each case it
# copies the four files into SCRATCH/caseN/mx-release/, makes the one fault
# the case names, runs the recount there with VARIANTS=head and checks its
# status and that its output holds the text the case expects. It prints one
# line a case and exits 1 if any case did not give what it expects. As
# try-093's recount-negative.sh did on E66's release rows, with the
# reviewer agent's two inputs of R75e-2 among the cases.
import os, shutil, subprocess, sys

FILES = ['dev-base.txt', 'dev-head.txt', 'absent-base.txt', 'absent-head.txt']


def rows_of(path):
    with open(path, encoding='utf-8') as f:
        return f.read().splitlines(keepends=True)


def write(path, lines):
    with open(path, 'w', encoding='utf-8') as f:
        f.writelines(lines)


def nth_row(lines, n, where=None):
    """The index of the n-th row (not a comment), optionally one whose
    status, the fifth field, satisfies where."""
    seen = 0
    for i, line in enumerate(lines):
        if line.startswith('#'):
            continue
        if where is not None and not where(line.split(' | ')[4]):
            continue
        seen += 1
        if seen == n:
            return i
    raise SystemExit(f'recount-negative: no row {n}')


def edit(directory, name, change):
    path = os.path.join(directory, name)
    write(path, change(rows_of(path)))


def drop_last_field(lines):
    i = nth_row(lines, 100)
    lines[i] = lines[i].rstrip('\n').rsplit(' | ', 1)[0] + '\n'
    return lines


def nine_fields(lines):
    i = nth_row(lines, 100)
    lines[i] = ' | '.join(lines[i].rstrip('\n').split(' | ')[:9]) + '\n'
    return lines


def duplicate(lines):
    i = nth_row(lines, 7)
    return lines[:i + 1] + [lines[i]] + lines[i + 1:]


def remove(lines):
    i = nth_row(lines, 7)
    return lines[:i] + lines[i + 1:]


def gone(lines):
    i = nth_row(lines, 1)
    lines[i] = lines[i].replace(' | check ok.vtx | ', ' | check gone.vtx | ', 1)
    return lines


def config(new):
    def change(lines):
        i = nth_row(lines, 1)
        parts = lines[i].split(' | ')
        parts[1] = new
        lines[i] = ' | '.join(parts)
        return lines
    return change


def empty_status(lines):
    i = nth_row(lines, 3)
    parts = lines[i].split(' | ')
    parts[4] = ''
    lines[i] = ' | '.join(parts)
    return lines


def other_environment(lines):
    i = nth_row(lines, 3)
    lines[i] = 'dev' + lines[i][len('absent'):]
    return lines


def changed_stream(lines):
    # one byte of standard error's base64, in a row where today's runs
    i = nth_row(lines, 1, where=lambda status: not status.startswith('134'))
    parts = lines[i].split(' | ')
    assert parts[10].startswith('E:')
    parts[10] = 'E:' + ('QQ==' if parts[10] == 'E:' else parts[10][2:-4] + 'QUFB')
    lines[i] = ' | '.join(parts)
    return lines


def gone_in_both(directory):
    for label in ('base', 'head'):
        edit(directory, f'dev-{label}.txt', gone)


def rename_absent(directory):
    for label in ('base', 'head'):
        old = os.path.join(directory, f'absent-{label}.txt')
        lines = [('bogus' + l[len('absent'):]) if l.startswith('absent | ') else l for l in rows_of(old)]
        os.remove(old)
        write(os.path.join(directory, f'bogus-{label}.txt'), lines)


def remove_absent(directory):
    for label in ('base', 'head'):
        os.remove(os.path.join(directory, f'absent-{label}.txt'))


def other_variant(directory):
    shutil.copy(os.path.join(directory, 'absent-head.txt'), os.path.join(directory, 'absent-b2q.txt'))


# name: (fault, status, a text the output must hold). A fault is
# (FILE, change) or a function of the directory.
CASES = {
    'the rows as measured': (None, 0, "rows where base is not 134: {'head': 9620}"),
    'a row with a field dropped': (('absent-head.txt', drop_last_field), 1, 'recount: FAIL: malformed row'),
    'a row of E66\'s nine fields among thirteen': (('dev-base.txt', nine_fields), 1, 'recount: FAIL: malformed row'),
    'a row with an empty status': (('dev-head.txt', empty_status), 1, 'recount: FAIL: malformed row'),
    'a row of another environment in the file': (('absent-head.txt', other_environment), 1,
                                                  'recount: FAIL: malformed row'),
    'a duplicate key': (('dev-head.txt', duplicate), 1, 'recount: FAIL: duplicate key'),
    'a row missing for one binary': (('dev-head.txt', remove), 1, '0 rows not in the matrix, 1 of the matrix missing'),
    'a configuration not of the 24': (('absent-head.txt', config('bogus')), 1,
                                      "recount: FAIL: unexpected configuration 'bogus'"),
    'a configuration of the 24 not in this matrix (n2)': (('absent-base.txt', config('n2')), 1,
                                                          '1 rows not in the matrix'),
    'a row renamed to check gone.vtx in one binary': (('dev-head.txt', gone), 1, '1 rows not in the matrix'),
    'R75e-2: a row renamed to check gone.vtx in both binaries': (gone_in_both, 1, '1 rows not in the matrix'),
    'R75e-2: absent renamed to bogus in both binaries': (rename_absent, 1,
                                                        "environments ['bogus', 'dev'], expected ['absent', 'dev']"),
    'R75e-2: both binaries\' rows of absent removed': (remove_absent, 1, "environments ['dev'], expected ['absent', 'dev']"),
    'a file of a variant not counted': (other_variant, 1, 'recount: FAIL: unexpected variant'),
    'standard error changed in one row where today\'s runs: counted, not a failure':
        (('dev-head.txt', changed_stream), 0, "differ (whole row): {'head': 1}"),
}


def run_case(recount, rows, scratch, n, fault):
    directory = os.path.join(scratch, f'case{n}', 'mx-release')
    os.makedirs(directory)
    for name in FILES:
        shutil.copy(os.path.join(rows, name), directory)
    if isinstance(fault, tuple):
        edit(directory, *fault)
    elif fault is not None:
        fault(directory)
    env = dict(os.environ, VARIANTS='head')
    done = subprocess.run([sys.executable, '-I', recount, directory], capture_output=True, text=True, env=env,
                          check=False)
    return done.returncode, done.stdout + done.stderr


def main():
    recount, rows, scratch = sys.argv[1:4]
    failures = 0
    for n, (name, (fault, status, text)) in enumerate(CASES.items(), 1):
        got, output = run_case(recount, rows, scratch, n, fault)
        held = got == status and text in output
        failures += not held
        print(f'{"as expected" if held else "NOT AS EXPECTED"}: {name}: status {got} (expected {status})')
        print('    ' + output.strip().replace('\n', '\n    ')[:600])
    print(f'{len(CASES) - failures} of {len(CASES)} as expected')
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
