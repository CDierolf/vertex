"""The rest of the class of ADR-0014: the signals other than SIGPIPE and
SIGXFSZ that a write to descriptor 2 can raise in the writing process, and
what a mask that holds every signal costs.

1. tostop: standard error the controlling terminal (a pseudo-terminal),
   with the program in a background process group, TOSTOP set or not.
2. fasync: standard error a pipe whose read end has O_ASYNC set and is owned
   (F_SETOWN) by the program's own process, with F_SETSIG 0 (SIGIO) or
   another signal. The owner and the flag are set by the process before it
   becomes the program; the read end stays open in this driver.
3. stalled: standard error a pipe that is full and that nobody reads; the
   program is sent SIGINT, then SIGTERM, then SIGTSTP while its write
   waits, and the pipe is then drained.
4. ptmx: standard error the master of the program's own controlling
   terminal, ISIG on, VINTR the first byte of the message; 50 runs each,
   or N with ptmx=N.
5. timer: an interval timer set before execve fires while the trap waits
   on a full pipe.

Run through orchestration/capped with /usr/bin/python3 -I. CPython ignores
SIGPIPE and SIGXFSZ in itself, so each child resets them (and the job
control signals) to SIG_DFL before it becomes the program.

usage: python3 -I class.py <experiment> <label>=<argv, split on commas>...
"""

import fcntl
import os
import signal
import sys
import termios
import time

F_SETSIG = getattr(fcntl, "F_SETSIG", 10)
DEFAULTS = (signal.SIGPIPE, signal.SIGXFSZ, signal.SIGTTOU, signal.SIGTTIN, signal.SIGTSTP, signal.SIGIO)


def reset():
    for number in DEFAULTS:
        signal.signal(number, signal.SIG_DFL)
    signal.pthread_sigmask(signal.SIG_SETMASK, set())


def describe(status):
    if os.WIFEXITED(status):
        return "exited %d" % os.WEXITSTATUS(status)
    if os.WIFSIGNALED(status):
        return "killed by %s (%d from a shell)" % (signal.Signals(os.WTERMSIG(status)).name, 128 + os.WTERMSIG(status))
    if os.WIFSTOPPED(status):
        return "stopped by %s" % signal.Signals(os.WSTOPSIG(status)).name
    return "status %d" % status


def wait(pid, seconds=3.0):
    """The first change of state within the time, or None."""
    deadline = time.monotonic() + seconds
    while time.monotonic() < deadline:
        done, status = os.waitpid(pid, os.WNOHANG | os.WUNTRACED)
        if done:
            return status
        time.sleep(0.005)
    return None


def finish(pid):
    """Ends a child that outlived its case, so that nothing is left."""
    try:
        os.kill(pid, signal.SIGKILL)
        os.waitpid(pid, 0)
    except (ChildProcessError, ProcessLookupError):
        pass


def drain(fd):
    os.set_blocking(fd, False)
    data = b""
    while True:
        try:
            chunk = os.read(fd, 65536)
        except (BlockingIOError, OSError):
            return data
        if not chunk:
            return data
        data += chunk


def become(argv, stderr):
    null = os.open("/dev/null", os.O_RDWR)
    os.dup2(null, 0)
    os.dup2(null, 1)
    os.dup2(stderr, 2)
    os.closerange(3, 1024)
    os.execv(argv[0], argv)


def tostop(argv, set_tostop, background):
    master, slave = os.openpty()
    report_r, report_w = os.pipe()
    leader = os.fork()
    if leader == 0:
        try:
            os.close(master)
            os.close(report_r)
            os.setsid()
            fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
            attributes = termios.tcgetattr(slave)
            if set_tostop:
                attributes[3] |= termios.TOSTOP
            else:
                attributes[3] &= ~termios.TOSTOP
            termios.tcsetattr(slave, termios.TCSANOW, attributes)
            signal.signal(signal.SIGTTOU, signal.SIG_IGN)  # the leader's own tcsetpgrp
            go_r, go_w = os.pipe()
            child = os.fork()
            if child == 0:
                os.close(go_w)
                os.setpgid(0, 0)
                os.read(go_r, 1)  # the leader has set the foreground
                reset()
                become(argv, slave)
            os.close(go_r)
            os.setpgid(child, child)
            if not background:
                os.tcsetpgrp(slave, child)
            os.write(go_w, b"x")
            events = []
            first = wait(child)
            events.append("timed out" if first is None else describe(first))
            if first is not None and os.WIFSTOPPED(first):
                os.tcsetpgrp(slave, child)
                os.kill(-child, signal.SIGCONT)
                second = wait(child)
                events.append("after tcsetpgrp and SIGCONT: " + ("timed out" if second is None else describe(second)))
            if first is None:
                finish(child)
            os.write(report_w, "; ".join(events).encode())
        finally:
            os._exit(0)
    os.close(slave)
    os.close(report_w)
    os.waitpid(leader, 0)
    report = drain(report_r).decode()
    return report, drain(master)


def fasync(argv, setsig):
    r, w = os.pipe()
    pid = os.fork()
    if pid == 0:
        try:
            reset()
            fcntl.fcntl(r, fcntl.F_SETOWN, os.getpid())
            fcntl.fcntl(r, F_SETSIG, setsig)
            fcntl.fcntl(r, fcntl.F_SETFL, fcntl.fcntl(r, fcntl.F_GETFL) | os.O_ASYNC)
            become(argv, w)
        finally:
            os._exit(127)
    os.close(w)
    events = []
    first = wait(pid)
    events.append("timed out" if first is None else describe(first))
    if first is not None and os.WIFSTOPPED(first):
        os.kill(pid, signal.SIGCONT)
        second = wait(pid)
        events.append("after SIGCONT: " + ("timed out" if second is None else describe(second)))
    if first is None:
        finish(pid)
    return "; ".join(events), drain(r)


