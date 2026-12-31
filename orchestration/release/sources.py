"""Fetches the source files of the C library that a release build would link.

    python3 -I orchestration/release/sources.py OUT

OUT is a directory that is not there yet, outside the checkout. The files are
those that docs/release/c-library.json has for the installed version, and
each is taken for its SHA-256 there and for nothing else: that digest is from
the distribution's signed index, so the address it comes from needs no trust.
The address is Launchpad's, where the distribution keeps superseded versions
too. Its archive, archive.ubuntu.com, deletes them, and refuses this client.
Nothing in them is unpacked or run. OUT comes to exist last, and whole.

Exit status: 0; 1 refused, with the reason on standard error; 64 usage.
"""

import hashlib
import http.client
import os
import pathlib
import sys
import tempfile
import urllib.parse
import urllib.request

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import materials  # noqa: E402  (Python runs with -I, which leaves this directory out)
import packages  # noqa: E402
from components import Refused  # noqa: E402

USAGE = "usage: python3 -I orchestration/release/sources.py OUT\n       OUT: a directory that is not there yet, outside the checkout"
SECONDS = 60


def fetch(out):
    """Makes `out` and returns the record's entry of what is in it."""
    materials.may_be_made(out)
    entry = materials.of_version(materials.installed().source_version)
    addresses = materials.record()["addresses"]
    with tempfile.TemporaryDirectory(dir=out.parent, prefix=f".{out.name}-") as scratch:
        stage = pathlib.Path(scratch) / "sources"
        stage.mkdir()
        for one in entry["files"]:
            (stage / one["file"]).write_bytes(_file(one, entry["version"], addresses))
        materials.source_files(stage, entry)
        os.rename(stage, out)  # fails when something is there by now
    return entry


def _file(one, version, addresses):
    problems = []
    for address in addresses:
        url = address.format(file=urllib.parse.quote(one["file"]), version=urllib.parse.quote(version))
        try:
            with urllib.request.urlopen(url, timeout=SECONDS) as answer:
                data = answer.read(one["bytes"] + 1)
            if hashlib.sha256(data).hexdigest() == one["sha256"]:
                print(f"sources: {one['file']} from {url}", flush=True)
                return data
            problems.append(f"{url}: another file")
        except (OSError, http.client.HTTPException) as reason:  # urllib's own errors are among the first
            problems.append(f"{url}: {type(reason).__name__}: {reason}")
        print(f"sources: {one['file']} not from {problems[-1]}", flush=True)
    raise Refused("\n".join([f"{one['file']}: no address has the file with the SHA-256 on record", *problems]))


def main():
    if len(sys.argv) != 2 or not sys.argv[1] or sys.argv[1].startswith("-"):
        print(USAGE, file=sys.stderr)
        return 64
    out = pathlib.Path(sys.argv[1]).absolute()
    try:
        entry = fetch(out)
    except (Refused, packages.Unknown, OSError) as reason:
        print(f"sources: refused: {reason}", file=sys.stderr)
        return 1
    print(f"sources: glibc {entry['version']}, {len(entry['files'])} files in {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
