"""A small checkout with stand-ins, for the tests of the release's commands:
the commands themselves are copies of the real ones, and what they start is
not. The word in FAULT makes one stand-in go wrong in one way.
"""

import datetime
import email.utils
import hashlib
import json
import os
import pathlib
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
CONFORMANCE = HERE.parents[1] / "tests/conformance"
sys.path.append(str(CONFORMANCE))

import stand_in  # noqa: E402  (Python runs with -I, which leaves that directory out)

COMMANDS = ("candidate.py", "components.py", "materials.py", "packages.py", "recipe.py", "sources.py", "c_library.py", "host.py", "notes.py", "protection.py")
LIBC6, LIBGCC = "2.39-0ubuntu8.14", "13.3.0-6ubuntu2~24.04.2"
BANNER = f"GNU C Library (Ubuntu GLIBC {LIBC6}) stable release version 2.39"
OWN_FORM = {"kind": 3, "extra": [stand_in.PT_DYNAMIC]}
EXECUTABLE = stand_in.elf(**OWN_FORM)
# What the recipe and every link write instead, by the fault
WRONG = {"the executable has writable code": stand_in.elf(load_flags=7, **OWN_FORM),
         "the executable has an executable stack": stand_in.elf(stack_flags=7, **OWN_FORM),
         "the executable says nothing of its stack": stand_in.elf(stack=False, **OWN_FORM),
         "the executable is cut short": EXECUTABLE[:-1]}
FILES = {"glibc_2.39.orig.tar.xz": b"the source\n", "glibc_2.39.orig.tar.xz.asc": b"its signature\n",
         f"glibc_{LIBC6}.debian.tar.xz": b"the patches\n"}
GCC_FILES = {"gcc-13_13.3.0.orig.tar.gz": b"gcc's source\n", f"gcc-13_{LIBGCC}.debian.tar.xz": b"gcc's patches\n"}


def accepted(entry):
    """An acceptance of this open entry, as the record has one, for the entry as it is."""
    return {"words": f"{entry['id']} is accepted, by the owner", "day": "2027-01-02",
            "given_for": json.loads(json.dumps({key: entry[key] for key in ("about", "fixed_by_glibc", "assessment")}))}


def described(name, version, files):
    """The files of a source package, with the .dsc that names the others."""
    listed = "".join(f" {digest(data)} {len(data)} {file}\n" for file, data in files.items())
    return {**files, f"{name}_{version}.dsc": f"Format: 3.0 (quilt)\nSource: {name}\nVersion: {version}\nChecksums-Sha256:\n{listed}Files:\n x\n".encode()}


def on_record(files):
    return [{"file": name, "sha256": digest(data), "bytes": len(data)} for name, data in files.items()]

CAPPED = """#!/bin/sh
echo "${1##*/} ${2:-} ${3:-}" >>"$WORLD/capped.log"
exec "$@"
"""

