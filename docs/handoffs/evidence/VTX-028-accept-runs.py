"""The runs of VTX-028's second step, for the guardian's points 4 and 2 on
`dc8835c` (pull request #110, comment 7857861867).

1. seccomp (R11): the program under a seccomp filter, installed in the
   child before it becomes the program, that answers one of the trap's
   three system calls with an action and allows every other call. Standard
   error is a pipe the driver reads, or for the case of `rt_sigprocmask` a
   pipe whose reader has gone. Expected before the run, from the routine's
   bytes (`golden.rs`, R+121 to R+143) and seccomp(2):
   - no filter: exited 70, the whole message;
   - `exit_group` answered with EPERM: the message, then the processor runs
     on into the bytes after the call, the first message, whose first two
     bytes `76 65` are `jbe` +0x65. Both trap entries are reached by `je`
     with ZF set and CF clear, and nothing between changes the flags, so the
     jump is taken, to R+246, past the end of the file but inside the page
     that mmap(2) fills with zeros there; `00 00` is `add [rax], al` with
     RAX -1, so the process is killed by SIGSEGV (139 from a shell);
   - `write` answered with EPERM: exited 70, nothing written;
   - `rt_sigprocmask` answered with EPERM, the reader gone: killed by
     SIGPIPE (141), as without step 1;
   - `write` answered with SECCOMP_RET_KILL_PROCESS or SECCOMP_RET_TRAP:
     killed by SIGSYS (159), nothing written.
2. ttychars (R12): the INTR, QUIT and SUSP characters of a new
   pseudo-terminal, against the bytes of both messages. Expected: ^C, ^\
   and ^Z (3, 28, 26), none of them a byte of either message.
3. fault (R11, added after the first run of 1 showed SIGSEGV at address
   0xffffffffffffffff): the same refused `exit_group`, with the child traced
   (PTRACE_TRACEME), and the registers read at the SIGSEGV stop. Expected:
   RIP at R+246, where R is the routine's first byte (the file's size less
   225, plus 0x400000), RAX 0xffffffffffffffff (-EPERM), ZF set and CF clear.

4. standins (for R13, added for the coordinator's request on `0166590`):
   from each program, three copies that differ from it only in the signal
   set, the file's last eight bytes (R+217 to R+224; the routine is the
   file's last 225 bytes): `-y1`, SIGXFSZ added (R+220, `00` to `01`);
   `-middle`, every signal but SIGHUP, SIGINT, SIGQUIT, SIGTERM, SIGCONT,
   SIGTSTP, SIGTTIN and SIGTTOU (`f8 bf c5 ff ff ff ff ff`); `-all`, every
   signal (option 3, `ff` eight times). It writes nothing unless the last
   eight bytes are today's set, SIGPIPE alone (`00 10 00 00 00 00 00 00`).
5. window (R13): the program traced (PTRACE_TRACEME, PTRACE_SYSCALL) until
   its write to standard error has returned, at the write's
   syscall-exit-stop; a signal sent to it then by this process with kill(2);
   and the program let go (PTRACE_DETACH), so that the signal is pending as
   the write returns, as one sent in the two instructions from R+121 to
   `exit_group`'s call at R+141 would be. Expected before the run, from what
   a blocked signal does (signal(7)):
   - no signal sent: exited 70, for every set;
   - SIGKILL: killed by it, for every set;
   - today's set and Y1's: killed by each signal sent;
   - every signal (option 3): exited 70 for every signal but SIGKILL;
   - the middle mask: killed by SIGHUP, SIGINT, SIGQUIT and SIGTERM; exited
     70 for SIGXCPU, SIGALRM, SIGVTALRM, SIGPROF, SIGIO, SIGUSR1 and SIGUSR2;
   - the whole message written in every case.
   And `seccomp` (1) run on the copies: for every set, the outcomes it gives
   for the program, since the kernel unblocks a SIGSEGV it raises for a fault
   and a SIGSYS it raises for a filter's TRAP before delivering it
   (knowledge, which the run checks).

Run through orchestration/capped with /usr/bin/python3 -I. CPython ignores
SIGPIPE and SIGXFSZ in itself, so each child sets them back to SIG_DFL
before it becomes the program. RLIMIT_CORE is left as it is.

usage: python3 -I accept-runs.py seccomp <label>=<path>...
       python3 -I accept-runs.py fault <label>=<path>...
       python3 -I accept-runs.py ttychars
       python3 -I accept-runs.py standins <folder> <label>=<path>...
       python3 -I accept-runs.py window <label>=<path>...
"""

