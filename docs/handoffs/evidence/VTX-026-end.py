# VTX-026, the implementing step: E66's twelve end cases, rebuilt (try-090's
# end/end.sh and end.py were lost with the scratch directory; their account
# is try-090's RESULTS.md, section 12, and VTX-026-matrix-summary.md), with
# standard error kept whole.
#
# Three command lines (check ok.vtx, check bad.vtx, --help), each with four
# kinds of standard error: a pipe whose reader is gone, a pipe whose reader
# is open, a file under RLIMIT_FSIZE 0, a file with no limit. Part 1, /dev in
# place: the launcher's -c 0 -p 1 -n 1:1. Part 2, /dev an empty tmpfs with
# the links fd, stdin, stdout and stderr: -c 0 -p 1 -s epollerr and -c 0 -s
# epollerr, where the start must end. Standard output is descriptor 1, the
# root directory open only as a path, in every launch, so nothing of it is
# kept.
#
# Run INSIDE `unshare -r -m`, by the interpreter's own path (not a shim that
# may open /dev/null, which part 2 must not create):
#   PYTHON -I VTX-026-end.py LAUNCH RUNS LABEL=BINARY...
# Prints one row a case: part | launch | standard error | command | status |
# bytes on standard error | E:standard error whole, base64; then, for each
# binary after the first, the rows that differ from the first's where the
# first's status is not 134, and a count of statuses.
#
# Expected, written before the run (2026-12-17), as E66 found for B2R: part 1,
# 2 in all twelve for both binaries, standard error the same bytes; part 2,
# today's 134 in all 24, the built command 2 in all 24, never 141 (SIGPIPE)
# or 153 (SIGXFSZ), nothing written where standard error is a broken pipe or
# a file at its size limit, and the start's one line, 164 bytes, where it is
# usable.
import base64, os, resource, shutil, subprocess, sys

COMMANDS = [['check', 'ok.vtx'], ['check', 'bad.vtx'], ['--help']]
KINDS = ['brokenpipe', 'pipe', 'fsize0', 'file']
PARTS = [('1', 'dev', ['-c', '0', '-p', '1', '-n', '1:1'])]
PARTS2 = [('2', 'absent', ['-c', '0', '-p', '1', '-s', 'epollerr']), ('2', 'absent', ['-c', '0', '-s', 'epollerr'])]


def no_file_size():
    resource.setrlimit(resource.RLIMIT_FSIZE, (0, 0))


def one(launch, binary, opts, command, kind, directory):
    os.makedirs(directory)
    for name in ('ok.vtx', 'bad.vtx'):
        shutil.copy(os.path.join(RUNS, name), directory)
    stdin = os.open(os.path.join(directory, 'ok.vtx'), os.O_RDONLY)
    stdout = os.open(os.path.join(directory, 'o'), os.O_WRONLY | os.O_CREAT, 0o644)
    reader = None
    preexec = None
    if kind in ('brokenpipe', 'pipe'):
        reader, stderr = os.pipe()
        if kind == 'brokenpipe':
            os.close(reader)
            reader = None
    else:
        stderr = os.open(os.path.join(directory, 'e'), os.O_WRONLY | os.O_CREAT, 0o644)
        if kind == 'fsize0':
            preexec = no_file_size
    child = subprocess.Popen([launch] + opts + ['--', binary] + command, cwd=directory, stdin=stdin,
                             stdout=stdout, stderr=stderr, preexec_fn=preexec, close_fds=True)
    for fd in (stdin, stdout, stderr):
        os.close(fd)
    data = b''
    if reader is not None:
        with os.fdopen(reader, 'rb') as pipe:
            data = pipe.read()
    try:
        status = child.wait(timeout=10)
    except subprocess.TimeoutExpired:
        child.kill()
        child.wait()
        status = 124
    if status < 0:
        status = 128 - status
    if kind in ('fsize0', 'file'):
        with open(os.path.join(directory, 'e'), 'rb') as f:
            data = f.read()
    return status, data


def run(parts, launch, binaries, rows):
    n = len(rows)
    for part, env, opts in parts:
        for command in COMMANDS:
            for kind in KINDS:
                for label, binary in binaries:
                    n += 1
                    status, data = one(launch, binary, opts, command, kind, f'{RUNS}/priv/end{n}')
                    row = (part + ' ' + env, ' '.join(opts), kind, ' '.join(command))
                    rows.append((label, row, status, data))
                    print(f'{label} | {" | ".join(row)} | {status} | {len(data)} | E:{base64.b64encode(data).decode()}',
                          flush=True)


def no_dev_null():
    for command in (['mount', '-t', 'tmpfs', '-o', 'mode=755', 'none', '/dev'], ['ln', '-s', '/proc/self/fd', '/dev/fd'],
                    ['ln', '-s', '/proc/self/fd/0', '/dev/stdin'], ['ln', '-s', '/proc/self/fd/1', '/dev/stdout'],
                    ['ln', '-s', '/proc/self/fd/2', '/dev/stderr']):
        subprocess.run(command, check=True)
    if os.path.exists('/dev/null'):
        sys.exit('/dev/null is still there')


def main():
    global RUNS
    launch, RUNS = sys.argv[1], sys.argv[2]
    subprocess.run(['mount', '-t', 'tmpfs', '-o', 'mode=755,size=256m', 'none', f'{RUNS}/priv'], check=True)
    binaries = []
    for spec in sys.argv[3:]:
        label, path = spec.split('=', 1)
        copy = f'{RUNS}/priv/{label}/vertex'
        os.makedirs(os.path.dirname(copy))
        shutil.copy2(path, copy)
        binaries.append((label, copy))
    rows = []
    run(PARTS, launch, binaries, rows)
    no_dev_null()
    run(PARTS2, launch, binaries, rows)
    first = binaries[0][0]
    by = {(label, row): (status, data) for label, row, status, data in rows}
    for label, _ in binaries[1:]:
        differ, runs, aborts = 0, 0, {}
        for (lab, row), (status, data) in by.items():
            if lab != first:
                continue
            other = by[(label, row)]
            if status == 134:
                aborts[other[0]] = aborts.get(other[0], 0) + 1
                continue
            runs += 1
            if other != (status, data):
                differ += 1
                print(f'DIFFERS: {label} | {" | ".join(row)}: {status} {data!r} against {other[0]} {other[1]!r}')
        print(f'{label} against {first}: {runs} rows where {first} does not give 134, {differ} differ whole; '
              f'where it gives 134, {label} gives {dict(sorted(aborts.items()))}')


if __name__ == '__main__':
    main()
