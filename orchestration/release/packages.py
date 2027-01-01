"""What dpkg and apt say of the packages that linked files come from. Reads
only: it installs nothing and fetches nothing. Run
`apt-get update --error-on=any` first: without that option it gives status 0
when a mirror cannot be reached, and leaves the old lists or none.
"""

import dataclasses
import datetime
import email.utils
import os
import pathlib
import re
import subprocess


# How far from now the date may lie that the archive signed into a list. It is
# the time of the last change in that pocket, and nothing says how long there
# may be none. By Ubuntu's snapshots noble-updates stood still for 74 hours
# from 2026-04-30, 19:25 UTC, and noble-security for 69 from 05-01, 0:59; in
# the other 55 weekends that review R136-7 looked at, neither did for 48. When
# one stands still for longer than this, `offered` gives no answer though apt
# fetched the list just now: then there is no release until something is
# published there.
OLDEST = datetime.timedelta(days=4)
POCKETS = ("updates", "security")
# The line of a version in the table of `apt-cache policy`
ENTRY = r" (?:\*\*\*|   ) {} -?\d+(?: \(phased \d+%\))?"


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


def offered(package, now=None):
    """The version that apt would install now, by the lists it has, or the
    installed one, or a newer one that apt knows and is told to leave.

    Unknown, when no repository offers the version that apt would install,
    and when the lists of the release's two pockets are not there or not of
    these days. Without lists apt names the installed version, from dpkg's
    own file, so its answer alone lets every version pass. The list of the
    release itself is not asked for its date: it never changes.

    Whose repository offers the version is not looked at, and neither is
    whether the two pockets' lists have this package at all. What stands
    against a foreign or an old one is materials.as_on_record."""
    code, said, error = _ask("apt-cache", "policy", package.name)
    installed, candidate = (re.findall(rf"^  {word}: (\S+)$", said, re.M) for word in ("Installed", "Candidate"))
    if code != 0 or installed != [package.version] or len(candidate) != 1 or candidate == ["(none)"]:
        raise Unknown(f"apt-cache policy {package.name} gives status {code} and says: {(said + error).strip()}")
    suites = _suites(said, candidate[0])
    if not suites:
        raise Unknown(f"no repository that apt knows offers {package.name} {candidate[0]}")
    dates = _signed_dates()
    for release in sorted({re.sub(r"-(updates|security|backports|proposed)\Z", "", suite) for suite in suites}):
        for name in (f"{release}-{pocket}" for pocket in POCKETS):
            _of_these_days(name, dates.get(name), now or datetime.datetime.now(datetime.timezone.utc))
    return _newest(said, package.version) if candidate[0] == package.version else candidate[0]


def _newest(said, newest):
    """The newest of `newest` and the versions in the table that `apt-cache
    policy` prints, whatever priority they have there."""
    for version in re.findall("^" + ENTRY.format(r"(\S+)") + "$", said, re.M):
        code, words, error = _ask("dpkg", "--compare-versions", version, "gt", newest)
        if code not in (0, 1) or words or error:
            raise Unknown(f"dpkg --compare-versions {version} gt {newest} gives status {code} and says: {(words + error).strip()}")
        newest = version if code == 0 else newest
    return newest


def _suites(said, version):
    """The suites from which a repository offers the version, by the table
    that `apt-cache policy` prints."""
    table = re.search("^" + ENTRY.format(re.escape(version)) + r"\n((?: {6,}.*\n?)*)", said, re.M)
    return set(re.findall(r"^ +-?\d+ \S+ (\S+)/\S+ \S+ Packages$", table[1], re.M)) if table else set()


def _signed_dates():
    """The dates that Ubuntu's archive signed into the lists that apt has, by
    the suite: the newest, when there are lists of a suite from two mirrors.
    apt keeps an InRelease file only once its signature holds. The file's own
    time is not looked at: it is the server's."""
    code, said, error = _ask("apt-config", "shell", "DIRECTORY", "Dir::State::lists/d")
    directory = re.fullmatch(r"DIRECTORY='(/.*)'\n", said)
    if code != 0 or directory is None:
        raise Unknown(f"apt-config gives status {code} and does not say where the lists are: {(said + error).strip()}")
    dates = {}
    for path in pathlib.Path(directory[1]).glob("*_InRelease"):
        fields = dict(re.findall(r"^(Origin|Suite|Date): (.*)$", path.read_text(encoding="utf-8", errors="replace"), re.M))
        date = _date(fields.get("Date", ""))
        if fields.get("Origin") == "Ubuntu" and "Suite" in fields and date:
            dates[fields["Suite"]] = max(date, dates.get(fields["Suite"], date))
    return dates


def _date(words):
    try:
        date = email.utils.parsedate_to_datetime(words)
    except (ValueError, TypeError):
        return None
    return date if date.tzinfo else date.replace(tzinfo=datetime.timezone.utc)


def _of_these_days(name, date, now):
    advice = "run `apt-get update --error-on=any`"
    if date is None:
        raise Unknown(f"apt has no list of {name} from Ubuntu: {advice}")
    if abs(now - date) > OLDEST:
        raise Unknown(f"apt's list of {name} is of {date:%Y-%m-%d %H:%M} UTC, more than {OLDEST.days} days from now: {advice}; "
                      f"if the date stays, nothing has been published in {name} since, and there is no release until something is")


def _ask(*command):
    try:
        done = subprocess.run(command, stdin=subprocess.DEVNULL, capture_output=True, text=True,
                              env={**os.environ, "LC_ALL": "C"}, timeout=60, check=False)
    except (OSError, subprocess.TimeoutExpired, UnicodeDecodeError) as reason:
        raise Unknown(f"{command[0]}: {reason}") from reason
    return done.returncode, done.stdout, done.stderr
