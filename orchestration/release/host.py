"""What a release's record says of the machine that built the executable and
ran its tests: RFC-0004, "The evidence record".
"""

import os
import pathlib
import platform
import re
import subprocess

from components import Refused

# systemd-detect-virt's names for emulators: they translate instructions, and
# such a run is not native. Of the other names each is a hypervisor, which
# runs the machine's own instructions.
EMULATORS = ("qemu", "bochs")
UNKNOWN = "how this machine runs cannot be said"


def read():
    return {"os": platform.freedesktop_os_release()["PRETTY_NAME"], "kernel": os.uname().release,
            "cpu": cpu(pathlib.Path("/proc/cpuinfo").read_text(encoding="utf-8")), "execution": execution(_detected(), os.uname().machine)}


def cpu(text):
    """The processor's model, by /proc/cpuinfo."""
    names = sorted({name.strip() for name in re.findall(r"^model name[ \t]*:(.*)$", text, re.M)} - {""})
    if not names:
        raise Refused("/proc/cpuinfo names no model of processor")
    return " and ".join(names)


def execution(said, machine):
    """The execution mode, in RFC-0004's words."""
    if machine != "x86_64" or said in (*EMULATORS, "vm-other") or not re.fullmatch(r"[a-z0-9-]+", said):
        raise Refused(f"{UNKNOWN}: {machine}, and systemd-detect-virt says {said!r}")
    return "native, bare" if said == "none" else f"native, under a hypervisor of the same ISA ({said})"


def _detected():
    try:
        done = subprocess.run(["systemd-detect-virt", "--vm"], stdin=subprocess.DEVNULL, capture_output=True, text=True, check=False)
    except OSError as reason:
        raise Refused(f"{UNKNOWN}: {reason}") from reason
    return done.stdout.strip()