import ctypes
import hashlib
import os
import signal
import struct
import sys
import termios
import time

PR_SET_NO_NEW_PRIVS = 38
PR_SET_SECCOMP = 22
SECCOMP_MODE_FILTER = 2
AUDIT_ARCH_X86_64 = 0xC000003E
RET_ALLOW = 0x7FFF0000
RET_ERRNO_EPERM = 0x00050000 | 1
RET_KILL_PROCESS = 0x80000000
RET_TRAP = 0x00030000
CALLS = {"rt_sigprocmask": 14, "write": 1, "exit_group": 231}
MESSAGES = (b"vertex: trap: division by zero\n", b"vertex: trap: integer overflow in division\n")
CASES = [
    ("no filter", None, None, False),
    ("exit_group answered EPERM", "exit_group", RET_ERRNO_EPERM, False),
    ("write answered EPERM", "write", RET_ERRNO_EPERM, False),
    ("rt_sigprocmask answered EPERM, reader gone", "rt_sigprocmask", RET_ERRNO_EPERM, True),
    ("write answered KILL_PROCESS", "write", RET_KILL_PROCESS, False),
    ("write answered TRAP", "write", RET_TRAP, False),
]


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
        core = ", core dumped" if os.WCOREDUMP(status) else ""
        return "killed by %s (%d from a shell)%s" % (signal.Signals(os.WTERMSIG(status)).name, 128 + os.WTERMSIG(status), core)
    return "status %d" % status


def drain(fd):
    data = b""
    while True:
        chunk = os.read(fd, 65536)
        if not chunk:
            return data
        data += chunk


def run(path, call, action, reader_gone):
    r, w = os.pipe()
    if reader_gone:
        os.close(r)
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
            if call is not None:
                install(CALLS[call], action)
            os.execv(path, [path])
        finally:
            os._exit(127)
    os.close(w)
    got = b"" if reader_gone else drain(r)
    deadline = time.monotonic() + 5
    while time.monotonic() < deadline:
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            return describe(status), got
        time.sleep(0.005)
    os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    return "timed out", got


def seccomp(programs):
    for label, path in programs:
        for name, call, action, reader_gone in CASES:
            outcome, got = run(path, call, action, reader_gone)
            print("%s\t%s\t%s\t%d %r" % (label, name, outcome, len(got), got))
            sys.stdout.flush()


PTRACE_TRACEME, PTRACE_CONT, PTRACE_GETREGS = 0, 7, 12
LOAD_ADDRESS = 0x400000
RUNTIME_BYTES = 225
REGISTERS = ("r15 r14 r13 r12 rbp rbx r11 r10 r9 r8 rax rcx rdx rsi rdi orig_rax rip cs eflags rsp ss "
             "fs_base gs_base ds es fs gs").split()


def fault(programs):
    libc = ctypes.CDLL(None, use_errno=True)
    libc.ptrace.restype = ctypes.c_long
    libc.ptrace.argtypes = [ctypes.c_long, ctypes.c_int, ctypes.c_void_p, ctypes.c_void_p]
    for label, path in programs:
        r, w = os.pipe()
        pid = os.fork()
        if pid == 0:
            try:
                for number in (signal.SIGPIPE, signal.SIGXFSZ):
                    signal.signal(number, signal.SIG_DFL)
                os.dup2(w, 2)
                os.closerange(3, 1024)
                libc.ptrace(PTRACE_TRACEME, 0, None, None)
                install(CALLS["exit_group"], RET_ERRNO_EPERM)
                os.execv(path, [path])
            finally:
                os._exit(127)
        os.close(w)
        _, status = os.waitpid(pid, 0)  # the stop at execve
        libc.ptrace(PTRACE_CONT, pid, None, None)
        _, status = os.waitpid(pid, 0)
        stop = signal.Signals(os.WSTOPSIG(status)).name if os.WIFSTOPPED(status) else describe(status)
        regs = (ctypes.c_ulong * len(REGISTERS))()
        libc.ptrace(PTRACE_GETREGS, pid, None, ctypes.byref(regs))
        value = dict(zip(REGISTERS, regs))
        start = LOAD_ADDRESS + os.path.getsize(path) - RUNTIME_BYTES
        os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)
        got = drain(r)
        print("%s\tstopped by %s\tRIP 0x%x = R+%d (file offset %d of %d)\tRAX 0x%x\tZF %d CF %d\t%d bytes written" % (
            label, stop, value["rip"], value["rip"] - start, value["rip"] - LOAD_ADDRESS, os.path.getsize(path),
            value["rax"], value["eflags"] >> 6 & 1, value["eflags"] & 1, len(got)))
        sys.stdout.flush()


