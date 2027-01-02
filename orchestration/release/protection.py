"""Reads what the executable itself asks the system for in memory: no segment
that can be both written and executed, and a stack that is not executable.

The reader is the conformance suite's, tests/conformance/runner/elf.py, which
reads the programs that `vertex` builds, and it is used as it is. It looks for
more than those two, and here all of it counts but OWN.
"""

import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.append(str(ROOT / "tests/conformance"))

from runner import elf  # noqa: E402  (Python runs with -I, which leaves that directory out)

from components import Refused  # noqa: E402

# In a program that `vertex` builds these are faults. `vertex` is linked
# statically too, but may lie at any address, and moves itself there by a
# dynamic section of its own. That it needs no shared library is what the
# recipe's --check looks at.
OWN = ("type 3, expected 2 (ET_EXEC)", "it has a PT_DYNAMIC: it asks for dynamic linking", "it has a dynamic section")


def read(data):
    """The manifest's part on it, or a refusal that names every fault."""
    if faults := [fault for fault in elf.problems(data) if fault not in OWN]:
        raise Refused(f"the executable from the archive: {'; '.join(faults)}")
    return {"writable_and_executable_segments": 0, "executable_stack": False}
