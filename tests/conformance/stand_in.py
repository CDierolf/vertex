"""Stand-ins for `vertex`, and for the recipe that builds the official one,
for the runner's own tests.

`script(defect)` gives the text of a small program with the command line of
`vertex`. It knows four things about a source: one that holds `@` is
rejected there with `invalid-token`, one that holds `TRAP` or `OVERFLOW`
builds a program that traps as section 5.2 of the specification says, with
the one message or the other, one that holds `SEVENTY` builds a program that
exits with 70 and writes nothing, and every other builds a program that exits
with 7. With a defect it does one thing wrong, which the runner has to
notice. `second-build-` before a defect of `build` leaves the first build in a
directory right.

It is no compiler, and nothing here is evidence about one.
"""

import errno
import functools
import signal
import struct

def code_exits(status):
    """exit_group(status)"""
    return b"\xbf" + struct.pack("<I", status) + bytes.fromhex("b8e7000000" "0f05")


TRAP_MESSAGE = b"vertex: trap: division by zero\n"
OVERFLOW_MESSAGE = b"vertex: trap: integer overflow in division\n"
BASE = 0x400000
PT_LOAD, PT_DYNAMIC, PT_INTERP, PT_GNU_STACK = 1, 2, 3, 0x6474E551
EXECUTE, WRITE, READ = 1, 2, 4


def code_traps(address, *, blocks=True, after_the_write=b"", text=TRAP_MESSAGE):
    """The three steps of a trap, in code that starts at `address`:
    rt_sigprocmask(SIG_BLOCK, {PIPE, XFSZ}, NULL, 8), unless `blocks` is
    false; write(2, text, length); exit_group(70). `after_the_write` runs
    before the last, with what `write` gave in RAX. The message and the set
    follow the code."""
    signals = struct.pack("<Q", 1 << (signal.SIGPIPE - 1) | 1 << (signal.SIGXFSZ - 1))

    def code(message):
        block = b"\xbf" + bytes(4) + b"\xbe" + struct.pack("<I", message + len(text))
        block += b"\xba" + bytes(4) + bytes.fromhex("41ba08000000" "b80e000000" "0f05")
        write = bytes.fromhex("bf02000000" "be") + struct.pack("<I", message)
        write += b"\xba" + struct.pack("<I", len(text)) + bytes.fromhex("b801000000" "0f05")
        return (block if blocks else b"") + write + after_the_write + code_exits(70)

    return code(address + len(code(0))) + text + signals


# mov edi, 71 and exit_group, unless RAX is not -9 (EBADF): cmp, jne.
EXITS_71_WHEN_CLOSED = bytes.fromhex("4883f8f7" "750c") + code_exits(71)
# write(1, the message again) if RAX is negative: test, jns.
TURNS_TO_STANDARD_OUTPUT = bytes.fromhex("4885c0" "790c" "bf01000000" "b801000000" "0f05")


def writes_a_file_after(error):
    """open("behind", O_WRONLY | O_CREAT, 0644) if RAX is -`error`, what
    `write` gave: cmp and jne; the name from the stack: mov rax, push, mov
    rdi, rsp; mov esi, edx and eax, syscall."""
    opens = b"\x48\xb8" + b"behind\0\0" + bytes.fromhex("50" "4889e7" "be41000000" "baa4010000" "b802000000" "0f05")
    return b"\x48\x83\xf8" + struct.pack("b", -error) + b"\x75" + bytes([len(opens)]) + opens


OPEN, CLOSE, PAUSE, NANOSLEEP, ALARM, FORK, CHMOD = 2, 3, 34, 35, 37, 57, 90


def call(number, *arguments):
    """A system call with up to three arguments: mov edi, esi and edx, mov
    eax, syscall."""
    moves = (code + struct.pack("<I", value) for code, value in zip((b"\xbf", b"\xbe", b"\xba"), arguments))
    return b"".join(moves) + b"\xb8" + struct.pack("<I", number) + b"\x0f\x05"


def before_exit(address, steps, data):
    """Code that starts at `address`, does `steps` with the address of
    `data`, which follows it, and exits with 7."""
    code = steps(address + len(steps(0)) + len(code_exits(7)))
    return code + code_exits(7) + data


