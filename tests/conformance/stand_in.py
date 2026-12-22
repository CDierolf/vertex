"""Stand-ins for `vertex`, for the runner's own tests.

`script(defect)` gives the text of a small program with the command line of
`vertex`. It knows three things about a source: one that holds `@` is
rejected there with `invalid-token`, one that holds `TRAP` builds a program
that writes a trap's message and exits with 70, and every other builds a
program that exits with 7. With a defect it does one thing wrong, which the
runner has to notice.

It is no compiler, and nothing here is evidence about one.
"""

import struct

CODE_RETURNS_7 = bytes.fromhex("bf07000000" "b8e7000000" "0f05")
TRAP_MESSAGE = b"vertex: trap: division by zero\n"
BASE = 0x400000
PT_LOAD, PT_DYNAMIC, PT_INTERP, PT_GNU_STACK = 1, 2, 3, 0x6474E551
EXECUTE, WRITE, READ = 1, 2, 4


def code_traps(address):
    """write(2, message, length), then exit_group(70); the message follows
    the code, which starts at `address`."""
    code = bytes.fromhex("bf02000000" "be") + struct.pack("<I", address + 34)
    code += b"\xba" + struct.pack("<I", len(TRAP_MESSAGE)) + bytes.fromhex("b801000000" "0f05")
    code += bytes.fromhex("bf46000000" "b8e7000000" "0f05")
    assert len(code) == 34
    return code + TRAP_MESSAGE


def elf(code=None, *, traps=False, extra=(), load_flags=READ | EXECUTE, stack_flags=READ | WRITE,
        machine=62, kind=2, entry=None, file_size=None, stack=True):
    """A small ELF file with one loadable segment that holds the headers and
    the code. `extra` adds program headers of the given types."""
    types = [PT_LOAD] + ([PT_GNU_STACK] if stack else []) + list(extra)
    start = 64 + 56 * len(types)
    code = code or (code_traps(BASE + start) if traps else CODE_RETURNS_7)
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
    "program-status": dict(code=bytes.fromhex("bf08000000" "b8e7000000" "0f05")),
    "program-signal": dict(code=bytes.fromhex("0f0b")),
    "program-hangs": dict(code=bytes.fromhex("ebfe")),
}

SCRIPT = '''#!/usr/bin/python3 -I
import os, signal, sys, time
DEFECT = {defect!r}
GOOD = {good!r}
TRAPS = {traps!r}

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
        write_output(arguments[3], TRAPS if b"TRAP" in source else GOOD)
    return 0

def rejected(path, source, arguments):
    before = source[:source.index(b"@")]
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
    return SCRIPT.format(defect=defect, good=good, traps=elf(traps=True))
