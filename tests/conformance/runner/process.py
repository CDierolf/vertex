"""Runs one process with a limit on its time, and says how it ended.

Every process starts with no signal blocked and with SIGPIPE at its default,
whatever the runner was given and whatever Python did with it: Python ignores
SIGPIPE in itself, and a program that inherited that, or a mask, would not
be killed by a broken pipe whether it guards against one or not.
"""

import dataclasses
import enum
import os
import selectors
import signal
import subprocess
import time

# What the compiler and the programs are given, whatever the caller has.
ENVIRONMENT = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
# More than any fixture can need; a process that writes more is stopped.
MOST_OUTPUT = 64 * 1024 * 1024


class Stderr(enum.Enum):
    """What descriptor 2 is when the process starts."""
    READ = "a pipe that the runner reads"
    CLOSED = "closed"
    BROKEN_PIPE = "a pipe whose reading end was closed before the process started"


@dataclasses.dataclass(frozen=True)
class Outcome:
    """How a process ended and what it wrote. `stopped` says why it did not
    start or why the runner ended it, and is empty when it ended by itself."""
    code: int
    stdout: bytes
    stderr: bytes
    stopped: str = ""

    def ending(self):
        """The end, in words."""
        if self.stopped:
            return self.stopped
        if self.code < 0:
            try:
                return f"ended by {signal.Signals(-self.code).name}"
            except ValueError:
                return f"ended by signal {-self.code}"
        return f"exit status {self.code}"


def run(command, directory, seconds, umask=0o022, stdout=None, stderr=Stderr.READ):
    """Runs `command` in `directory`. Standard input is /dev/null, and
    standard output is read, or is the file `stdout` when one is given."""
    try:
        process = _start(command, stderr, cwd=directory, env=ENVIRONMENT, umask=umask, stdin=subprocess.DEVNULL,
                         stdout=subprocess.PIPE if stdout is None else stdout, start_new_session=True)
    except OSError as reason:
        return Outcome(0, b"", b"", f"it cannot be started: {reason.strerror}")
    written = {"stdout": bytearray(), "stderr": bytearray()}
    deadline = time.monotonic() + seconds
    stopped = _read(process, written, deadline)
    if not stopped:
        try:
            process.wait(max(0.0, deadline - time.monotonic()))
        except subprocess.TimeoutExpired:
            stopped = "time"
    if stopped:
        _kill(process)
    for stream in (process.stdout, process.stderr):
        if stream is not None:
            stream.close()
    reason = {"": "", "time": f"still running after {seconds:g} s", "size": f"wrote more than {MOST_OUTPUT} bytes"}
    return Outcome(process.returncode, bytes(written["stdout"]), bytes(written["stderr"]), reason[stopped])


def _start(command, stderr, **options):
    """Starts the process with descriptor 2 as `stderr` says."""
    # A process starts with the runner's own mask, and `restore_signals` puts
    # SIGPIPE and SIGXFSZ back to their defaults.
    signal.pthread_sigmask(signal.SIG_SETMASK, ())
    options["restore_signals"] = True
    if stderr is Stderr.READ:
        return subprocess.Popen(command, stderr=subprocess.PIPE, **options)
    if stderr is Stderr.CLOSED:
        # Called in the new process, before the program takes its place. The
        # runner has one thread, as `preexec_fn` asks; and only this start
        # uses it, since it makes Python copy the whole runner.
        return subprocess.Popen(command, preexec_fn=_close_stderr, **options)
    reader, writer = os.pipe()
    os.close(reader)
    try:
        return subprocess.Popen(command, stderr=writer, **options)
    finally:
        os.close(writer)


def _close_stderr():
    os.close(2)


def _read(process, written, deadline):
    """Reads both streams to their ends. Returns why it gave up, or nothing."""
    with selectors.DefaultSelector() as selector:
        for name in written:
            stream = getattr(process, name)
            if stream is not None:
                selector.register(stream, selectors.EVENT_READ, written[name])
        while selector.get_map():
            left = deadline - time.monotonic()
            if left <= 0:
                return "time"
            for key, _ in selector.select(left):
                piece = os.read(key.fd, 65536)
                key.data.extend(piece)
                if not piece:
                    selector.unregister(key.fileobj)
                if len(key.data) > MOST_OUTPUT:
                    return "size"
    return ""


def _kill(process):
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait()
