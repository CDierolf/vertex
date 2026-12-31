"""Tests of the list of components and of the check of a link against it.

    orchestration/capped python3 -I -B -m unittest discover -s orchestration/release

The last class links the release build once more and checks the real link.
"""

import contextlib
import hashlib
import io
import json
import os
import pathlib
import re
import sys
import tempfile
import tomllib
import unittest
from unittest import mock

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import components  # noqa: E402  (Python runs with -I, which leaves this directory out)
import recipe  # noqa: E402
from packages import Package  # noqa: E402

ROOT = HERE.parents[1]
MATERIALS = ROOT / "docs/release"
LIBC = Package("libc6-dev", "2.39-0ubuntu8.14", "glibc", "2.39-0ubuntu8.14")
GCC = Package("libgcc-13-dev", "13.3.0-6ubuntu2~24.04.2", "gcc-13", "13.3.0-6ubuntu2~24.04.2")
ZLIB = Package("zlib1g-dev", "1:1.3.dfsg-3.1ubuntu2", "zlib", "1:1.3.dfsg-3.1ubuntu2")


def digest(data):
    return hashlib.sha256(data).hexdigest()


class TheLinkersList(unittest.TestCase):
    """What `ld.lld --dependency-file` writes: a rule for make."""

    def test_the_first_rule_names_the_output_and_every_file(self):
        text = "/t/out/vertex: \\\n /usr/lib/rcrt1.o \\\n /usr/lib/libc.a\n\n/usr/lib/rcrt1.o:\n\n/usr/lib/libc.a:\n"
        self.assertEqual(components.linked(text), ("/t/out/vertex", ["/usr/lib/rcrt1.o", "/usr/lib/libc.a"]))

    def test_the_escapes_of_make(self):
        text = "/t/my\\ dir/vertex: \\\n /a\\ b/libc.a \\\n /c\\#d/x$$y.o\n"
        self.assertEqual(components.linked(text), ("/t/my dir/vertex", ["/a b/libc.a", "/c#d/x$y.o"]))

    def test_what_is_no_such_list_is_refused(self):
        for text in ("", "\n", "/t/vertex:\n", "/t/vertex: \\\n\n", "no rule at all\n", "/t/vertex: \\\n lib/relative.a\n"):
            with self.subTest(text=text), self.assertRaises(components.Refused):
                components.linked(text)


