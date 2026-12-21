"""The runs of VTX-028's third step, the code: a second computation of the
trap routine's signal set, and R14, the spoofed success of R111-4.

1. set: the set that section 5.2's step 1 names, computed here from the
   signal numbers CPython takes from the host's C library (signal.SIGPIPE,
   signal.SIGXFSZ), signal n at bit n - 1, eight bytes little-endian, and
   compared with the last eight bytes of each program `vertex build` made,
   which are the set at R+217 (the routine is the file's last 225 bytes).
   Expected before the run: 00 10 00 01 00 00 00 00 for both traps.
   With `--old`, each program is also given with `old:<path>`, the output of
   the compiler before the change, and the bytes at which the two differ are
   listed. Expected: one, R+220, 00 to 01.
2. spoofed (R14, for R111-4): the program under a seccomp filter that
   answers `rt_sigprocmask` with SECCOMP_RET_ERRNO and data 0, which makes
   the call return 0 without being executed (seccomp(2): the data is "passed
   to user space as the errno value without executing the system call"), so
   the program sees success and blocks nothing. Standard error is a pipe
   whose reader has gone, or a regular file under a limit on file size of 0.
   The filter is installed in the child after PR_SET_NO_NEW_PRIVS, just
   before execve, and allows every other call. Expected before the run:
   - no filter: exited 70 both ways, nothing written;
   - rt_sigprocmask answered 0: killed by SIGPIPE (141 from a shell) with the
     reader gone, and by SIGXFSZ (153) under the limit, nothing written: as
     without step 1, which is what Y1's last sentence ("keeps one of the
     trap's calls from being executed") leaves unspecified;
   - rt_sigprocmask answered EPERM: the same, as R11 found for the pipe.

Run through orchestration/capped with /usr/bin/python3 -I. CPython ignores
SIGPIPE and SIGXFSZ in itself, so each child sets them back to SIG_DFL and
empties its mask before it becomes the program.

usage: python3 -I code-runs.py set [--old] <label>=<path>[,old:<path>]...
       python3 -I code-runs.py spoofed <folder> <label>=<path>...
"""

import ctypes
import os
import resource
import signal
import struct
import sys
import time

RUNTIME_BYTES = 225
SET_OFFSET = 217
PR_SET_NO_NEW_PRIVS = 38
PR_SET_SECCOMP = 22
SECCOMP_MODE_FILTER = 2
AUDIT_ARCH_X86_64 = 0xC000003E
RET_ALLOW = 0x7FFF0000
RET_ERRNO = 0x00050000
EPERM = 1
RET_KILL_PROCESS = 0x80000000
RT_SIGPROCMASK = 14


def expected_set():
    value = 0
    for number in (signal.SIGPIPE, signal.SIGXFSZ):
        value |= 1 << (number - 1)
    return value.to_bytes(8, "little")


def show(data):
    return " ".join("%02x" % byte for byte in data)


def check_set(arguments):
    compare = arguments and arguments[0] == "--old"
    if compare:
        arguments = arguments[1:]
    wanted = expected_set()
    print("signal.SIGPIPE %d, signal.SIGXFSZ %d: the set %s" % (signal.SIGPIPE, signal.SIGXFSZ, show(wanted)))
    failed = False
    for argument in arguments:
        label, paths = argument.split("=", 1)
        path, _, old = paths.partition(",old:")
        with open(path, "rb") as f:
            data = f.read()
        start = len(data) - RUNTIME_BYTES
        found = data[start + SET_OFFSET:start + SET_OFFSET + 8]
        same = found == wanted and start + SET_OFFSET + 8 == len(data)
        failed |= not same
        print("%s\t%d bytes, R at file offset %d\tR+217: %s\t%s" % (
            label, len(data), start, show(found), "as computed" if same else "NOT as computed"))
        if compare:
            with open(old, "rb") as f:
                before = f.read()
            if len(before) != len(data):
                print("%s\tthe old output is %d bytes, not %d" % (label, len(before), len(data)))
                failed = True
                continue
            differ = [i for i in range(len(data)) if data[i] != before[i]]
            print("%s\tdiffers from the old output at %s" % (label, ", ".join(
                "file offset %d (R+%d): %02x to %02x" % (i, i - start, before[i], data[i]) for i in differ) or "no byte"))
    return 1 if failed else 0


