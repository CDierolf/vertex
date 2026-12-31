# VTX-026, the implementing step (ADR-0012 W4, "The evidence the implementing
# step must bring"; R75-GPT-5, R75-GPT-6): checks the rows of two binaries
# and compares them, both streams byte for byte.
#
#   python3 -I VTX-026-streams.py SPEC DIR BASE NEW [--sha BASE=HEX NEW=HEX]
#
# DIR holds ENV-BASE.txt and ENV-NEW.txt for each environment SPEC names, as
# VTX-026-mx-case.sh writes them: thirteen fields, E66's nine and then O:
# and E: (standard output and standard error whole, base64), F: (the SHA-256
# of every regular file left in the case directory but o and e) and N:
# (/dev/null whole where it is a regular file, else "-").
#
# It fails, with status 2 and a line "streams: FAIL: ...", before comparing
# anything, on: a malformed row (not thirteen fields, a field without its
# tag, a status that is not a number, base64 that does not decode, a digest
# list that is not NAME:SHA-256 entries); a duplicate key; a row whose
# environment, configuration, state or command SPEC does not hold; a key of
# SPEC missing for either binary; a file without its "# done ENV LABEL N
# cases" line, or whose N is not its count of rows; a header whose binary's
# SHA-256 is not the one given with --sha; and a missing file.
#
# Then, for every key where BASE's status is not 134, it compares the status,
# both streams whole, the files made and links replaced, the digests and
# /dev/null, byte for byte, and prints each row that differs with the field
# and, for a stream, the first byte that differs and the line it is in. It
# also counts the rows that differ in E66's nine fields alone, which keep
# prefixes, so that the two counts can be told apart. Where BASE's status is
# 134 it counts NEW's statuses. Status 1 when any row differs where BASE's
# status is not 134, else 0.
#
# Normalisations: none. Every binary runs from the same path and in case
# directories of the same names (VTX-026-mx-matrix.sh), so the program's
# path and the case directory are the same bytes in both rows. The only
# rewriting is of the key: the case directory that VTX-026-mx-case.sh puts
# into two command lines in place of @D is read back as @D, so that the key
# is the matrix's; the row's other fields are compared as written.
import base64, binascii, collections, itertools, re, sys

STATES = [''.join(t) for t in itertools.product('ucp', repeat=3)]
MX_CMDS = ['check ok.vtx', 'check bad.vtx', 'check missing.vtx', 'build ok.vtx -o out', '--help', '-h', 'frob', '',
           'check /dev/stdin', 'check /dev/stdout', 'check /dev/stderr', 'check l2', 'build ok.vtx -o l1',
           'build ok.vtx -o l2', 'build bad.vtx -o l2', 'build missing.vtx -o l2', 'check /proc/self/fd/0@D/ok.vtx',
           'build ok.vtx -o /proc/self/fd/1@D/x1', 'build ok.vtx -o l0', 'build /dev/stdin -o out']
F18 = ('free epollerr epollkill fcntlerr fcntlkill getflerr getflkill fcntlnosys getflnosys pollinval pollerr '
       'pollkill pollnomem pollnosys sockerr sockkill cloexecerr cloexeckill').split()
LIMITS = 'n1 n2 n3 n4 n5'.split()
R17 = ('free fcntlkill getflkill fcntlerr getflerr fcntlnosys getflnosys pollinval pollerr pollkill epollerr '
       'epollkill n1 n3 n4 cloexecerr cloexeckill').split()


def mx_debug():
    envs = {'dev': F18 + LIMITS + ['excl'], 'absent': F18 + LIMITS}
    envs.update({e: F18 + ['excl'] for e in ('fifo', 'prog', 'regular')})
    envs.update({e: F18 for e in ('dir', 'dangling', 'nodevmount', 'mode000', 'ro')})
    return {e: (c, STATES, MX_CMDS) for e, c in envs.items()}


E1_SOURCES = ['/dev/stdin', '/dev/fd/0', '/proc/self/fd/0', '/dev/stdout', '/dev/fd/1', '/proc/self/fd/1',
              '/dev/stderr', '/dev/fd/2', '/proc/self/fd/2', 'l0', 'l1', 'l2']
