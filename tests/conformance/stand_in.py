"""Stand-ins for `vertex`, and for the recipe that builds the official one,
for the runner's own tests.

`script(defect)` gives the text of a small program with the command line of
`vertex`. It knows three things about a source: one that holds `@` is
rejected there with `invalid-token`, one that holds `TRAP` builds a program
that traps as section 5.2 of the specification says, one that holds
`SEVENTY` builds a program that exits with 70 and writes nothing, and every
other builds a program that exits with 7. With a defect it does one thing
wrong, which the runner has to notice.

It is no compiler, and nothing here is evidence about one.
"""

import functools
import signal
import struct

def code_exits(status):
    """exit_group(status)"""
    return b"\xbf" + struct.pack("<I", status) + bytes.fromhex("b8e7000000" "0f05")


TRAP_MESSAGE = b"vertex: trap: division by zero\n"
BASE = 0x400000
PT_LOAD, PT_DYNAMIC, PT_INTERP, PT_GNU_STACK = 1, 2, 3, 0x6474E551
EXECUTE, WRITE, READ = 1, 2, 4


def code_traps(address, *, blocks=True, after_the_write=b""):
    """The three steps of a trap, in code that starts at `address`:
    rt_sigprocmask(SIG_BLOCK, {PIPE, XFSZ}, NULL, 8), unless `blocks` is
    false; write(2, message, length); exit_group(70). `after_the_write` runs
    before the last, with what `write` gave in RAX. The message and the set
    follow the code."""
    signals = struct.pack("<Q", 1 << (signal.SIGPIPE - 1) | 1 << (signal.SIGXFSZ - 1))

    def code(message):
        block = b"\xbf" + bytes(4) + b"\xbe" + struct.pack("<I", message + len(TRAP_MESSAGE))
        block += b"\xba" + bytes(4) + bytes.fromhex("41ba08000000" "b80e000000" "0f05")
        write = bytes.fromhex("bf02000000" "be") + struct.pack("<I", message)
        write += b"\xba" + struct.pack("<I", len(TRAP_MESSAGE)) + bytes.fromhex("b801000000" "0f05")
        return (block if blocks else b"") + write + after_the_write + code_exits(70)

    return code(address + len(code(0))) + TRAP_MESSAGE + signals


# mov edi, 71 and exit_group, unless RAX is not -9 (EBADF): cmp, jne.
EXITS_71_WHEN_CLOSED = bytes.fromhex("4883f8f7" "750c") + code_exits(71)
# write(1, the message again) if RAX is negative: test, jns.
TURNS_TO_STANDARD_OUTPUT = bytes.fromhex("4885c0" "790c" "bf01000000" "b801000000" "0f05")


def elf(code=None, *, extra=(), load_flags=READ | EXECUTE, stack_flags=READ | WRITE,
        machine=62, kind=2, entry=None, file_size=None, stack=True):
    """A small ELF file with one loadable segment that holds the headers and
    the code, or what `code` gives for the address where it will be. `extra`
    adds program headers of the given types."""
    types = [PT_LOAD] + ([PT_GNU_STACK] if stack else []) + list(extra)
    start = 64 + 56 * len(types)
    code = code_exits(7) if code is None else code(BASE + start) if callable(code) else code
    size = start + len(code)
    header = b"\x7fELF" + bytes([2, 1, 1, 0]) + bytes(8)
    header += struct.pack("<HHIQQQIHHHHHH", kind, machine, 1, BASE + start if entry is None else entry,
                          64, 0, 0, 64, 56, len(types), 0, 0, 0)
    table = b""
    for number in types:
        if number == PT_LOAD:
            shown = size if file_size is None else file_size
            table += struct.pack("<IIQQQQQQ", number, load_flags, 0, BASE, BASE, shown, shown, 4096)
        elif number == PT_GNU_STACK:
            table += struct.pack("<IIQQQQQQ", number, stack_flags, 0, 0, 0, 0, 0, 16)
        else:
            table += struct.pack("<IIQQQQQQ", number, READ, start, BASE + start, BASE + start, 1, 1, 1)
    return header + table + code


# The defects of the program built: what `build` writes instead.
BUILT = {
    "interp": dict(extra=[PT_INTERP]),
    "dynamic": dict(extra=[PT_DYNAMIC]),
    "writable-code": dict(load_flags=READ | WRITE | EXECUTE),
    "executable-stack": dict(stack_flags=READ | WRITE | EXECUTE),
    "no-stack-header": dict(stack=False),
    "segment-past-the-end": dict(file_size=8192),
    "entry-outside": dict(entry=BASE + 100000),
    "another-architecture": dict(machine=183),
    "program-status": dict(code=code_exits(8)),
    "program-signal": dict(code=bytes.fromhex("0f0b")),
    "program-hangs": dict(code=bytes.fromhex("ebfe")),
}

# The defects of the program that traps. Each does what a trap must in the
# ordinary run, with standard error open.
TRAPS = {
    "trap-does-not-block-sigpipe": dict(blocks=False),
    "trap-exits-71-when-closed": dict(after_the_write=EXITS_71_WHEN_CLOSED),
    "trap-turns-to-standard-output": dict(after_the_write=TURNS_TO_STANDARD_OUTPUT),
}

