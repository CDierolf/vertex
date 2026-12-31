"""The observation matrix of ADR-0014: a trapping program run with its
standard error in each state, under a limit on file size or none, with
SIGXFSZ at its default, ignored by the parent, or blocked by the parent.

Run through orchestration/capped with /usr/bin/python3 -I. CPython ignores
SIGPIPE and SIGXFSZ in itself, and an ignored disposition survives execve,
so every child resets both to SIG_DFL before it sets the case's own state;
the "probe" rows exec grep instead of the program to show the state the
program starts in.

usage: python3 -I matrix.py <work directory> <label>=<program>...
Prints one tab-separated row for each run.
"""

import os
import resource
import signal
import sys
import time

MESSAGE = b"vertex: trap: division by zero\n"  # 31 bytes
TIME_LIMIT = 5.0

# (kind, how the file is opened, bytes already in it, limit in bytes)
FILE_CASES = [
    ("file", "trunc", 0, None),
    ("file", "trunc", 0, 0),
    ("file", "trunc", 0, 10),  # the write starts below the limit and crosses it
    ("file", "trunc", 0, 30),
    ("file", "trunc", 0, 31),
    ("file", "append", 20, 20),  # starts at the limit
    ("file", "append", 20, 25),  # starts below, crosses
    ("file", "append", 40, 20),  # starts past the limit
    ("file", "offset0", 100, 20),  # a file larger than the limit, written at offset 0
]
OTHER_CASES = [
    (kind, None, 0, limit)
    for kind in ("devnull", "devfull", "pipe", "pty", "closed", "brokenpipe", "brokensocket")
    for limit in (None, 0)
]
STATES = ("default", "ignored", "blocked")


def reset_and_set(state):
    signal.signal(signal.SIGPIPE, signal.SIG_DFL)
    signal.signal(signal.SIGXFSZ, signal.SIG_DFL)
    signal.pthread_sigmask(signal.SIG_SETMASK, set())
    if state == "ignored":
        signal.signal(signal.SIGXFSZ, signal.SIG_IGN)
    elif state == "blocked":
        signal.pthread_sigmask(signal.SIG_BLOCK, {signal.SIGXFSZ})


def describe(status):
    if os.WIFEXITED(status):
        code = os.WEXITSTATUS(status)
        return "exited %d" % code, str(code)
    if os.WIFSIGNALED(status):
        number = os.WTERMSIG(status)
        return "killed by %s" % signal.Signals(number).name, str(128 + number)
    if os.WIFSTOPPED(status):
        number = os.WSTOPSIG(status)
        return "stopped by %s" % signal.Signals(number).name, "-"
    return "status %d" % status, "?"


def wait(pid):
    deadline = time.monotonic() + TIME_LIMIT
    while True:
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            return status
        if time.monotonic() > deadline:
            os.kill(pid, signal.SIGKILL)
            os.waitpid(pid, 0)
            return None
        time.sleep(0.005)


def read_all(fd):
    os.set_blocking(fd, False)
    data = b""
    while True:
        try:
            chunk = os.read(fd, 4096)
        except (BlockingIOError, OSError):
            break
        if not chunk:
            break
        data += chunk
    return data


def stderr_for(kind, mode, prefill, path):
    """Returns (descriptor for the child or None, descriptor this side reads or None)."""
    if kind == "file":
        with open(path, "wb") as f:
            f.write(b"x" * prefill)
        flags = os.O_WRONLY | {"trunc": os.O_TRUNC, "append": os.O_APPEND, "offset0": 0}[mode]
        return os.open(path, flags), None
    if kind == "devnull":
        return os.open("/dev/null", os.O_WRONLY), None
    if kind == "devfull":
        return os.open("/dev/full", os.O_WRONLY), None
    if kind == "pipe":
        r, w = os.pipe()
        return w, r
    if kind == "brokenpipe":
        r, w = os.pipe()
        os.close(r)
        return w, None
    if kind == "brokensocket":
        import socket

        a, b = socket.socketpair()
        b.close()
        return a.detach(), None
    if kind == "pty":
        master, slave = os.openpty()
        return slave, master
    if kind == "closed":
        return None, None
    raise ValueError(kind)


def run(argv, kind, mode, prefill, limit, state, path):
    child_fd, read_fd = stderr_for(kind, mode, prefill, path)
    pid = os.fork()
    if pid == 0:
        try:
            reset_and_set(state)
            if limit is not None:
                _, hard = resource.getrlimit(resource.RLIMIT_FSIZE)
                resource.setrlimit(resource.RLIMIT_FSIZE, (limit, hard))
            null = os.open("/dev/null", os.O_RDWR)
            os.dup2(null, 0)
            if argv[0] != "/usr/bin/grep":
                os.dup2(null, 1)
            if child_fd is None:
                os.close(2)
            else:
                os.dup2(child_fd, 2)
            os.closerange(3, 1024)
            os.execv(argv[0], argv)
        finally:
            os._exit(127)
    if child_fd is not None:
        os.close(child_fd)
    status = wait(pid)
    got = b""
    if read_fd is not None:
        got = read_all(read_fd)
        os.close(read_fd)
    size = "-"
    if kind == "file":
        data = open(path, "rb").read()
        size = str(len(data))
        region = data[prefill:] if mode == "append" else data
        # The bytes of the message the file holds where the write went: the
        # longest common prefix, since a short write keeps the file's old
        # bytes after it when the file is not truncated.
        common = 0
        while common < min(len(region), len(MESSAGE)) and region[common] == MESSAGE[common]:
            common += 1
        got = region[:common]
    if status is None:
        return "timed out", "-", size, got
    what, shell = describe(status)
    return what, shell, size, got


def label_case(kind, mode, prefill, limit):
    where = kind if kind != "file" else "file %s, %d bytes before" % (mode, prefill)
    return where, "none" if limit is None else "%d bytes" % limit


def main():
    work = sys.argv[1]
    programs = [a.split("=", 1) for a in sys.argv[2:]]
    print("\t".join(["program", "stderr", "limit", "SIGXFSZ", "outcome", "shell status", "file size after", "bytes written"]))
    # The state each run starts in, shown by grep run the same way.
    for state in STATES:
        probe = ["/usr/bin/grep", "-E", "^(SigBlk|SigIgn)|Max file size", "/proc/self/status", "/proc/self/limits"]
        r, w = os.pipe()
        pid = os.fork()
        if pid == 0:
            reset_and_set(state)
            resource.setrlimit(resource.RLIMIT_FSIZE, (0, resource.getrlimit(resource.RLIMIT_FSIZE)[1]))
            os.dup2(w, 1)
            os.execv(probe[0], probe)
        os.close(w)
        os.waitpid(pid, 0)
        text = read_all(r).decode().strip().replace("\n", " | ")
        print("probe\t-\t0 bytes\t%s\t%s\t-\t-\t-" % (state, text))
    n = 0
    for label, program in programs:
        for kind, mode, prefill, limit in FILE_CASES + OTHER_CASES:
            for state in STATES:
                n += 1
                path = os.path.join(work, "case-%03d.err" % n)
                what, shell, size, got = run([program], kind, mode, prefill, limit, state, path)
                where, lim = label_case(kind, mode, prefill, limit)
                print("\t".join([label, where, lim, state, what, shell, size, "%d %r" % (len(got), got)]))
                sys.stdout.flush()


main()