RECIPE = """
root = pathlib.Path(__file__).resolve().parents[1]
built = root / "target/x86_64-unknown-linux-gnu/release/vertex"
with open(world / "left.log", "a") as log:
    print(" ".join(["build", *sys.argv[1:2]]), *sorted(str(path.relative_to(root)) for path in root.glob("target/**/*") if path.name.startswith("old")), file=log)
if sys.argv[1:] == []:
    if fault == "the build fails":
        sys.exit("error: could not compile")
    if fault == "the C library is a newer one by the time of the build":
        path = world / "system/libc.a"
        path.write_text(path.read_text().replace("ubuntu8.14", "ubuntu8.15"))
    if fault == "the sources change during the build":
        (world / "sources/glibc_2.39.orig.tar.xz").write_text("another source\\n")
    if fault == "GCC's sources change during the build":
        (world / "sources/gcc-13_13.3.0.orig.tar.gz").write_text("another source\\n")
    if fault == "texts change during the build, and back":
        for text in ("LICENSE", "docs/release/NOTICE", "docs/release/RELINK.md", "docs/release/VERIFY.md", "docs/release/licenses/gcc/COPYING3"):
            (root / text).write_text("for a moment")
    built.parent.mkdir(parents=True, exist_ok=True)
    built.unlink(missing_ok=True)
    archive = subprocess.run(["cc", "-print-file-name=libc.a"], capture_output=True, text=True, check=True).stdout.strip()
    library = pathlib.Path(archive).read_bytes()
    for _ in range(2 if fault == "the recipe links twice" else 1):
        if subprocess.run(["cc", "-o", built, "main.o"], check=False).returncode != 0:
            sys.exit("error: linking failed")
    head = subprocess.run(["git", "rev-parse", "HEAD"], cwd=root, capture_output=True, text=True, check=True).stdout.strip()
    print("executable:", built)
    print("sha-256:", "0" * 64 if fault == "the recipe names another digest" else digest(built.read_bytes()))
    if fault == "texts change during the build, and back":
        subprocess.run(["git", "-c", "user.name=A", "-c", "user.email=a@example.invalid", "commit", "-q", "-a", "-m", "for a moment"], cwd=root, capture_output=True, check=False)
    print("revision:", head + (" with 1 uncommitted or untracked file(s): NOT the revision alone" if fault == "the recipe saw a change" else ""))
    print("profile:", "debug" if fault == "another profile" else "release")
    print("toolchain: rustc 1.100.1 (stand-in); cargo 1.100.1 (stand-in)")
    print("linker: Linker: LLD 23.1.5 (stand-in)")
    named = "f" * 64 if fault == "the recipe names another C library" else digest(library)
    print(f"C library: {library.decode().splitlines()[0]}; {archive}, sha-256 {named}")
    print("flags: stand-in flags")
    if fault == "the recipe says a line twice":
        print("flags: other flags")
    if fault == "the recipe says something new":
        print("sysroot: elsewhere")
    if fault != "the recipe leaves a line out":
        print(f"check: {built}: linked statically, and entered at vertex_entry, 0x1")
elif sys.argv[1] == "--check":
    if fault == "texts change during the build, and back":
        subprocess.run(["git", "reset", "-q", "--hard", "HEAD~1"], cwd=root, check=True)
    if fault == "--check refuses":
        sys.exit(f"check: {sys.argv[2]}: it names a program interpreter (PT_INTERP)")
    print(f"check: {sys.argv[2]}: linked statically, and entered at vertex_entry, 0x1")
elif sys.argv[1] == "--test":
    if fault == "--test fails":
        sys.exit("release build: the tests fail")
    tested = pathlib.Path(sys.argv[2])
    named = "0" * 64 if fault == "--test names another digest" else digest(tested.read_bytes())
    print(f"test result: ok\\ntested: {tested}, sha-256 {named}, 17 of 19 test files started it")
"""

RUNNER = """
vertex = pathlib.Path(sys.argv[1]).resolve()
ran = "0" * 64 if fault == "conformance ran on another file" else digest(vertex.read_bytes())
last = "0" * 64 if fault == "conformance ends with another digest" else ran
status = {"conformance fails": 1, "conformance refuses": 2, "conformance skips": 3, "not conformance": 4}.get(fault, 0)
word = {0: "PASSED", 1: "FAILED", 2: "REFUSED", 3: "INCOMPLETE", 4: "NOT CONFORMANCE"}[status]
if fault == "status 0 without the words":
    word = "INCOMPLETE"
counts = "439 of 440 fixtures ran, 439 passed, 0 failed, 1 skipped" if fault == "status 0 with a skip" else (
    "440 of 440 fixtures ran, 440 passed, 0 failed, 0 skipped")
print(f"sha256: {ran} {vertex} ({vertex.stat().st_size} bytes)")
print("pass  5.1-evaluation/factorial")
print(f"conformance fixtures: {word}; {counts}; traps run again: 19 and 19; executable: the official one")
print("two errors, never counted as conformance: PASSED; 16 of 16 fixtures ran, 16 passed, 0 failed, 0 skipped")
print(f"result: {word}; conformance fixtures {word}, two errors PASSED; on the official executable, sha-256 {last}")
root = pathlib.Path(__file__).resolve().parents[2]
if fault == "the archive changes during conformance":
    [archive] = [path for path in world.rglob("vertex-v*-linux.tar.gz")]
    other = vertex.parent / "other"
    other.mkdir()
    inside = other / archive.name.removesuffix(".tar.gz") / "vertex"
    inside.parent.mkdir()
    inside.write_bytes(b"another executable")
    subprocess.run(["tar", "-C", other, "-czf", archive, inside.parent.name], check=True)
if fault == "the tested file changes at the end":
    vertex.write_bytes(b"another executable")
if fault == "a file changes during conformance":
    (root / "LICENSE").write_text("changed")
if fault == "a commit during conformance":
    subprocess.run(["git", "commit", "-q", "--allow-empty", "-m", "another"], cwd=root, check=True)
if fault == "OUT appears during conformance":
    (world / "out").mkdir()
    (world / "out/mine").write_text("not to be lost")
sys.exit(status)
"""

