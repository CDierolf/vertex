# VTX-026, the implementing step: the negative tests of VTX-026-streams.py,
# written, with what each must give, before the harness was run on any real
# row (ADR-0012 W4: "the harness shown to report a same-length substitution
# in standard output and a changed later line of standard error").
#
#   python3 -I VTX-026-streams-negative.py HARNESS SCRATCH
#
# For each case it writes the rows of the harness's matrix "test" (one
# environment t, configurations free and n4, states uuu and cuu, command
# lines --help and check bad.vtx: eight rows a binary) for two binaries,
# base and new, into a fresh directory under SCRATCH, makes the one change
# the case names, runs the harness and checks its status and that a line of
# its output holds the text the case expects. It prints one line a case and
# exits 1 if any case did not give what it expects.
import base64, os, subprocess, sys

USAGE = (b'usage: vertex check <source>\n       vertex build <source> -o <output>\n'
         b'       vertex --help\n')
BAD = b'bad.vtx:2:14: error[invalid-token]: unexpected character `@`\n'
LONG_ERR = BAD * 6  # 366 bytes (BAD is 61): past the 300 that E66 kept
OK_SHA = 'ee87bab432a2ebef46ed14365cab70ea8bcb5264e6ca6134e5bf6ec8e587ee02'


def b64(data):
    return base64.b64encode(data).decode()


def row(config, state, command, status=None, out=None, err=None, files=None, null='-'):
    help_ = command == '--help'
    status = status if status is not None else ('0' if help_ else '1')
    out = out if out is not None else (USAGE if help_ else b'')
    err = err if err is not None else (b'' if help_ else LONG_ERR)
    files = files if files is not None else f'ok.vtx:{OK_SHA},'
    e66_out = ' '.join(out[:40].decode('latin-1')).replace('\n', '\\n')[:60]  # od -c shows a newline as \n
    e66_err = err[:300].decode('latin-1').replace('\n', '|')[:220]
    return (f't | {config} | {state} | {command} | {status} | out[{e66_out}] | err[{e66_err}] | made[] | '
            f'replaced[] | O:{b64(out)} | E:{b64(err)} | F:{files} | N:{null}')


KEYS = [(c, s, m) for c in ('free', 'n4') for s in ('uuu', 'cuu') for m in ('--help', 'check bad.vtx')]


def rows(changes=None):
    changes = changes or {}
    lines = []
    for key in KEYS:
        if key in changes and changes[key] is None:
            continue
        lines.append(changes.get(key, row(*key)))
    return lines


def write(directory, label, lines, header=True, done=None, sha='0' * 64):
    with open(f'{directory}/t-{label}.txt', 'w', encoding='utf-8') as f:
        if header:
            f.write(f'# t {label} {sha} (run as /x/priv/vertex, {sha}): probe\n')
        for line in lines:
            f.write(line + '\n')
        f.write(done if done is not None else f'# done t {label} {len(lines)} cases\n')


HELP = ('free', 'uuu', '--help')
BADK = ('free', 'uuu', 'check bad.vtx')
SUBSTITUTED = USAGE.replace(b'--help', b'--hELp')  # same length, at byte 87 of 91
LATER_LINE = BAD + b'bad.vtx:2:14: error[invalid-token]: unexpected character `#`\n' + BAD * 4
PAST_300 = BAD * 5 + b'bad.vtx:2:14: error[invalid-token]: unexpected character `!`\n'