E1_OUTPUTS = ['/dev/stdin', '/dev/stdout', '/dev/stderr', '/dev/fd/1', '/proc/self/fd/1', 'l0', 'l1', 'l2', 'lout']
E1_CMDS = (['check ok.vtx', 'check bad.vtx', 'check missing.vtx', 'build ok.vtx -o out', 'build bad.vtx -o out',
            '--help', '-h', 'frob'] + [c for s in E1_SOURCES for c in (f'check {s}', f'build {s} -o out')]
           + [c for o in E1_OUTPUTS for c in (f'build ok.vtx -o {o}', f'build bad.vtx -o {o}')])
E25_CMDS = ['check ok.vtx', 'check bad.vtx', 'check missing.vtx', 'check ../big.vtx', 'build ok.vtx -o out',
            'build bad.vtx -o out', '--help', 'frob', 'check /dev/stdin', 'check /dev/fd/0', 'check /proc/self/fd/0',
            'check l0', 'build /dev/stdin -o out', 'check /dev/stdout', 'check l1', 'check /dev/stderr', 'check l2',
            'build ok.vtx -o l0', 'build ok.vtx -o l1', 'build ok.vtx -o l2', 'build ok.vtx -o lout']

# Each SPEC: environment -> (configurations, states, command lines). "test" is
# the small matrix of VTX-026-streams-negative.sh.
SPECS = {
    'mx-debug': mx_debug,
    'mx-release': lambda: {e: (R17, STATES, MX_CMDS) for e in ('dev', 'absent')},
    'e1': lambda: {'dev': (['free'], ['uuu', 'cuu', 'ucu', 'uuc', 'ccc'], E1_CMDS)},
    'e25': lambda: {e: (['free'], ['uuu', 'cuu', 'ucu', 'uuc', 'ccu', 'cuc', 'ucc', 'ccc'], E25_CMDS)
                    for e in ('dev', 'absent', 'dir', 'dangling', 'nodevmount', 'mode000')},
    'test': lambda: {'t': (['free', 'n4'], ['uuu', 'cuu'], ['--help', 'check bad.vtx'])},
}
TAGS = ['out[', 'err[', 'made[', 'replaced[', 'O:', 'E:', 'F:', 'N:']
DIGESTS = re.compile(r'^([^,:/]+:[0-9a-f]{64},)*$')
STATUS = re.compile(r'^[0-9]+(\([a-z0-9]+\))?$')
CASE_DIR = re.compile(r'(/proc/self/fd/[0-9])/\S*?/priv/c[0-9]+/')


def fail(message):
    print('streams: FAIL: ' + message)
    sys.exit(2)


def decode(text, where):
    if text == '-':
        return None
    try:
        return base64.b64decode(text, validate=True)
    except (binascii.Error, ValueError):
        fail(f'base64 that does not decode {where}')


def parse(line, where):
    parts = line.rstrip('\n').split(' | ')
    if len(parts) != 13:
        fail(f'malformed row, {len(parts)} fields {where}')
    for part, tag in zip(parts[5:], TAGS):
        if not part.startswith(tag):
            fail(f'malformed row, field without {tag!r} {where}')
    if not STATUS.match(parts[4]):
        fail(f'malformed row, status {parts[4]!r} {where}')
    if not DIGESTS.match(parts[11][2:]):
        fail(f'malformed row, digests {parts[11][:40]!r} {where}')
    if parts[12] != 'N:-':
        decode(parts[12][2:], where)
    key = (parts[0], parts[1], parts[2], CASE_DIR.sub(r'\1@D/', parts[3]))
    row = {'status': parts[4], 'e66': tuple(parts[4:9]), 'out': decode(parts[9][2:], where),
           'err': decode(parts[10][2:], where), 'files': parts[11][2:], 'null': parts[12][2:]}
    return key, row