TOOLS = """
import io, tarfile
executable = %r.get(fault, %r)
name, words = pathlib.Path(sys.argv[0]).name, sys.argv[1:]
def pack(path, files):
    with tarfile.open(path, "w") as archive:
        response = " ".join(str(file)[1:] for file in (libc, libgcc)).encode()
        for inside, data in [("response.txt", response), *files.items()]:
            entry = tarfile.TarInfo(f"{path.stem}/{inside}")
            entry.size = len(data)
            archive.addfile(entry, io.BytesIO(data))
system, root = world / "system", world / "checkout"
libc, libgcc = system / "libc.a", system / "libgcc.a"
packages = {"libc6-dev": ("%s", "glibc"), "libgcc-13-dev": ("%s", "gcc-13"), "libgcc-15-dev": ("15.2.0-16ubuntu1", "gcc-15"), "zlib1g-dev": ("1.3-1", "zlib")}
owners = {"libc.a": "libc6-dev", "crti.o": "libc6-dev", "libgcc.a": "libgcc-13-dev", "libgcc-15.a": "libgcc-15-dev", "libz.a": "zlib1g-dev"}
if fault == "the installed C library is another version":
    packages["libc6-dev"] = ("2.39-0ubuntu8.12", "glibc")
if fault == "the installed C library is a version that the banner's begins with":
    packages["libc6-dev"] = ("2.39-0ubuntu8.1", "glibc")
if fault == "libc.a is of another package":
    owners["libc.a"] = "zlib1g-dev"
if fault == "the installed libgcc is an old version":
    packages["libgcc-13-dev"] = ("13.3.0-6ubuntu2~24.04.1", "gcc-13")
if fault == "the libgcc is another one by the time of the build" and (root / "target/x86_64-unknown-linux-gnu/release/vertex").exists():
    packages["libgcc-13-dev"] = ("13.3.0-6ubuntu2~24.04.3", "gcc-13")
if b"ubuntu8.15" in libc.read_bytes():
    packages["libc6-dev"] = ("2.39-0ubuntu8.15", "glibc")
if name == "cc":
    if fault == "cc names another GCC's libgcc than it links" and words[0] == "-print-file-name=libgcc.a":
        words[0] = "-print-file-name=libgcc-15.a"
    if words[0].startswith("-print-file-name="):
        print(system / words[0].partition("=")[2])
        sys.exit()
    out = pathlib.Path(words[words.index("-o") + 1])
    listed = [word.partition("=")[2] for word in words if word.startswith("--dependency-file=")]
    data = executable
    if listed:
        files = [root / "target/rustcAb/symbols.o", libc, libgcc]
        if fault == "an archive that is not on the list":
            files.append(system / "libz.a")
        if fault == "the linker opens a start file too":
            files.append(system / "crti.o")
        if fault != "the linker writes no list":
            pathlib.Path(listed[0]).write_text(f"{out}{'-helper' if fault == 'the list is of another output' else ''}: " + " ".join(f"\\\\\\n {file}" for file in files) + "\\n")
        for word in words:
            if word.startswith("--reproduce=") and fault != "the linker writes no pack":
                inputs = {str(file)[1:]: file.read_bytes() for file in (libc, libgcc)}
                if fault == "the pack lacks a file":
                    del inputs[str(libgcc)[1:]]
                if fault == "the pack holds a NOTICE":
                    inputs["NOTICE"] = b"somebody's"
                if fault == "the pack holds another C library":
                    inputs[str(libc)[1:]] += b"other"
                pack(pathlib.Path(word.partition("=")[2]), inputs)
        if fault == "the second link gives another file":
            data += b"other"
        if fault == "the C library changes after the link":
            libc.write_bytes(libc.read_bytes() + b"changed")
    elif fault == "the C library changes between the links":
        libc.write_bytes(libc.read_bytes() + b"changed")
    out.write_bytes(data)
elif name == "ld.lld":
    with open("response.txt") as file:
        inputs = file.read().split()
    asked = [word.partition("=")[2] for word in words if word.startswith("--trace-symbol=")]
    if words != (["@response.txt", "-o", "asked", *(f"--trace-symbol={one}" for one in asked)] if asked else ["@response.txt", "--trace"]) or not all(pathlib.Path(one).is_file() for one in inputs) or fault == "the pack does not link":
        sys.exit("ld.lld: error: cannot open an input")
    if asked:
        known = {"__libc_start_main": "libc-start.o", "regcomp": "regex.o", "regexec": "regex.o"}
        if fault == "the C library lacks a function on record":
            del known["regexec"]
            print(f"{inputs[1]}(other.o): definition of regexec")
        for one in asked:  # of a name that no input has, it says nothing
            if one in known:
                print(f"<internal>: reference to {one}\\n{inputs[0]}({known[one]}): lazy definition of {one}")
        if fault != "the linker does not say what refers to a symbol":
            print("rcrt1.o: reference to __libc_start_main")
        if fault == "a function with an open entry is called":
            print(f"{inputs[1]}(one.o): reference to regexec\\nmain.o: reference to regexec")
        pathlib.Path("asked").write_bytes(b"not the same file")
        sys.exit()
    if fault != "the linker names no member":
        print(f"{inputs[0]}(printf.o)")
    if fault == "another archive has a member with that name":
        print(f"{inputs[1]}(regex.o)")
    if fault == "the link takes a member with an open entry":
        print(f"{inputs[0]}(regex.o)")
    pathlib.Path("vertex").write_bytes(b"another" if fault == "the pack gives another file" else executable)
elif name == "ar":
    if words[0] != "t" or not pathlib.Path(words[1]).is_file() or fault == "the C library's members cannot be listed":
        sys.exit("ar: file format not recognized")
    print("libc-start.o\\nprintf.o" + ("" if fault == "the C library lacks a member on record" else "\\nregex.o"))
elif name == "rustc":
    print(world / "toolchain")
elif name == "dpkg-query" and words[0] == "-S":
    if fault == "libc.a is of no package" and words[1] == str(libc):
        sys.exit(f"dpkg-query: no path found matching pattern {libc}")
    owner = owners[pathlib.Path(words[1]).name]
    print(f"{owner}:amd64: {words[1]}")
elif name == "dpkg-query":
    package = words[-1].partition(":")[0]
    version, source = packages[package]
    print(package, version, source, version, sep="\\t")
elif name == "dpkg" and words[0] == "--compare-versions":
    os.execv("/usr/bin/dpkg", ["dpkg", *words])
elif name == "dpkg":
    if fault == "the package's file was replaced" and words[1] == "libc6-dev":
        print(f"??5??????   {libc}")
        sys.exit(1)
    if fault == "libgcc's file was replaced" and words[1] == "libgcc-13-dev":
        print(f"??5??????   {libgcc}")
        sys.exit(1)
    if fault == "a document of the package is gone" and words[1] == "libc6-dev":
        print("missing     /usr/share/doc/libc6-dev/copyright")
        sys.exit(1)
elif name == "apt-cache":
    version = packages[words[1]][0]
    newer = {"apt offers a newer C library": "libc6-dev", "apt offers a newer libgcc": "libgcc-13-dev"}.get(fault)
    print(f"{words[1]}:\\n  Installed: {version}\\n  Candidate: {version + '.1' if newer == words[1] else version}\\n  Version table:")
    print(f" *** {version + '.1' if newer == words[1] else version} 500")
    if fault != "apt has no lists":
        print("        500 http://archive.example/ubuntu noble-updates/main amd64 Packages")
    print("        100 /var/lib/dpkg/status")
    if fault == "apt is told to leave a newer C library" and words[1] == "libc6-dev":
        print("     2.39-0ubuntu8.15 -1\\n        500 http://archive.example/ubuntu noble-security/main amd64 Packages")
elif name == "systemd-detect-virt":
    said = {"an emulator": "qemu", "a hypervisor": "microsoft"}.get(fault, "none")
    print(said)
    sys.exit(said == "none")
elif name == "apt-config":
    print(f"DIRECTORY='{world}/lists/'")
""" % (WRONG, EXECUTABLE, LIBC6, LIBGCC)