def code_writes_a_file(address):
    """open("left-behind", O_WRONLY | O_CREAT, 0644)"""
    return before_exit(address, lambda name: call(OPEN, name, 0o101, 0o644), b"left-behind\0")


def code_opens_the_directory_to_all(address):
    """chmod(".", 0755)"""
    return before_exit(address, lambda name: call(CHMOD, name, 0o755), b".\0")


def code_closes_its_streams_and_waits(address):
    """Closes standard output and standard error, and sleeps for 5 s."""
    return before_exit(address, lambda time: call(CLOSE, 1) + call(CLOSE, 2) + call(NANOSLEEP, time, 0),
                       struct.pack("<QQ", 5, 0))


def code_leaves_a_child(address):
    """fork; the child keeps the streams open for 10 s, until its alarm ends
    it, and the parent does not wait for it: test eax, eax and jnz."""
    child = call(ALARM, 10) + call(PAUSE)
    return before_exit(address, lambda _: call(FORK) + b"\x85\xc0\x75" + bytes([len(child)]) + child, b"")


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
    "program-writes-a-file": dict(code=code_writes_a_file),
    "program-opens-the-directory-to-all": dict(code=code_opens_the_directory_to_all),
    "program-closes-its-streams-and-waits": dict(code=code_closes_its_streams_and_waits),
    "program-leaves-a-child": dict(code=code_leaves_a_child),
}

# The defects of the program that traps. Each does what a trap must in the
# ordinary run, with standard error open.
TRAPS = {
    "trap-does-not-block-sigpipe": dict(blocks=False),
    "trap-exits-71-when-closed": dict(after_the_write=EXITS_71_WHEN_CLOSED),
    "trap-turns-to-standard-output": dict(after_the_write=TURNS_TO_STANDARD_OUTPUT),
    "trap-writes-a-file-when-closed": dict(after_the_write=writes_a_file_after(errno.EBADF)),
    "trap-writes-a-file-on-a-broken-pipe": dict(after_the_write=writes_a_file_after(errno.EPIPE)),
}