TODAY_SET = bytes.fromhex("0010000000000000")
SETS = {"y1": bytes.fromhex("0010000100000000"), "middle": bytes.fromhex("f8bfc5ffffffffff"), "all": b"\xff" * 8}


def standins(folder, programs):
    for label, path in programs:
        with open(path, "rb") as f:
            data = f.read()
        if data[-8:] != TODAY_SET:
            sys.exit("%s: the last eight bytes are not today's set" % path)
        for name, value in SETS.items():
            out = os.path.join(folder, "%s-%s" % (label, name))
            with open(out, "wb") as f:
                f.write(data[:-8] + value)
            os.chmod(out, 0o755)
            print("%s-%s\t%s\tset %s\tsha256 %s" % (label, name, out, value.hex(" "), hashlib.sha256(data[:-8] + value).hexdigest()))


PTRACE_DETACH, PTRACE_SYSCALL, PTRACE_SETOPTIONS = 17, 24, 0x4200
PTRACE_O_TRACESYSGOOD = 1
WINDOW_SIGNALS = (None, "SIGTERM", "SIGINT", "SIGQUIT", "SIGHUP", "SIGXCPU", "SIGALRM", "SIGVTALRM", "SIGPROF",
                  "SIGIO", "SIGUSR1", "SIGUSR2", "SIGKILL")


def window_run(libc, path, name):
    r, w = os.pipe()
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
            libc.ptrace(PTRACE_TRACEME, 0, None, None)
            os.execv(path, [path])
        finally:
            os._exit(127)
    os.close(w)
    os.waitpid(pid, 0)  # the stop at execve
    libc.ptrace(PTRACE_SETOPTIONS, pid, None, PTRACE_O_TRACESYSGOOD)
    entering = True
    while True:
        libc.ptrace(PTRACE_SYSCALL, pid, None, None)
        _, status = os.waitpid(pid, 0)
        if not os.WIFSTOPPED(status):
            return "ended before the write returned: " + describe(status), drain(r)
        if os.WSTOPSIG(status) != signal.SIGTRAP | 0x80:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
            return "stopped by %s before the write returned" % signal.Signals(os.WSTOPSIG(status)).name, drain(r)
        regs = (ctypes.c_ulong * len(REGISTERS))()
        libc.ptrace(PTRACE_GETREGS, pid, None, ctypes.byref(regs))
        if not entering and dict(zip(REGISTERS, regs))["orig_rax"] == CALLS["write"]:
            break
        entering = not entering
    if name is not None:
        os.kill(pid, getattr(signal, name))
    libc.ptrace(PTRACE_DETACH, pid, None, None)
    _, status = os.waitpid(pid, 0)
    return describe(status), drain(r)


def window(programs):
    libc = ctypes.CDLL(None, use_errno=True)
    libc.ptrace.restype = ctypes.c_long
    libc.ptrace.argtypes = [ctypes.c_long, ctypes.c_int, ctypes.c_void_p, ctypes.c_void_p]
    for label, path in programs:
        for name in WINDOW_SIGNALS:
            outcome, got = window_run(libc, path, name)
            whole = got in MESSAGES
            print("%s\t%s\t%s\t%d bytes, %s" % (label, name or "no signal", outcome, len(got),
                                                 "the whole message" if whole else "not the whole message"))
            sys.stdout.flush()


def ttychars():
    master, slave = os.openpty()
    chars = termios.tcgetattr(slave)[6]
    for name in ("VINTR", "VQUIT", "VSUSP"):
        value = chars[getattr(termios, name)]
        byte = value[0] if isinstance(value, bytes) else value
        found = [m.decode().strip() for m in MESSAGES if byte in m]
        print("%s\t%d (0x%02x)\tin a message: %s" % (name, byte, byte, found or "no"))
    os.close(master)
    os.close(slave)


def main():
    if sys.argv[1] == "seccomp":
        seccomp([a.split("=", 1) for a in sys.argv[2:]])
    elif sys.argv[1] == "fault":
        fault([a.split("=", 1) for a in sys.argv[2:]])
    elif sys.argv[1] == "ttychars":
        ttychars()
    elif sys.argv[1] == "standins":
        standins(sys.argv[2], [a.split("=", 1) for a in sys.argv[3:]])
    elif sys.argv[1] == "window":
        window([a.split("=", 1) for a in sys.argv[2:]])
    else:
        sys.exit("unknown experiment")


main()