SCRIPT = '''#!/usr/bin/python3 -I
import os, signal, sys, time
DEFECT = {defect!r}
GOOD = {good!r}
TRAPS = {traps!r}
SEVENTY = {seventy!r}

def fail(status, text):
    sys.stderr.buffer.write(text)
    sys.stderr.flush()
    sys.exit(status)

def main(arguments):
    if DEFECT == "hangs":
        time.sleep(600)
    if DEFECT == "signal":
        os.kill(os.getpid(), signal.SIGSEGV)
    if DEFECT == "writes-to-standard-output":
        print("hello")
    if arguments in ([b"--help"], [b"-h"]):
        print("no use" if DEFECT == "empty-usage" else "build <source> -o <output> | check <source>")
        return 0
    build = len(arguments) == 4 and arguments[0] == b"build" and arguments[2] == b"-o"
    check = len(arguments) == 2 and arguments[0] == b"check"
    if not (build or check) or any(a.startswith(b"-") for a in (arguments[1], arguments[-1])):
        if DEFECT == "reads-on-a-usage-error":
            open(b"left-behind", "wb").close()
        fail(2, b"usage\\x1b[2J\\n" if DEFECT == "raw-escape" else b"usage\\n")
    path = arguments[1]
    try:
        source = open(path, "rb").read()
    except OSError:
        fail(2, b"cannot read the source\\n")
    if b"@" in source:
        return rejected(path, source, arguments)
    if DEFECT == "rejects-valid":
        fail(1, path + b":1:1: error[syntax]: no\\n")
    if DEFECT == "check-writes-a-file" and check:
        open(b"left-behind", "wb").close()
    if DEFECT == "diagnostic-with-status-0":
        sys.stderr.buffer.write(path + b":1:1: error[syntax]: but still\\n")
    if build:
        write_output(arguments[3], TRAPS if b"TRAP" in source else SEVENTY if b"SEVENTY" in source else GOOD)
    return 0

def rejected(path, source, arguments):
    before = source[:source.rindex(b"@") if DEFECT == "reports-the-last-error" else source.index(b"@")]
    line = before.count(b"\\n") + 1
    column = len(before) - before.rfind(b"\\n")
    if DEFECT == "accepts-invalid":
        if arguments[0] == b"build":
            write_output(arguments[3], GOOD)
        return 0
    if DEFECT == "output-left-behind" and arguments[0] == b"build":
        write_output(arguments[3], GOOD)
    if DEFECT == "temporary-file-left-behind" and arguments[0] == b"build":
        open(b".tmp-1", "wb").close()
    if DEFECT == "no-diagnostic":
        fail(1, b"it is wrong somewhere\\n")
    if DEFECT == "nothing-written":
        return 1
    if DEFECT == "build-says-something-else" and arguments[0] == b"build":
        path_shown, note = path, b"and more\\n"
    else:
        path_shown, note = path, b""
    column += DEFECT == "column"
    line += DEFECT == "line"
    kind = b"syntax" if DEFECT == "kind" else b"invalid-token"
    if DEFECT == "path":
        path_shown = b"./" + path
    message = b"unexpected `@`\\n" if DEFECT != "raw-tab" else b"unexpected\\t`@`\\n"
    header = b"%s:%d:%d: error[%s]: %s" % (path_shown, line, column, kind, message)
    if DEFECT == "second-header-is-right":
        header = path + b":1:1: error[syntax]: first\\n" + header
    status = 2 if DEFECT == "status" else 1
    fail(status, header + note)

def write_output(path, data):
    if DEFECT == "differs-between-builds":
        data += os.urandom(8)
    if DEFECT == "writes-in-place":
        with open(path, "wb") as file:
            file.write(data)
        os.chmod(path, 0o755)
        return
    temporary = path + b".tmp"
    with open(os.open(temporary, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o777), "wb") as file:
        file.write(data)
    if DEFECT == "ignores-the-umask":
        os.chmod(temporary, 0o777)
    if DEFECT == "not-executable":
        os.chmod(temporary, 0o644)
    if DEFECT == "second-file":
        open(path + b".map", "wb").close()
    os.rename(temporary, path)

sys.exit(main([os.fsencode(a) for a in sys.argv[1:]]))
'''


def script(defect="none"):
    """The text of a stand-in with that one defect, or with none."""
    good = b"no program" * 10 if defect == "not-a-program" else elf(**BUILT.get(defect, {}))
    traps = elf(functools.partial(code_traps, **TRAPS.get(defect, {})))
    return SCRIPT.format(defect=defect, good=good, traps=traps, seventy=elf(code_exits(70)))


def recipe(text='check: %s: linked statically, and entered at vertex_entry, 0x401000', status=0, more=""):
    """A stand-in for `orchestration/release-build.sh --check FILE`: it says
    `text` of the file, on standard output with status 0 and on standard
    error otherwise, does `more`, and ends with `status`."""
    return f"""#!/bin/sh
[ "$#" -eq 2 ] && [ "$1" = --check ] || exit 64
printf '{text}\\n' "$2"{'' if status == 0 else ' >&2'}
{more}
exit {status}
"""