class ALink(unittest.TestCase):
    """The check on files that only this test has."""

    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.top = pathlib.Path(scratch.name).resolve()
        self.target, self.toolchain, self.system = (self.top / name for name in ("target", "toolchain", "system"))
        for directory in (self.target, self.toolchain, self.system):
            directory.mkdir()
        self.owners = {}
        self.listing = {"schema": 1, "toolchain": "1.100.1", "components": [
            {"name": "Vertex", "from": "checkout", "licence": "MIT", "files": ["libvertex_cli-*.rlib", "symbols.o"], "texts": []},
            {"name": "glibc", "from": "package", "packages": ["libc6-dev"], "licence": "LGPL-2.1-or-later",
             "files": ["libc.a", "libm-2.*.a"], "texts": [
                 {"file": "licenses/glibc/COPYING.LIB"}, {"file": "licenses/glibc/LICENSES-2.39", "version": "2.39"},
                 {"file": "licenses/glibc/LICENSES-2.43", "version": "2.43"}]},
            {"name": "memchr", "from": "toolchain", "version": "2.8.3", "licence": "Unlicense OR MIT",
             "files": {"libmemchr-0123456789abcdef.rlib": digest(b"memchr")}, "texts": [{"file": "licenses/memchr/LICENSE-MIT"}]}]}
        self.files = [self.put(self.target / "release/libvertex_cli-00.rlib"), self.put(self.target / "rustcAb/symbols.o"),
                      self.of(LIBC, "libc.a"), self.of(LIBC, "libm-2.39.a"),
                      self.put(self.toolchain / "libmemchr-0123456789abcdef.rlib", b"memchr")]

    def put(self, path, data=b""):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)
        return str(path)

    def of(self, package, name):
        path = self.put(self.system / name)
        self.owners[path] = package
        return path

    def check(self, *more):
        return components.check([*self.files, *more], self.listing, self.target, self.toolchain, self.owners.get)

    def refused(self, *more):
        """The problems, one to a line."""
        with self.assertRaises(components.Refused) as caught:
            self.check(*more)
        return str(caught.exception).splitlines()

    def test_every_file_belongs_to_a_component(self):
        found = self.check()
        self.assertEqual([(one.name, one.version, one.licence, one.texts, one.files) for one in found], [
            ("Vertex", None, "MIT", (), ("libvertex_cli-00.rlib", "symbols.o")),
            ("glibc", "2.39-0ubuntu8.14", "LGPL-2.1-or-later",
             ("licenses/glibc/COPYING.LIB", "licenses/glibc/LICENSES-2.39"), ("libc.a", "libm-2.39.a")),
            ("memchr", "2.8.3", "Unlicense OR MIT", ("licenses/memchr/LICENSE-MIT",), ("libmemchr-0123456789abcdef.rlib",))])
        self.assertEqual([one.package for one in found], [None, LIBC, None])

    def test_an_archive_that_is_not_on_the_list(self):
        for case, path, reason in (
                ("another package's", self.of(ZLIB, "libz.a"), "the package zlib1g-dev is not on the list"),
                ("a listed name from another package", self.of(ZLIB, "elsewhere/libc.a"), "the package zlib1g-dev is not on the list"),
                ("another file of a listed package", self.of(LIBC, "libresolv.a"), "no component of the package libc6-dev has this file"),
                ("a listed name in another case", self.of(LIBC, "LIBC.A"), "no component of the package libc6-dev has this file"),
                ("a listed name of no package", self.put(self.system / "opt/libc.a"), "it belongs to no package"),
                ("a crate built with Vertex", self.put(self.target / "release/libserde-00.rlib"), "no component built in the checkout has this file"),
                ("another crate of the toolchain", self.put(self.toolchain / "libgetopts-0123456789abcdef.rlib"), "no component of the toolchain has this file"),
                ("another build of a listed crate", self.put(self.toolchain / "libmemchr-fedcba9876543210.rlib", b"memchr"), "no component of the toolchain has this file"),
                ("a name of Vertex's in the toolchain", self.put(self.toolchain / "symbols.o"), "no component of the toolchain has this file"),
                ("a listed archive in the wrong place", self.put(self.system / "libmemchr-0123456789abcdef.rlib", b"memchr"), "it belongs to no package")):
            with self.subTest(case):
                self.assertEqual(self.refused(path), [f"{path}: {reason}"])

    def test_a_listed_name_with_other_bytes(self):
        path = self.put(self.toolchain / "libmemchr-0123456789abcdef.rlib", b"other")
        self.assertEqual(self.refused(), [f"{path}: its SHA-256 is not the one on the list"])

    def test_every_problem_is_named_and_not_the_first_alone(self):
        one, two = self.of(ZLIB, "libz.a"), self.put(self.system / "libq.a")
        self.assertEqual(self.refused(one, two), [f"{one}: the package zlib1g-dev is not on the list", f"{two}: it belongs to no package"])

    def test_two_files_with_one_name(self):
        path = self.of(ZLIB, "elsewhere/libc.a")
        with self.assertRaises(components.Refused) as caught:  # the stranger comes first here, and the listed one after it
            components.check([path, *self.files], self.listing, self.target, self.toolchain, self.owners.get)
        self.assertEqual(str(caught.exception), f"{path}: the package zlib1g-dev is not on the list")

    def test_a_file_is_followed_to_where_it_is(self):
        link = self.system / "link.a"
        link.symlink_to(self.system / "libc.a")
        self.assertEqual(self.check(str(link))[1].files, ("libc.a", "libm-2.39.a"))

    def test_a_file_that_is_gone(self):
        path = str(self.system / "gone.a")
        self.assertEqual(self.refused(path), [f"{path}: it is not there"])

    def test_rustc_has_removed_its_own_objects_by_then(self):
        path = self.target / "rustcAb/symbols.o"
        path.unlink()
        self.assertEqual(self.check()[0].files, ("libvertex_cli-00.rlib", "symbols.o"))
        gone = self.target / "rustcAb/other.o"
        self.assertEqual(self.refused(str(gone)), [f"{gone}: no component built in the checkout has this file"])

    def test_a_component_that_gave_no_file_makes_the_list_wrong(self):
        self.files.pop()
        self.assertEqual(self.refused(), ["memchr: on the list, and no file of it was linked"])

    def test_a_c_library_whose_notices_are_not_there(self):
        newer = Package("libc6-dev", "2.44-1ubuntu1", "glibc", "2.44-1ubuntu1")
        self.owners = {path: newer for path in self.owners}
        self.assertEqual(self.refused(), ["glibc: no licence text on the list is for version 2.44"])

    def test_one_component_from_two_versions(self):
        self.owners[self.files[3]] = Package("libc6-dev", "2.43-2ubuntu2.9", "glibc", "2.43-2ubuntu2.9")
        self.assertEqual(self.refused(), ["glibc: its files are of 2.39-0ubuntu8.14 and 2.43-2ubuntu2.9"])


