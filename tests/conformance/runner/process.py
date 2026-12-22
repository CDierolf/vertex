"""Runs one process with a limit on its time, and says how it ended."""

import dataclasses
import os
import selectors
import signal
import subprocess
import time

# What the compiler and the programs are given, whatever the caller has.
ENVIRONMENT = {"PATH": "/usr/bin:/bin", "LC_ALL": "C"}
# More than any fixture can need; a process that writes more is stopped.
MOST_OUTPUT = 64 * 1024 * 1024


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


def run(command, directory, seconds, umask=0o022, stdout=None):
    """Runs `command` in `directory`. Standard input is /dev/null, and
    standard output is read, or is the file `stdout` when one is given."""
    try:
        process = subprocess.Popen(
            command, cwd=directory, env=ENVIRONMENT, umask=umask, stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE if stdout is None else stdout, stderr=subprocess.PIPE, start_new_session=True)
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
