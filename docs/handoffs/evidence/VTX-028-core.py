"""Whether the trapping program dumps core when SIGXFSZ ends it, with core
dumps allowed (RLIMIT_CORE raised to its hard limit) and core_pattern as
this host has it. Standard error is a regular file of 20 bytes opened for
appending; the limit on file size is 20 bytes, or 0.

usage: python3 -I core.py <work directory> <label>=<program>...
"""

import os
import resource
import signal
import sys


def run(work, program, limit):
    for name in os.listdir(work):
        if name.startswith("core") or name == "err":
            os.unlink(os.path.join(work, name))
    with open(os.path.join(work, "err"), "wb") as f:
        f.write(b"x" * 20)
    pid = os.fork()
    if pid == 0:
        try:
            os.chdir(work)
            signal.signal(signal.SIGPIPE, signal.SIG_DFL)
            signal.signal(signal.SIGXFSZ, signal.SIG_DFL)
            _, hard = resource.getrlimit(resource.RLIMIT_CORE)
            resource.setrlimit(resource.RLIMIT_CORE, (hard, hard))
            resource.setrlimit(resource.RLIMIT_FSIZE, (limit, resource.getrlimit(resource.RLIMIT_FSIZE)[1]))
            err = os.open("err", os.O_WRONLY | os.O_APPEND)
            null = os.open("/dev/null", os.O_RDWR)
            os.dup2(null, 0)
            os.dup2(null, 1)
            os.dup2(err, 2)
            os.closerange(3, 1024)
            os.execv(program, [program])
        finally:
            os._exit(127)
    _, status = os.waitpid(pid, 0)
    if os.WIFSIGNALED(status):
        what = "killed by %s, core dumped: %s" % (signal.Signals(os.WTERMSIG(status)).name, os.WCOREDUMP(status))
    else:
        what = "exited %d" % os.WEXITSTATUS(status)
    cores = sorted(
        "%s (%d bytes)" % (n, os.path.getsize(os.path.join(work, n))) for n in os.listdir(work) if n.startswith("core")
    )
    return what, cores


def main():
    work = sys.argv[1]
    print("core_pattern: %s" % open("/proc/sys/kernel/core_pattern").read().strip())
    print("RLIMIT_CORE here: %s" % (resource.getrlimit(resource.RLIMIT_CORE),))
    for label, program in (a.split("=", 1) for a in sys.argv[2:]):
        for limit in (20, 0):
            what, cores = run(work, program, limit)
            print("%s, limit %d bytes, err opened for appending at 20 bytes: %s; files named core*: %s" % (
                label, limit, what, ", ".join(cores) or "none"))


main()
