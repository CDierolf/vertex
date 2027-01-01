"""Fetches the source files of what a release has unlinked from packages: of
the C library and of GCC's runtime files, in the versions that are installed.

    python3 -I orchestration/release/sources.py OUT

OUT is a directory that is not there yet, outside the checkout. The files are
those that docs/release/c-library.json and gcc.json have for them, and each is
taken for its SHA-256 there and for nothing else: that digest is from the
distribution's signed index, so the address it comes from needs no trust. They
are more than 100 MB, and nearly all of it is GCC's.
The address is Launchpad's, where the distribution keeps superseded versions
too. Its archive, archive.ubuntu.com, deletes them, and refuses this client.
Nothing in them is unpacked or run. OUT comes to exist last, and whole.

Exit status: 0; 1 refused, with the reason on standard error; 64 usage.
"""

import hashlib
import http.client
import json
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
    """Makes `out` and returns the source packages that are in it."""
    materials.may_be_made(out)
    needed = materials.sources(materials.of_version(materials.installed().source_version), materials.gcc()[1])
    addresses = [json.loads(path.read_text(encoding="utf-8"))["addresses"] for path in materials.RECORDS]
    with tempfile.TemporaryDirectory(dir=out.parent, prefix=f".{out.name}-") as scratch:
        stage = pathlib.Path(scratch) / "sources"
        stage.mkdir()
        for source, known in zip(needed, addresses, strict=True):
            for one in source["files"]:
                (stage / one["file"]).write_bytes(_file(one, source, known))
        materials.source_files(stage, needed)
        os.rename(stage, out)  # fails when something is there by now
    return needed


def _file(one, source, addresses):
    problems = []
    for address in addresses:
        url = address.format(file=urllib.parse.quote(one["file"]), name=source["name"], version=urllib.parse.quote(source["version"]))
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
        needed = fetch(out)
    except (Refused, packages.Unknown, OSError) as reason:
        print(f"sources: refused: {reason}", file=sys.stderr)
        return 1
    print(f"sources: {' and '.join(f'{one['name']} {one['version']}' for one in needed)}, {sum(len(one['files']) for one in needed)} files in {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
