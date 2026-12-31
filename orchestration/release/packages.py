"""What dpkg and apt say of the packages that linked files come from. Reads
only: it installs nothing, and `apt-get update` is for whoever wants the
answer of `offered` to be of today.
"""

import dataclasses
import os
import re
import subprocess


class Unknown(Exception):
    """dpkg or apt does not answer, or not in words that are known here."""


@dataclasses.dataclass(frozen=True)
class Package:
    """An installed package, and the source package that it was built from."""
    name: str
    version: str
    source: str
    source_version: str


def owner(path):
    """The installed package that the file `path` belongs to, or None."""
    code, said, error = _ask("dpkg-query", "-S", path)
    if code == 1 and "no path found matching" in error:
        return None
    owners = re.findall(rf"^([a-z0-9][a-z0-9.+-]*)(:[a-z0-9]+)?: {re.escape(path)}$", said, re.M)
    if code != 0 or len(owners) != 1:
        raise Unknown(f"dpkg-query -S {path} gives status {code} and says: {(said + error).strip()}")
    name, architecture = owners[0]
    fields = "${Package}\\t${Version}\\t${source:Package}\\t${source:Version}\\n"
    code, said, error = _ask("dpkg-query", "-W", "-f", fields, name + architecture)
    values = said.removesuffix("\n").split("\t")
    if code != 0 or len(values) != 4 or not all(values) or "\n" in said.removesuffix("\n"):
        raise Unknown(f"dpkg-query -W {name} gives status {code} and says: {(said + error).strip()}")
    return Package(*values)


def altered(package):
    """The files of the package that are not as it installed them, as
    `dpkg --verify` finds them: other bytes, or gone."""
    code, said, error = _ask("dpkg", "--verify", package.name)
    lines = said.splitlines()
    paths = [re.fullmatch(r"(?:\S{9}|missing) +(?:[a-z] )?(/.*)", line) for line in lines]
    if code not in (0, 1) or error or not all(paths) or (code == 1 and not lines):
        raise Unknown(f"dpkg --verify {package.name} gives status {code} and says: {(said + error).strip()}")
    return [path[1] for path in paths]


def offered(package):
    """The version that apt would install now, by the lists it has."""
    code, said, error = _ask("apt-cache", "policy", package.name)
    installed, candidate = (re.findall(rf"^  {word}: (\S+)$", said, re.M) for word in ("Installed", "Candidate"))
    if code != 0 or installed != [package.version] or len(candidate) != 1 or candidate == ["(none)"]:
        raise Unknown(f"apt-cache policy {package.name} gives status {code} and says: {(said + error).strip()}")
    return candidate[0]


def _ask(*command):
    try:
        done = subprocess.run(command, stdin=subprocess.DEVNULL, capture_output=True, text=True,
                              env={**os.environ, "LC_ALL": "C"}, timeout=60, check=False)
    except (OSError, subprocess.TimeoutExpired, UnicodeDecodeError) as reason:
        raise Unknown(f"{command[0]}: {reason}") from reason
    return done.returncode, done.stdout, done.stderr