class Program(ctypes.Structure):
    _fields_ = [("len", ctypes.c_ushort), ("filter", ctypes.c_char_p)]


def filter_for(number, action):
    """Allows every call but `number`, which gets `action`; kills on another
    architecture."""
    code = [
        (0x20, 0, 0, 4),  # ld [arch]
        (0x15, 1, 0, AUDIT_ARCH_X86_64),  # jeq
        (0x06, 0, 0, RET_KILL_PROCESS),
        (0x20, 0, 0, 0),  # ld [nr]
        (0x15, 0, 1, number),  # jeq
        (0x06, 0, 0, action),
        (0x06, 0, 0, RET_ALLOW),
    ]
    return b"".join(struct.pack("<HBBI", *op) for op in code), len(code)


def install(number, action):
    libc = ctypes.CDLL(None, use_errno=True)
    data, count = filter_for(number, action)
    program = Program(count, data)
    if libc.prctl(PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "PR_SET_NO_NEW_PRIVS")
    if libc.prctl(PR_SET_SECCOMP, SECCOMP_MODE_FILTER, ctypes.byref(program), 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "PR_SET_SECCOMP")


def describe(status):
    if os.WIFEXITED(status):
        return "exited %d" % os.WEXITSTATUS(status)
    if os.WIFSIGNALED(status):
        return "killed by %s (%d from a shell)" % (signal.Signals(os.WTERMSIG(status)).name, 128 + os.WTERMSIG(status))
    return "status %d" % status


def run(path, action, standard_error, err):
    """Runs `path` with standard error a pipe whose reader has gone
    (`standard_error` "pipe") or the regular file `err` under a limit of 0
    ("file"), with `action` for `rt_sigprocmask`, or no filter."""
    if standard_error == "pipe":
        r, w = os.pipe()
        os.close(r)
    else:
        w = os.open(err, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    pid = os.fork()
    if pid == 0:
        try:
            for number in (signal.SIGPIPE, signal.SIGXFSZ):
                signal.signal(number, signal.SIG_DFL)
            signal.pthread_sigmask(signal.SIG_SETMASK, set())
            null = os.open("/dev/null", os.O_RDWR)
            os.dup2(null, 0)
            os.dup2(null, 1)
            os.dup2(w, 2)
            os.closerange(3, 1024)
            if standard_error == "file":
                _, hard = resource.getrlimit(resource.RLIMIT_FSIZE)
                resource.setrlimit(resource.RLIMIT_FSIZE, (0, hard))
            if action is not None:
                install(RT_SIGPROCMASK, action)
            os.execv(path, [path])
        finally:
            os._exit(127)
    os.close(w)
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            written = os.path.getsize(err) if standard_error == "file" else None
            return describe(status), written
        time.sleep(0.005)
    os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    return "timed out", None


def spoofed(folder, programs):
    cases = [
        ("no filter", None),
        ("rt_sigprocmask answered 0 (SECCOMP_RET_ERRNO, data 0)", RET_ERRNO | 0),
        ("rt_sigprocmask answered EPERM", RET_ERRNO | EPERM),
    ]
    for label, path in programs:
        for name, action in cases:
            for standard_error in ("pipe", "file"):
                err = os.path.join(folder, "err-%s" % label)
                outcome, written = run(path, action, standard_error, err)
                where = "a pipe, reader gone" if standard_error == "pipe" else "a file, limit 0"
                size = "" if written is None else ", the file %d bytes" % written
                print("%s\t%s\t%s\t%s%s" % (label, name, where, outcome, size))
                sys.stdout.flush()
    return 0


def main():
    if sys.argv[1] == "set":
        return check_set(sys.argv[2:])
    if sys.argv[1] == "spoofed":
        return spoofed(sys.argv[2], [a.split("=", 1) for a in sys.argv[3:]])
    sys.exit("unknown experiment")


sys.exit(main())