class UpstreamVersion(unittest.TestCase):
    def test_the_distributions_part_is_left_out(self):
        for version, upstream in (("2.39-0ubuntu8.14", "2.39"), ("13.3.0-6ubuntu2~24.04.2", "13.3.0"), ("1:1.3.dfsg-3.1ubuntu2", "1.3.dfsg"),
                                  ("2.39", "2.39"), ("1.0-rc-1", "1.0-rc")):
            with self.subTest(version):
                self.assertEqual(components.upstream(version), upstream)


class Steered(unittest.TestCase):
    """Review R136-10: the checkout itself and every directory above it."""

    def test_every_directory_from_the_checkout_upwards(self):
        with tempfile.TemporaryDirectory() as top, mock.patch.dict(os.environ, {"CARGO_HOME": f"{top}/none"}):
            root = pathlib.Path(top).resolve() / "a/b/checkout"
            root.mkdir(parents=True)
            recipe.unsteered(root)
            for directory in (root, *root.parents[:3]):
                for name in (".cargo/config.toml", ".cargo/config", "rust-toolchain.toml", "rust-toolchain"):
                    with self.subTest(directory=directory.name, name=name):
                        path = directory / name
                        path.parent.mkdir(exist_ok=True)
                        path.write_text("", encoding="utf-8")
                        with self.assertRaises(recipe.Failed) as caught:
                            recipe.unsteered(root)
                        self.assertEqual(str(caught.exception), f"{path}: it can steer the build, and is no part of the commit")
                        path.unlink()