HEAD = """#!%s -I
import hashlib, os, pathlib, subprocess, sys
fault, world = os.environ.get("FAULT", ""), pathlib.Path(os.environ["WORLD"])
def digest(data):
    return hashlib.sha256(data).hexdigest()
""" % sys.executable


def digest(data):
    return hashlib.sha256(data).hexdigest()


class World:
    """A directory with the checkout, the system's files, the stand-ins for
    programs, and a place for the candidate, `out`."""

    def __init__(self, top):
        self.top = pathlib.Path(top).resolve()
        self.checkout, self.out, self.sources = self.top / "checkout", self.top / "out", self.top / "sources"
        self.capped_log = self.top / "capped.log"
        self.environment = {**os.environ, "PATH": f"{self.top / 'bin'}:{os.environ['PATH']}", "WORLD": str(self.top), "FAULT": "",
                            "HOME": str(self.top / "nobody"), "CARGO_HOME": "",
                            "GIT_CONFIG_GLOBAL": "/dev/null", "GIT_CONFIG_SYSTEM": "/dev/null",
                            **{f"GIT_{who}_{what}": value for who in ("AUTHOR", "COMMITTER")
                               for what, value in (("NAME", "A Test"), ("EMAIL", "test@example.invalid"), ("DATE", "2026-12-31T12:00:00Z"))}}
        for name in ("cc", "rustc", "dpkg-query", "dpkg", "apt-cache", "apt-config", "systemd-detect-virt", "ar", "gcc-ld/ld.lld"):
            self.write(self.top / "bin" / name, HEAD + TOOLS, 0o755)
        self.write(self.top / "system/libc.a", BANNER + "\n")
        self.write(self.top / "system/libgcc.a", "libgcc\n")
        self.write(self.top / "system/libz.a", "zlib\n")
        self.write(self.top / "system/crti.o", "crti\n")
        (self.top / "toolchain").mkdir()
        self.sources.mkdir()
        self.files, self.gcc_files = described("glibc", LIBC6, FILES), described("gcc-13", LIBGCC, GCC_FILES)
        for name, data in (self.files | self.gcc_files).items():
            (self.sources / name).write_bytes(data)
        for suite in ("noble-updates", "noble-security"):
            self.list(suite)
        self._checkout()

    def _checkout(self):
        texts = {"glibc/COPYING.LIB": "the LGPL\n", "glibc/LICENSES-2.39": "notices\n", "glibc/LICENSES-2.43": "other notices\n", "gcc/COPYING3": "the GPL\n"}
        text = {name: {"file": f"licenses/{name}", "sha256": digest(data.encode())} for name, data in texts.items()}
        listing = {"schema": 1, "toolchain": "1.100.1", "components": [
            {"name": "Vertex", "from": "checkout", "licence": "MIT", "files": ["symbols.o"], "texts": []},
            {"name": "glibc", "from": "package", "packages": ["libc6-dev"], "licence": "LGPL-2.1-or-later", "files": ["libc.a", "crti.o"], "texts": [
                text["glibc/COPYING.LIB"], {**text["glibc/LICENSES-2.39"], "version": "2.39"}, {**text["glibc/LICENSES-2.43"], "version": "2.43"}]},
            {"name": "GCC's runtime files", "from": "package", "packages": ["libgcc-13-dev"], "licence": "GPL-3.0-or-later",
             "files": ["libgcc.a"], "texts": [text["gcc/COPYING3"]]}]}
        for name, data in texts.items():
            self.write(self.checkout / "docs/release/licenses" / name, data)
        self.write(self.checkout / "docs/release/components.json", json.dumps(listing))
        library = {"name": "libc6-dev", "version": LIBC6, "sha256": "0" * 64, "linked": {"libc.a": digest(f"{BANNER}\n".encode())}}
        gcc = {"name": "libgcc-13-dev", "version": LIBGCC, "sha256": "0" * 64, "linked": {"libgcc.a": digest(b"libgcc\n")}}
        source = {"name": "gcc-13", "version": LIBGCC, "files": on_record(self.gcc_files)}
        self.records = {"gcc.json": {"schema": 1, "addresses": [], "versions": [{"package": gcc, "source": source}]}}
        self.records["c-library.json"] = {"schema": 1, "package": "libc6-dev", "source": "glibc", "addresses": [], "osv": "", "versions": [
            {"version": LIBC6, "package": library, "files": on_record(self.files),
             "ecosystem": "Ubuntu:24.04:LTS", "open_asked": "2026-12-31", "open": [{"id": "CVE-2026-145112", "about": "regcomp", "fixed_by_glibc": "abc, on a day", "assessment": {"result": "not yet shown", "a_candidate_shows": "not affected"},
                                                                                             "not_linked": ["regex.o"], "not_referred_to": ["regcomp", "regexec"], "accepted": None}]}]}
        for name, record in self.records.items():
            self.write(self.checkout / "docs/release" / name, json.dumps(record))
        self.write(self.checkout / "docs/release/NOTICE", "the notice\n")
        self.write(self.checkout / "docs/release/VERIFY.md", "how to verify\n")
        self.write(self.checkout / "docs/release/release-notes.md", (HERE.parents[1] / "docs/release/release-notes.md").read_text(encoding="utf-8"))
        self.write(self.checkout / "docs/release/RELINK.md", "how to relink\n")
        self.write(self.checkout / "LICENSE", "the licence\n")
        self.write(self.checkout / "Cargo.toml", '[workspace.package]\nversion = "0.1.0"\n')
        self.write(self.checkout / ".gitignore", "/target/\n__pycache__/\n")
        self.write(self.checkout / "orchestration/capped", CAPPED, 0o755)
        self.write(self.checkout / "orchestration/release-build.sh", HEAD + RECIPE, 0o755)
        self.write(self.checkout / "tests/conformance/run.py", HEAD + RUNNER)
        for name in ("__init__.py", "elf.py"):
            self.write(self.checkout / "tests/conformance/runner" / name, (CONFORMANCE / "runner" / name).read_text(encoding="utf-8"))
        for name in COMMANDS:
            path = self.checkout / "orchestration/release" / name
            path.parent.mkdir(exist_ok=True)
            shutil.copy(HERE / name, path)
        for command in (["init", "-q", "-b", "main"], ["add", "-A"], ["commit", "-q", "-m", "stand-in"]):
            self.git(*command)

    @staticmethod
    def write(path, text, mode=0o644):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        path.chmod(mode)

    def change_record(self, change, name="c-library.json"):
        """Commits one of the records as `change` leaves it."""
        change(self.records[name])
        self.write(self.checkout / "docs/release" / name, json.dumps(self.records[name]))
        self.git("commit", "-q", "-a", "-m", "the record")

    def twice(self):
        """Puts one thing after another into c-library.json twice, next to
        itself or with something between, and gives what is said of it. Then
        the record is as it was."""
        path = self.checkout / "docs/release/c-library.json"
        as_it_was, name = path.read_text(), "CVE-2026-145112"
        [entry] = json.loads(as_it_was)["versions"][0]["open"]
        given, whole = json.dumps(accepted(entry)), json.dumps(entry)
        [version] = map(json.dumps, json.loads(as_it_was)["versions"])
        for old, new, said in (
                ('"accepted": null', f'"accepted": null, "accepted": {given}', f'the key "accepted" stands twice in {name}'),
                ('"result": "not yet shown"', '"result": "reachable", "result": "not yet shown"', 'the key "result" stands twice'),
                ('"schema": 1, "package": "libc6-dev"', '"schema": 1, "package": "libc6-dev", "sch\\u0065ma": 1', 'the key "schema" stands twice'),
                (whole, f"{whole}, {whole.replace('null', given)}", f"{name} stands twice for {LIBC6}"),
                (whole, f"{whole}, {whole.replace(name, 'CVE-2016-20013')}, {whole.replace('null', given)}", f"{name} stands twice for {LIBC6}"),
                (version, f"{version}, {version.replace('null', given)}", f"{LIBC6} stands twice")):
            if as_it_was.count(old) != 1:
                raise AssertionError(f"{as_it_was.count(old)} times in the record: {old}")
            self.write(path, as_it_was.replace(old, new))
            self.git("commit", "-q", "-a", "-m", "twice")
            yield path, said
        self.write(path, as_it_was)
        self.git("commit", "-q", "-a", "-m", "once")

    def list(self, suite, days=0):
        """The signed file of one of apt's lists, of so many days ago."""
        date = email.utils.format_datetime(datetime.datetime.now(datetime.timezone.utc) - datetime.timedelta(days=days))
        self.write(self.top / f"lists/archive.example_ubuntu_dists_{suite}_InRelease", f"Origin: Ubuntu\nSuite: {suite}\nCodename: noble\nDate: {date}\n")

    def git(self, *words):
        return subprocess.run(["git", *words], cwd=self.checkout, env=self.environment, capture_output=True, text=True, check=True).stdout.strip()

    def candidate(self, *words, fault="", cwd=None, **variables):
        """Runs candidate.py of the small checkout; without words, for `out`
        with the sources in `sources`."""
        return self.command("candidate.py", *(words or (str(self.out), str(self.sources))), fault=fault, cwd=cwd, **variables)

    def command(self, name, *words, fault="", cwd=None, **variables):
        command = [sys.executable, "-I", "-B", str(self.checkout / "orchestration/release" / name), *words]
        return subprocess.run(command, cwd=cwd or self.top, env={**self.environment, "FAULT": fault, **variables}, stdin=subprocess.DEVNULL,
                              capture_output=True, text=True, timeout=120, check=False)
