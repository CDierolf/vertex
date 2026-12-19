"""Makes the stand-ins of ADR-0014 from an executable that `vertex build`
made, by changing only the 8-byte signal set that the trap routine's one
rt_sigprocmask reads (ADR-0005 T1; compiler/codegen/x86_64/golden.rs,
R+217). Each stand-in differs from the real output in that set alone.

usage: python3 -I make_standins.py <built executable> <output directory>
"""

import os
import sys

OVERFLOW = b"vertex: trap: integer overflow in division\n"
SIGPIPE, SIGTTOU, SIGXFSZ = 13, 22, 25


def bit(signal):
    return 1 << (signal - 1)


TODAY = bit(SIGPIPE)
STANDINS = {
    # option 1: SIGPIPE and SIGXFSZ in the one call
    "trap-pipe-xfsz": bit(SIGPIPE) | bit(SIGXFSZ),
    # option 4: SIGPIPE, SIGXFSZ and SIGTTOU
    "trap-pipe-xfsz-ttou": bit(SIGPIPE) | bit(SIGXFSZ) | bit(SIGTTOU),
    # option 3: every signal the mask can hold; the kernel drops
    # SIGKILL's and SIGSTOP's bits itself
    "trap-all": (1 << 64) - 1,
}


def main():
    source, out = sys.argv[1], sys.argv[2]
    image = open(source, "rb").read()
    at = image.find(OVERFLOW)
    if at < 0 or image.count(OVERFLOW) != 1:
        sys.exit("the overflow message is not there exactly once")
    start = at + len(OVERFLOW)
    if start + 8 != len(image):
        sys.exit("the signal set is not the last 8 bytes of the file")
    if image[start:] != TODAY.to_bytes(8, "little"):
        sys.exit("the signal set is not SIGPIPE's alone: %s" % image[start:].hex())
    print("signal set at file offset %d (0x%x): %s" % (start, start, image[start:].hex()))
    for name, mask in STANDINS.items():
        patched = image[:start] + mask.to_bytes(8, "little")
        changed = [i for i in range(len(image)) if image[i] != patched[i]]
        path = os.path.join(out, name)
        with open(path, "wb") as f:
            f.write(patched)
        os.chmod(path, 0o755)
        print(
            "%s: set %s; bytes changed at file offsets %s"
            % (name, patched[start:].hex(), ", ".join("%d (0x%x)" % (i, i) for i in changed))
        )


main()