def where(pid):
    try:
        state = open("/proc/%d/stat" % pid).read().rsplit(")", 1)[1].split()[0]
        call = open("/proc/%d/syscall" % pid).read().split()[0]
        return "state %s, in system call %s" % (state, call)
    except OSError as error:
        return "not readable: %s" % error


def stalled(argv):
    r, w = os.pipe()
    os.set_blocking(w, False)
    filled = 0
    try:
        while True:
            filled += os.write(w, b"\0" * 4096)
    except BlockingIOError:
        pass
    try:
        while True:
            filled += os.write(w, b"\0")
    except BlockingIOError:
        pass
    os.set_blocking(w, True)
    pid = os.fork()
    if pid == 0:
        try:
            reset()
            become(argv, w)
        finally:
            os._exit(127)
    os.close(w)
    events = ["pipe filled with %d bytes" % filled]
    time.sleep(0.5)
    events.append("after 0.5 s: " + where(pid))
    for number in (signal.SIGINT, signal.SIGTERM, signal.SIGTSTP):
        os.kill(pid, number)
        status = wait(pid, 0.5)
        if status is not None:
            events.append("%s sent: %s" % (number.name, describe(status)))
            if os.WIFSTOPPED(status):
                os.kill(pid, signal.SIGCONT)
                continue
            got = drain(r)
            return "; ".join(events), len(got) - filled
        events.append("%s sent: still there, %s" % (number.name, where(pid)))
    got = drain(r)
    status = wait(pid)
    events.append("pipe drained: " + ("timed out" if status is None else describe(status)))
    if status is None:
        finish(pid)
    # The program's own write lands after the first drain made room.
    got += drain(r)
    return "; ".join(events), len(got) - filled


def ptmx(argv, runs):
    """Standard error the master of the program's own controlling terminal,
    with ISIG on and VINTR the letter v, the first byte of the message: the
    write is input to the terminal, whose line discipline sends SIGINT to
    the foreground process group, the program's. Counts the outcomes."""
    outcomes = {}
    for _ in range(runs):
        master, slave = os.openpty()
        pid = os.fork()
        if pid == 0:
            try:
                os.setsid()
                fcntl.ioctl(slave, termios.TIOCSCTTY, 0)
                attributes = termios.tcgetattr(slave)
                attributes[3] |= termios.ISIG
                attributes[6][termios.VINTR] = b"v"
                termios.tcsetattr(slave, termios.TCSANOW, attributes)
                reset()
                become(argv, master)
            finally:
                os._exit(127)
        status = wait(pid)
        what = "timed out" if status is None else describe(status)
        if status is None:
            finish(pid)
        outcomes[what] = outcomes.get(what, 0) + 1
        os.close(master)
        os.close(slave)
    return "; ".join("%s: %d of %d" % (k, v, runs) for k, v in sorted(outcomes.items()))


def timer(argv):
    """An interval timer set before the program starts, which survives
    execve (setitimer(2)), fires while the trap waits on a full pipe."""
    r, w = os.pipe()
    os.set_blocking(w, False)
    filled = 0
    try:
        while True:
            filled += os.write(w, b"\0")
    except BlockingIOError:
        pass
    os.set_blocking(w, True)
    pid = os.fork()
    if pid == 0:
        try:
            reset()
            signal.signal(signal.SIGALRM, signal.SIG_DFL)
            signal.setitimer(signal.ITIMER_REAL, 0.5)
            become(argv, w)
        finally:
            os._exit(127)
    os.close(w)
    status = wait(pid, 2.0)
    events = ["ITIMER_REAL of 0.5 s set before execve, pipe full (%d bytes)" % filled]
    if status is not None:
        events.append("within 2 s: " + describe(status))
    else:
        events.append("within 2 s: still there, " + where(pid))
        got = drain(r)
        status = wait(pid)
        events.append("pipe drained: " + ("timed out" if status is None else describe(status)))
        if status is None:
            finish(pid)
    return "; ".join(events)


def main():
    experiment, _, count = sys.argv[1].partition("=")
    runs = int(count) if count else 50
    programs = [(label, argv.split(",")) for label, argv in (a.split("=", 1) for a in sys.argv[2:])]
    for label, argv in programs:
        if experiment == "tostop":
            for set_tostop, background in ((False, True), (True, False), (True, True)):
                report, got = tostop(argv, set_tostop, background)
                print("%s\ttostop %s, %s\t%s\t%d %r" % (
                    label, "set" if set_tostop else "clear", "background" if background else "foreground",
                    report, len(got), got))
        elif experiment == "fasync":
            for setsig in (0, signal.SIGUSR1, signal.SIGKILL, signal.SIGSTOP):
                report, got = fasync(argv, setsig)
                name = "0 (SIGIO)" if setsig == 0 else signal.Signals(setsig).name
                print("%s\tO_ASYNC read end, F_SETSIG %s\t%s\t%d %r" % (label, name, report, len(got), got))
        elif experiment == "stalled":
            report, extra = stalled(argv)
            print("%s\tfull pipe, nobody reading\t%s\t%d bytes after the filler" % (label, report, extra))
        elif experiment == "ptmx":
            print("%s\tmaster of its controlling terminal, ISIG, VINTR v\t%s" % (label, ptmx(argv, runs)))
        elif experiment == "timer":
            print("%s\tinherited interval timer\t%s" % (label, timer(argv)))
        sys.stdout.flush()


main()