# name: (base's changes, new's changes, other writes, status, a text a line of the output must hold)
CASES = {
    'the same rows': ({}, {}, None, 0, 'all | 8 | 8 | 0 | 0 | 0 | 0'),
    'a same-length substitution in standard output, past the 40 bytes E66 kept':
        ({}, {HELP: row(*HELP, out=SUBSTITUTED)}, None, 1,
         "standard output differs at byte 87 of 91 and 91, line 3: b'       vertex --help' against b'       vertex --hELp'"),
    'the same substitution, E66\'s fields alone see nothing':
        ({}, {HELP: row(*HELP, out=SUBSTITUTED)}, None, 1, 'all | 8 | 8 | 0 | 0 | 1 | 0'),
    'a changed later line of standard error, the same length':
        ({}, {BADK: row(*BADK, err=LATER_LINE)}, None, 1, 'standard error differs at byte 119 of 366 and 366, line 2'),
    'standard error changed past the 300 bytes E66 kept':
        ({}, {BADK: row(*BADK, err=PAST_300)}, None, 1, 'all | 8 | 8 | 0 | 0 | 1 | 0'),
    'a byte more at the end of standard output':
        ({}, {HELP: row(*HELP, out=USAGE + b'\n')}, None, 1, 'standard output differs at byte 91 of 91 and 92'),
    'a status that differs': ({}, {BADK: row(*BADK, status='2')}, None, 1, 'status 1 against 2'),
    'a file left that differs':
        ({}, {BADK: row(*BADK, files=f'ok.vtx:{OK_SHA},out:{"0" * 64},')}, None, 1, 'digests'),
    '/dev/null that differs': ({}, {BADK: row(*BADK, null=b64(b'x'))}, None, 1, '/dev/null differs'),
    'where base gives 134, a difference is counted, not reported':
        ({BADK: row(*BADK, status='134(sig6)', err=b'')}, {}, None, 0, 'where base gives 134, new gives: 1 x1'),
    'a malformed row, twelve fields':
        ({}, {BADK: row(*BADK).rsplit(' | ', 1)[0]}, None, 2, 'streams: FAIL: malformed row, 12 fields'),
    'a malformed row, base64 that does not decode':
        ({}, {BADK: row(*BADK).replace(' | E:', ' | E:*')}, None, 2, 'streams: FAIL: base64 that does not decode'),
    'a malformed row, a status that is not a number':
        ({}, {BADK: row(*BADK, status='')}, None, 2, "streams: FAIL: malformed row, status ''"),
    'a duplicate key': ({}, {}, 'duplicate', 2, 'streams: FAIL: duplicate key'),
    'a row missing for one binary': ({}, {BADK: None}, None, 2, 't-new.txt: no "# done t new 7 cases" line'),
    'a row missing, the count of the done line changed with it':
        ({}, {BADK: None}, 'recount', 2, "t-new.txt: 1 of the matrix missing (first ('t', 'free', 'uuu', 'check bad.vtx'))"),
    'an unexpected configuration':
        ({}, {BADK: row(*BADK).replace(' | free | ', ' | bogus | ')}, None, 2, "streams: FAIL: unexpected row ('t', 'bogus'"),
    'an unexpected command line':
        ({}, {BADK: row(*BADK).replace('check bad.vtx', 'check gone.vtx')}, None, 2, 'streams: FAIL: unexpected row'),
    'a run cut off: no done line': ({}, {}, 'nodone', 2, 'no "# done t new'),
    'the rows of another binary': ({}, {}, 'sha', 2, 'the header names binary'),
    'a file missing': ({}, {}, 'nofile', 2, 'streams: FAIL: '),
}


def run_case(harness, scratch, n, name, base_changes, new_changes, other):
    directory = f'{scratch}/case{n}'
    os.makedirs(directory)
    base_lines, new_lines = rows(base_changes), rows(new_changes)
    if other == 'duplicate':
        new_lines.append(new_lines[0])
    write(directory, 'base', base_lines)
    if other == 'recount':
        write(directory, 'new', new_lines, done=f'# done t new {len(new_lines)} cases\n')
    elif other == 'nodone':
        write(directory, 'new', new_lines, done='')
    elif other == 'sha':
        write(directory, 'new', new_lines, sha='1' * 64)
    elif other != 'nofile':
        missing_done = any(v is None for v in new_changes.values())
        done = f'# done t new {len(new_lines) + 1} cases\n' if missing_done else None
        write(directory, 'new', new_lines, done=done)
    command = [sys.executable, '-I', harness, 'test', directory, 'base', 'new', '--sha', 'base=' + '0' * 64,
               'new=' + '0' * 64]
    done = subprocess.run(command, capture_output=True, text=True, check=False)
    return done.returncode, done.stdout + done.stderr


def main():
    harness, scratch = sys.argv[1], sys.argv[2]
    failures = 0
    for n, (name, (base_changes, new_changes, other, status, text)) in enumerate(CASES.items(), 1):
        got, output = run_case(harness, scratch, n, name, base_changes, new_changes, other)
        held = got == status and any(text in line for line in output.splitlines())
        failures += not held
        print(f'{"as expected" if held else "NOT AS EXPECTED"}: {name}: status {got} (expected {status})')
        if not held:
            print('    ' + output.replace('\n', '\n    '))
    print(f'{len(CASES) - failures} of {len(CASES)} as expected')
    return 1 if failures else 0


if __name__ == '__main__':
    sys.exit(main())