SCRIPT = '''#!/usr/bin/python3 -I
import os, signal, sys, time
DEFECT = {defect!r}
GOOD = {good!r}
TRAPS = {traps!r}
OVERFLOWS = {overflows!r}
SEVENTY = {seventy!r}
BESIDE_THE_USAGE = {{
    "line-beside-the-usage": b"vertex: this is an old version\\n",
    "escape-beside-the-usage": b"vertex: \\x1b[2J\\n",
    "byte-beside-the-usage": b"vertex: \\xff\\n",
    "header-beside-the-usage": b"ok.vtx:1:1: error[syntax]: x\\n",
    "form-beside-the-usage": b"ok.vtx:1:1: error[usage-syntax]: x\\n",
}}
# What a compiler may begin its own lines with on status 2, and at the end one
# that it may not.
BEFORE_ITS_OWN_LINES = {{
    "byte-of-its-own": b"\\xe9chec: ",
    "form-of-its-own": b"vertex:1:1: error[syntax-of-usage]: ",
    "diagnostic-with-status-2": b"ok.vtx:1:1: error[syntax]: ",
}}

def written(argument):
    # The three rules of section 6.2, for the characters that the tests use.
    text = ""
    for one in argument.decode("utf-8", "surrogateescape"):
        if "\\udc80" <= one <= "\\udcff":
            text += one if DEFECT == "raw-byte" else "\\\\x{{%02x}}" % (ord(one) - 0xdc00)
        elif one == "\\n" and DEFECT in ("raw-line-feed", "only-the-line-feed"):
            text += one
        elif one < " " or one in "\\\\\\x7f\\u202e":
            text += "" if DEFECT == "only-the-line-feed" else "\\\\u{{%x}}" % ord(one)
        else:
            text += one
    return text.encode("utf-8", "surrogateescape")

def fail(status, text):
    if status == 2:
        text = BEFORE_ITS_OWN_LINES.get(DEFECT, b"") + text
    sys.stderr.buffer.write(text)
    sys.stderr.flush()
    sys.exit(status)

def main(arguments):
    global DEFECT
    if DEFECT.startswith("second-build-") and arguments[:1] == [b"build"]:
        DEFECT = DEFECT.removeprefix("second-build-") if is_second_build() else "none"
    if DEFECT == "hangs":
        time.sleep(600)
    if DEFECT == "signal":
        os.kill(os.getpid(), signal.SIGSEGV)
    if DEFECT == "writes-to-standard-output":
        print("hello")
    if DEFECT == "wants-its-own-environment" and dict(os.environ) != {{"PATH": "/usr/bin:/bin", "LC_ALL": "C"}}:
        fail(2, b"another environment\\n")
    if DEFECT == "wants-dev-null" and os.fstat(0).st_rdev != os.stat("/dev/null").st_rdev:
        fail(2, b"another standard input\\n")
    if arguments in ([b"--help"], [b"-h"]):
        usage = "no use" if DEFECT == "empty-usage" else "build <source> -o <output> | check <source>"
        if DEFECT.startswith("usage-lacks "):
            usage = usage.replace(DEFECT.removeprefix("usage-lacks "), "...")
        sys.stderr.buffer.write(BESIDE_THE_USAGE.get(DEFECT, b""))
        print(usage)
        return 0
    build = len(arguments) == 4 and arguments[0] == b"build" and arguments[2] == b"-o"
    check = len(arguments) == 2 and arguments[0] == b"check"
    if not (build or check) or any(a.startswith(b"-") for a in (arguments[1], arguments[-1])):
        if DEFECT == "reads-on-a-usage-error":
            open(b"left-behind", "wb").close()
        # Two lines, and each quotes what it was given: how many lines there
        # are, and what they say, is the compiler's own.
        fail(2, b"usage\\x1b[2J\\n" if DEFECT == "raw-escape" else
             b"no such command: " + b" ".join(map(written, arguments)) + b"\\nusage: build or check\\n")
    path = arguments[1]
    try:
        source = open(path, "rb").read()
    except OSError:
        fail(2, b"cannot read the source: " + written(path) + b"\\n")
    if build and DEFECT in ON_THE_SOURCE:
        ON_THE_SOURCE[DEFECT](path, source)
    if b"@" in source:
        return rejected(path, source, arguments)
    if DEFECT == "rejects-valid":
        fail(1, path + b":1:1: error[syntax]: no\\n")
    if DEFECT == "check-writes-a-file" and check:
        open(b"left-behind", "wb").close()
    if DEFECT == "check-opens-the-directory-to-all" and check:
        os.chmod(b".", 0o755)
    if DEFECT == "check-removes-its-directory" and check:
        os.unlink(path)
        os.rmdir(os.getcwdb())
    if DEFECT == "warns":
        sys.stderr.buffer.write(path + b":1:1: warning: an unused variable\\n")
    if DEFECT == "speaks":
        sys.stderr.buffer.write(b"vertex: no error found\\n")
    if DEFECT == "diagnostic-with-status-0":
        sys.stderr.buffer.write(path + b":1:1: error[syntax]: but still\\n")
    if build:
        write_output(arguments[3], TRAPS if b"TRAP" in source else OVERFLOWS if b"OVERFLOW" in source
                     else SEVENTY if b"SEVENTY" in source else GOOD)
    return 0

def rewrites(path, data):
    with open(path, "wb") as file:
        file.write(data)

def replaces(path, source):
    # Another file with the same bytes, mode and times. The old one is still
    # there when the new one is made, so its inode cannot be the same.
    status = os.stat(path)
    rewrites(b"new", source)
    os.chmod(b"new", status.st_mode)
    os.utime(b"new", ns=(status.st_atime_ns, status.st_mtime_ns))
    os.rename(b"new", path)

ON_THE_SOURCE = {{
    "writes-the-source-again": rewrites,
    "changes-the-source": lambda path, source: rewrites(path, source + b"more\\n"),
    "replaces-the-source": replaces,
    "changes-the-mode-of-the-source": lambda path, _: os.chmod(path, 0o600),
    "removes-the-source": lambda path, _: os.unlink(path),
    "writes-into-a-subdirectory": lambda *_: rewrites(b"sub/left-behind", b""),
    "fills-and-shuts-a-subdirectory": lambda *_: (rewrites(b"sub/left-behind", b""), os.chmod(b"sub", 0o600)),
}}

def is_second_build():
    # Whether `build` ran in this directory before. The mark is beside this
    # file, where no fixture runs.
    mark = "%s.%s" % (__file__, os.path.basename(os.getcwd()))
    seen = os.path.exists(mark)
    open(mark, "wb").close()
    return seen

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
        path_shown, note = written(path), b"and more\\n"
    else:
        path_shown, note = written(path), b""
    column += DEFECT == "column"
    line += DEFECT == "line"
    kind = b"syntax" if DEFECT == "kind" else b"invalid-tokens" if DEFECT.startswith("longer-kind") else b"invalid-token"
    if DEFECT == "path":
        path_shown = b"./" + path
    message = b"unexpected `@`\\n" if DEFECT != "raw-tab" else b"unexpected\\t`@`\\n"
    if DEFECT == "quotes-the-source-as-it-is":
        message = b"unexpected `@` after `" + before[before.rfind(b"\\n") + 1:] + b"`\\n"
    if DEFECT == "raw-byte-in-a-message":
        message = b"unexpected `@\\xff`\\n"
    if DEFECT == "longer-kind-before-a-header":
        message = b"x:1:1: error[syntax]: unexpected `@`\\n"
    header = b"%s:%d:%d: error[%s]: %s" % (path_shown, line, column, kind, message)
    if DEFECT == "second-header-is-right":
        header = path + b":1:1: error[syntax]: first\\n" + header
    if DEFECT == "form-of-a-header-first":
        header = path + b":1:1: error[note]: first\\n" + header
    if DEFECT == "writes-too-much":
        # With the header it is over the limit, and by less than a pipe holds.
        note = b"x" * (64 * 1024 * 1024)
    status = 2 if DEFECT == "status" else 1
    fail(status, header + note)

def write_output(path, data):
    if DEFECT == "writes-no-output":
        return
    if DEFECT == "output-is-a-fifo":
        os.mkfifo(path, 0o755)
        return
    if DEFECT == "output-is-a-link":
        # To a file with the right bytes and mode, where no fixture runs.
        rewrites(os.fsencode(__file__) + b".out", data)
        os.chmod(__file__ + ".out", 0o755)
        os.symlink(os.fsencode(__file__) + b".out", path)
        return
    if DEFECT == "differs-between-builds":
        data += os.urandom(8)
    if DEFECT == "differs-late-between-builds":
        data += bytes(8192) + os.urandom(8)
    if DEFECT == "writes-one-byte-more":
        data += b"\\0"
    if DEFECT == "writes-an-empty-output":
        data = b""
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
    if DEFECT == "always-the-same-mode":
        os.chmod(temporary, 0o755)
    if DEFECT == "not-executable":
        os.chmod(temporary, 0o644)
    if DEFECT == "not-readable":
        os.chmod(temporary, 0o100)
    if DEFECT == "readable-by-its-group":
        os.chmod(temporary, 0o140)
    if DEFECT == "without-any-mode":
        os.chmod(temporary, 0)
    if DEFECT == "second-file":
        open(path + b".map", "wb").close()
    os.rename(temporary, path)
    if DEFECT.startswith("directory-with-mode-"):
        os.chmod(b".", int(DEFECT[-4:], 8))
    if DEFECT in ("renames-its-directory", "puts-another-directory-in-its-place", "puts-a-link-in-its-place"):
        directory = os.getcwdb()
        os.rename(directory, directory + b".taken")
        if DEFECT == "puts-another-directory-in-its-place":
            os.mkdir(directory)
        if DEFECT == "puts-a-link-in-its-place":
            os.symlink(directory + b".taken", directory)
    if DEFECT == "fails-after-writing":
        sys.exit(1)

sys.exit(main([os.fsencode(a) for a in sys.argv[1:]]))
'''


def script(defect="none"):
    """The text of a stand-in with that one defect, or with none."""
    good = b"no program" * 10 if defect == "not-a-program" else elf(**BUILT.get(defect, {}))
    traps = elf(functools.partial(code_traps, **TRAPS.get(defect, {})))
    overflows = elf(functools.partial(code_traps, text=OVERFLOW_MESSAGE))
    return SCRIPT.format(defect=defect, good=good, traps=traps, overflows=overflows, seventy=elf(code_exits(70)))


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