class TheMaterials(unittest.TestCase):
    """docs/release/ as it is in this revision."""

    @classmethod
    def setUpClass(cls):
        cls.listing = json.loads((MATERIALS / "components.json").read_text(encoding="utf-8"))
        cls.components = cls.listing["components"]
        cls.texts = [text for one in cls.components for text in one["texts"]]

    def test_the_components_are_these(self):
        self.assertEqual([one["name"] for one in self.components], [
            "Vertex", "glibc", "GCC's runtime files", "Rust's standard library", "compiler_builtins", "addr2line", "adler2", "cfg-if", "gimli",
            "hashbrown", "libc", "memchr", "miniz_oxide", "object", "rustc-demangle"])

    def test_every_text_is_there_with_its_digest_and_its_source(self):
        for text in self.texts:
            with self.subTest(text["file"]):
                self.assertEqual(digest((MATERIALS / text["file"]).read_bytes()), text["sha256"])
                self.assertRegex(text["source"], r"\Ahttps?://\S+\Z")
                self.assertEqual("member" in text, "source_sha256" in text)

    def test_no_text_is_there_that_the_list_does_not_have(self):
        there = {str(path.relative_to(MATERIALS)) for path in (MATERIALS / "licenses").rglob("*") if path.is_file()}
        self.assertEqual(there - {"licenses/.gitattributes"}, {text["file"] for text in self.texts})

    def test_every_component_but_vertex_has_a_text(self):
        self.assertEqual([one["name"] for one in self.components if not one["texts"]], ["Vertex"])

    def test_the_notice_names_every_component_its_version_and_its_texts(self):
        notice = (MATERIALS / "NOTICE").read_text(encoding="utf-8")
        for one in self.components:
            with self.subTest(one["name"]):
                self.assertIn(one["name"], notice)
                if "version" in one:
                    self.assertRegex(notice, rf"(?m)^ *{re.escape(one['name'])},? {re.escape(one['version'])}(\s|$)")
                for text in one["texts"]:
                    self.assertIn(pathlib.PurePath(text["file"]).name, notice)

    def test_a_text_that_differs_by_version_is_there_for_each(self):
        kinds = {}
        for text in self.texts:
            if "version" in text:
                name = pathlib.PurePath(text["file"]).name
                self.assertTrue(name.endswith(f"-{text['version']}"), name)
                kinds.setdefault(text["version"], set()).add(name.removesuffix(f"-{text['version']}"))
        self.assertEqual(kinds, {"2.39": {"COPYING.LIB", "LICENSES"}, "2.43": {"COPYING.LIB", "LICENSES"}})
        glibc = [text for one in self.components if one["name"] == "glibc" for text in one["texts"]]
        self.assertEqual([text["file"] for text in glibc if "version" not in text], [])
        # Review R136-10: in 2.43's archive COPYING.LIB is a link, and whoever takes that member alone gets no text
        self.assertEqual({text["member"] for text in glibc}, {
            "glibc-2.39/COPYING.LIB", "glibc-2.39/LICENSES", "glibc-2.43/COPYING.LESSERv2", "glibc-2.43/LICENSES"})

    def test_the_pages_are_of_this_version(self):
        version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
        for page in ("VERIFY.md", "RELINK.md"):
            with self.subTest(page):
                self.assertEqual(set(re.findall(r"vertex-v(\d+\.\d+\.\d+)", (MATERIALS / page).read_text(encoding="utf-8"))), {version})

    def test_the_toolchain_is_the_one_that_ci_installs(self):
        workflow = (ROOT / ".github/workflows/ci.yml").read_text(encoding="utf-8")
        self.assertEqual(re.findall(r'RUST_TOOLCHAIN: "(.*)"', workflow), [self.listing["toolchain"]])

    def test_a_changed_or_a_missing_text_is_refused(self):
        with tempfile.TemporaryDirectory() as scratch:
            for name, change in (("changed", lambda path: path.write_bytes(b"other\n")), ("missing", lambda path: path.unlink())):
                copy = pathlib.Path(scratch) / name
                for text in self.texts:
                    path = copy / text["file"]
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes((MATERIALS / text["file"]).read_bytes())
                (copy / "components.json").write_text(json.dumps(self.listing), encoding="utf-8")
                self.assertEqual(components.read(copy), (self.listing, {
                    text["file"]: (MATERIALS / text["file"]).read_bytes() for text in self.texts}))
                change(copy / "licenses/memchr/LICENSE-MIT")
                with self.subTest(name), self.assertRaisesRegex(components.Refused, "licenses/memchr/LICENSE-MIT"):
                    components.read(copy)


class TheRealLink(unittest.TestCase):
    """The release build, linked once more with the linker's list switched on."""

    def test_every_component_of_it_is_on_the_list(self):
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            status = components.main()
        print(said.getvalue(), end="", flush=True)
        self.assertEqual(status, 0)
        lines = said.getvalue().splitlines()
        version = tomllib.loads((ROOT / "Cargo.toml").read_text(encoding="utf-8"))["workspace"]["package"]["version"]
        self.assertEqual(lines[0], f"component: Vertex {version}; MIT")
        self.assertEqual(sum(line.startswith("component: ") for line in lines), 15)
        self.assertEqual(sum(line.startswith("package: ") for line in lines), 2)
        self.assertRegex(lines[-1], r"\Alinked: 4\d files of 15 components, all on the list; sha-256 [0-9a-f]{64}\Z")


if __name__ == "__main__":
    unittest.main()