def load(path, env, label, spec, sha):
    try:
        lines = open(path, encoding='utf-8', errors='strict').read().splitlines()
    except (OSError, UnicodeDecodeError) as error:
        fail(f'{path}: {error}')
    configs, states, cmds = spec
    rows, done = {}, None
    for n, line in enumerate(lines, 1):
        where = f'{path}:{n}'
        if line.startswith('# done '):
            done = line.split()
            continue
        if line.startswith('#'):
            if sha and n == 1 and line.split()[3] != sha:
                fail(f'{path}: the header names binary {line.split()[3][:16]}, expected {sha[:16]}')
            continue
        key, row = parse(line, where)
        if key[0] != env or key[1] not in configs or key[2] not in states or key[3] not in cmds:
            fail(f'unexpected row {key} {where}')
        if key in rows:
            fail(f'duplicate key {key} {where}')
        rows[key] = row
    if done is None or done[2:4] != [env, label] or done[4] != str(len(rows)):
        fail(f'{path}: no "# done {env} {label} {len(rows)} cases" line')
    want = {(env, c, s, m) for c in configs for s in states for m in cmds}
    if set(rows) != want:
        lost = sorted(want - set(rows))
        fail(f'{path}: {len(lost)} of the matrix missing{" (first " + str(lost[0]) + ")" if lost else ""}')
    return rows


def first_difference(a, b):
    a, b = a or b'', b or b''
    at = next((i for i in range(min(len(a), len(b))) if a[i] != b[i]), min(len(a), len(b)))
    line = a[:at].count(b'\n') + 1
    def around(s):
        start = s.rfind(b'\n', 0, at) + 1
        end = s.find(b'\n', at)
        return s[start:end if end >= 0 else len(s)]
    return f'byte {at} of {len(a)} and {len(b)}, line {line}: {around(a)!r} against {around(b)!r}'


def compare(key, b, n, report):
    fields = []
    if b['status'] != n['status']:
        fields.append(f'status {b["status"]} against {n["status"]}')
    for name, label in (('out', 'standard output'), ('err', 'standard error')):
        if b[name] != n[name]:
            fields.append(f'{label} differs at {first_difference(b[name], n[name])}')
    if b['e66'][3:] != n['e66'][3:]:
        fields.append(f'files made or links replaced {b["e66"][3:]} against {n["e66"][3:]}')
    if b['files'] != n['files']:
        fields.append(f'digests {b["files"]!r} against {n["files"]!r}')
    if b['null'] != n['null']:
        fields.append('/dev/null differs')
    if fields:
        report.append(' | '.join(key) + ': ' + '; '.join(fields))
    return bool(fields), b['e66'] != n['e66']


def main(argv):
    if len(argv) < 4:
        sys.exit(__doc__ or 'usage: VTX-026-streams.py SPEC DIR BASE NEW [--sha BASE=HEX NEW=HEX]')
    spec_name, directory, base, new = argv[:4]
    shas = dict(a.split('=', 1) for a in argv[5:]) if len(argv) > 4 and argv[4] == '--sha' else {}
    if spec_name not in SPECS:
        fail(f'no matrix {spec_name!r}')
    spec = SPECS[spec_name]()
    totals = collections.Counter()
    aborts = collections.Counter()
    report = []
    per_env = []
    for env in sorted(spec):
        rb = load(f'{directory}/{env}-{base}.txt', env, base, spec[env], shas.get(base))
        rn = load(f'{directory}/{env}-{new}.txt', env, new, spec[env], shas.get(new))
        counts = collections.Counter(rows=len(rb))
        for key in sorted(rb):
            if rb[key]['status'].startswith('134'):
                counts['base 134'] += 1
                aborts[rn[key]['status'].split('(')[0]] += 1
                continue
            counts['base runs'] += 1
            whole, e66 = compare(key, rb[key], rn[key], report)
            counts['whole'] += whole
            counts['e66 fields'] += e66
            counts['status'] += rb[key]['status'] != rn[key]['status']
        per_env.append((env, counts))
        totals.update(counts)
    print(f'{spec_name} {directory}: {base} against {new}')
    print('environment | rows | base not 134 | differ in status | differ in E66\'s fields | differ whole | base 134')
    for env, c in per_env + [('all', totals)]:
        print(f'{env} | {c["rows"]} | {c["base runs"]} | {c["status"]} | {c["e66 fields"]} | {c["whole"]} | {c["base 134"]}')
    print(f'where {base} gives 134, {new} gives: ' + ', '.join(f'{s} x{k}' for s, k in sorted(aborts.items(), key=lambda x: int(x[0]))))
    for line in report:
        print('DIFFERS: ' + line)
    return 1 if report else 0


if __name__ == '__main__':
    sys.exit(main(sys.argv[1:]))
