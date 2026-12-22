"""The one place for the check that the executable under test is the official
one: its linkage and its entry.

NOT DONE YET. VTX-035 makes the recipe that builds the official executable,
and that recipe says how one is told from another. Until it is merged this
module checks nothing, and the runner says so in its last line. A run without
this check is no evidence for the release gate: the board asks that
conformance rejects a wrong linkage or entry (VTX-011's acceptance).
"""


def verdict(_vertex):
    """What the last line says of the executable."""
    return "NOT CHECKED (its linkage and entry are VTX-035's to define)"
