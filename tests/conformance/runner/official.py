"""Whether the executable under test is the official one: linked statically
and entered at `vertex_entry` (ADR-0015, option A).

The recipe that builds it, `orchestration/release-build.sh`, also says of any
file whether it is that command. This module asks it, and has no check of its
own. Whatever the recipe does but say a plain yes, that it cannot be run
included, is not a yes.
"""

import dataclasses
import os
import pathlib
import re

from . import process
from .text import shown

ROOT = pathlib.Path(__file__).resolve().parents[3]
RECIPE = "orchestration/release-build.sh"
YES = rb"linked statically, and entered at vertex_entry, 0x[0-9a-f]+\n"


@dataclasses.dataclass(frozen=True)
class Verdict:
    """The answer, and the words for it in the runner's report."""
    official: bool
    words: str


def verdict(vertex, seconds):
    """What the recipe's `--check` says of the file `vertex`, an absolute
    path."""
    path = os.fsencode(vertex)
    said = process.run([os.fsencode(ROOT / RECIPE), b"--check", path], ROOT, seconds)
    about = b"check: %s: " % path
    if said.code == 0 and not said.stderr and re.fullmatch(re.escape(about) + YES, said.stdout):
        return Verdict(True, "the official one")
    findings = said.stderr.splitlines()
    if said.code == 1 and not said.stdout and findings and all(line.startswith(about) for line in findings):
        reasons = "; ".join(line.removeprefix(about).decode("utf-8", errors="backslashreplace") for line in findings)
        return Verdict(False, f"NOT THE OFFICIAL ONE: {reasons}")
    return Verdict(False, f"NOT CHECKED: {RECIPE} --check: {said.ending()}, and it says {shown(said.stdout + said.stderr)}")
