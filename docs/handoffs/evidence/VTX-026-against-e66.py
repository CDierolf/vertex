# VTX-026, the implementing step: holds this step's rows against E66's, in
# E66's nine fields, to show that the rebuilt drivers reproduce E66 for
# today's command and for B2R as measured then.
#
#   python3 -I VTX-026-against-e66.py E66DIR E66LABEL DIR LABEL RUNS [-release]
#
# E66's rows (try-092/mx-out.tar.gz, ENV-E66LABEL.txt, nine fields) and
# this step's (ENV-LABEL.txt, thirteen fields, VTX-026-mx-case.sh) were
# made in other directories, so two paths differ between them, and both are
# mapped, the only normalisations here:
#   - the program's path, which the loader's message names at limits 1 to
#     3: E66 ran try-092/bin/vertex-base (or -b2r, and -release), this step
#     RUNS/priv/vertex;
#   - the case directory, which two command lines name and some messages
#     repeat: E66's try-092/mx/priv/cN, this step's RUNS/priv/cN, N counted
#     in the same order.
# Because the paths are of different lengths, E66's prefixes cannot be
# compared with this step's prefixes as written: this step's standard error
# and /dev/null, whole, are mapped to E66's paths first, and E66's prefixes
# are then computed from them as VTX-026-mx-case.sh (and E66's rv-case.sh)
# computes them: the first 300 bytes, newlines as |, cut to 220 bytes; and
# /dev/null's first 60 bytes. Standard output holds no path; its field is
# compared as written. Status 2 on a malformed row, a missing or extra key;
# 1 if any row differs; else 0.
import base64, os, re, sys

E66 = '/tmp/claude-1000/s/949422902579/scratchpad/try-092'


def e66_rows(path):
    rows = {}
    for line in open(path, encoding='utf-8', errors='surrogateescape'):
        if line.startswith('#'):
            continue
        parts = line.rstrip('\n').split(' | ')
        if len(parts) != 9:
            print(f'against-e66: FAIL: {path}: malformed row')
            sys.exit(2)
        key = tuple(parts[:3]) + (re.sub(r'(/proc/self/fd/[0-9])/\S+/priv/c[0-9]+/', r'\1@D/', parts[3]),)
        rows[key] = parts[4:]
    return rows


def our_rows(path, program, cases):
    rows = {}
    for line in open(path, encoding='utf-8', errors='surrogateescape'):
        if line.startswith('#'):
            continue
        parts = line.rstrip('\n').split(' | ')
        if len(parts) != 13:
            print(f'against-e66: FAIL: {path}: malformed row')
            sys.exit(2)
        key = tuple(parts[:3]) + (re.sub(r'(/proc/self/fd/[0-9])/\S+/priv/c[0-9]+/', r'\1@D/', parts[3]),)

        def mapped(data):
            return data.replace(program[1].encode(), program[0].encode()).replace(cases[1].encode(), cases[0].encode())
        err = mapped(base64.b64decode(parts[10][2:]))
        err_field = 'err[' + err[:300].replace(b'\n', b'|')[:220].decode('utf-8', 'surrogateescape') + ']'
        replaced = parts[8]
        if parts[12][2:] != '-':
            null = mapped(base64.b64decode(parts[12][2:]))
            replaced = replaced.split(' null[')[0] + ' null[' + null[:60].replace(b'\n', b'|').decode('utf-8', 'surrogateescape') + ']'
        rows[key] = [parts[4], parts[5], err_field, parts[7], replaced]
    return rows


def main(e66_dir, e66_label, our_dir, our_label, runs, suffix=''):
    program = (f'{E66}/bin/vertex-{e66_label}{suffix}', f'{runs}/priv/vertex')
    cases = (f'{E66}/mx/priv/c', f'{runs}/priv/c')
    status, total, differ = 0, 0, 0
    for name in sorted(os.listdir(e66_dir)):
        if not name.endswith(f'-{e66_label}.txt') or name.startswith('log-'):
            continue
        env = name[:-len(f'-{e66_label}.txt')]
        try:
            theirs = e66_rows(os.path.join(e66_dir, name))
            ours = our_rows(os.path.join(our_dir, f'{env}-{our_label}.txt'), program, cases)
        except (OSError, UnicodeDecodeError, ValueError) as error:
            print(f'against-e66: FAIL: {env}: {error}')
            return 2
        if set(theirs) != set(ours):
            print(f'against-e66: FAIL: {env}: {len(set(theirs) - set(ours))} keys of E66 missing here, '
                  f'{len(set(ours) - set(theirs))} here not in E66')
            return 2
        n = 0
        for key in sorted(theirs):
            total += 1
            if theirs[key] != ours[key]:
                n += 1
                print(f'DIFFERS: {" | ".join(key)}: E66 {theirs[key]} here {ours[key]}')
        differ += n
        print(f'{env}: {len(theirs)} rows, {n} differ')
    print(f'E66 {e66_label}{suffix} against {our_label}: {total} rows, {differ} differ in E66\'s fields')
    return 1 if differ else status


if __name__ == '__main__':
    sys.exit(main(*sys.argv[1:]))
