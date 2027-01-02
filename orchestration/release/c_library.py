"""Asks OSV whether a version of the C library has entries on its security
that block a release: an entry that is not on record, one without an
assessment, one that the owner has not accepted, and one that has a fix.

    python3 -I orchestration/release/c_library.py [--rehearsal] [VERSION]

VERSION is the one that a release has linked; without it, the installed one.
With --rehearsal, an entry that is on record as not accepted is printed and
does not stop it. Whatever else stops it stops a rehearsal too.
An entry for which the distribution has a fix is refused, accepted or not:
what was accepted is that there was none. So is an entry on record that OSV
does not return for the version: an answer that lacks what is known is not
taken for good news. When OSV is right, a reviewed change takes it off the
record. An entry that OSV leaves out and that nobody has put on record is
not noticed.
docs/release/c-library.json has two things of each entry, and they stand
apart. The assessment is this project's own, and technical. The acceptance of
the risk is the owner's, by the entry's name; it may come together with the
approval of a release, and never from silence or a general instruction. One
without an assessment counts for nothing. So does one that was given when the
entry's `about`, its assessment or its `fixed_by_glibc` was another, or that
has no day, or not the entry's name in one line of words: the line says which.
What an assessment comes to for one executable is for its candidate to show:
candidate.py.
The answer is OSV's of this moment: it does not show that there is no defect.

The daily look reads what is refused: the first line on standard error is
`c-library: refused:`, and each line after it is one finding. It tells the
owner of a line that it has not told before, so a line has to change when
what it is about does: it names the versions with a fix, on record or not.
It knows three kinds by how they begin, after the entry's name, one word:
`OSV has it for glibc`, `there is a fix for it in` and `not accepted:`.

Exit status:
  0  OSV has the entries on record, all accepted, and no other
  1  refused: it has one that is not on record, or is not assessed or not
     accepted, or has a fix by now; or it lacks one that is on record; or the
     version is not on record
  2  nothing can be said: no answer, or none that can be read. OSV says "no
     entry" of a package that it does not know, too. So it is asked about
     version 0 as well, and with no entry for that one its answer counts for
     nothing
  64 usage
"""

import http.client
import json
import pathlib
import re
import sys
import urllib.request

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import materials  # noqa: E402  (Python runs with -I, which leaves this directory out)
import packages  # noqa: E402
from components import Refused  # noqa: E402

USAGE = "usage: python3 -I orchestration/release/c_library.py [--rehearsal] [VERSION]"
SECONDS, PAGES = 60, 20


class NoAnswer(Exception):
    """Nothing can be said."""


def check(version, rehearsal=False):
    """Refuses, or returns what there is to say of the version, and how many
    entries are not accepted."""
    known, entry = materials.record(), materials.of_version(version)
    if entry["ecosystem"] is None:
        raise NoAnswer(f"the record names no place to ask about glibc {version}: it is not for a release")
    ask = {"name": known["source"], "ecosystem": entry["ecosystem"]}
    if not reported(known["osv"], "0", ask):
        raise NoAnswer(f"OSV has no entry on version 0 of {ask['name']} in {ask['ecosystem']}, so it does not know the package")
    there, on_record = reported(known["osv"], version, ask), {one["id"]: one for one in entry["open"]}
    fixed = {name: f"there is a fix for it in {', '.join(sorted(versions))}" for name, versions in there.items() if versions}
    problems = [f"{name}: OSV has it for glibc {version}, and it is not on record" + (f"; {fixed[name]}" if name in fixed else "")
                for name in sorted(set(there) - set(on_record))]
    problems += [f"{name}: {fixed[name]}" for name in on_record if name in fixed]
    problems += [f"{name}: on record, and OSV does not return it for glibc {version}" for name in on_record if name not in there]
    bare = {name for name, one in on_record.items() if materials.not_assessed(one)}
    problems += [f"{name}: not accepted: {materials.not_assessed(one)}" for name, one in on_record.items() if name in bare]
    given = {name: materials.acceptance(one) for name, one in on_record.items() if name not in bare}
    waiting = [f"{name}: not accepted: {_today(on_record[name], why)}" for name, (words, why) in given.items() if name in there and not words]
    if problems or (waiting and not rehearsal):
        raise Refused("\n".join(problems + ([] if rehearsal else waiting)))
    return waiting + [f"{name}: accepted: {words}. Assessment: {on_record[name]['assessment']['result']}" for name, (words, _) in given.items() if words], len(waiting)


def _today(one, why):
    """What there is to accept. When an acceptance is there and does not count,
    the line says why, and has all that one is given for."""
    line = f"{one['about']}. Assessment: {one['assessment']['result']}"
    if not why:
        return line
    return f"{why}. Today: {line}. A candidate shows: {one['assessment']['a_candidate_shows'] or 'nothing'}. Fixed by glibc: {one['fixed_by_glibc'] or 'no'}"


def reported(url, version, package):
    """The names of OSV's entries on one version of a package, and for each
    the versions that have a fix."""
    found, question = {}, {"version": version, "package": package}
    for _ in range(PAGES):
        request = urllib.request.Request(url, json.dumps(question).encode(), {"Content-Type": "application/json"})
        try:
            with urllib.request.urlopen(request, timeout=SECONDS) as answer:
                said = json.load(answer)
            if other := set(said) - {"vulns", "next_page_token"}:
                raise ValueError(f"fields that are not known: {', '.join(sorted(other))}")
            for one in said.get("vulns", []):
                names, fixes = _names(one), _fixes(one, package)
                if strange := [word for word in (*names, *fixes) if not re.fullmatch(r"\S+", word)]:
                    raise ValueError(f"not one word: {strange[0]!r}")
                for name in names:
                    found.setdefault(name, set()).update(fixes)
        except (OSError, http.client.HTTPException, ValueError, TypeError, AttributeError, KeyError) as reason:
            raise NoAnswer(f"{url}: {type(reason).__name__}: {reason}") from reason
        if not said.get("next_page_token"):
            return found
        question = {**question, "page_token": said["next_page_token"]}
    raise NoAnswer(f"{url}: more than {PAGES} pages")


def _names(one):
    """An entry's CVE numbers, or its own name when it has none. A notice of
    Ubuntu's (USN) has an entry of its own, and names the CVEs it is about."""
    said = [one["id"], *one.get("upstream", []), *one.get("aliases", [])]
    return {name.removeprefix("UBUNTU-") for name in said if name.removeprefix("UBUNTU-").startswith("CVE-")} or {one["id"]}


def _fixes(one, package):
    """The versions of this very package and release that an entry calls fixed."""
    return {event["fixed"] for affected in one.get("affected", []) if affected["package"].items() >= package.items()
            for listed in affected.get("ranges", []) for event in listed["events"] if "fixed" in event}


def main():
    rehearsal = sys.argv[1:2] == ["--rehearsal"]
    words = sys.argv[2 if rehearsal else 1:]
    if len(words) > 1 or any(not word or word.startswith("-") for word in words):
        print(USAGE, file=sys.stderr)
        return 64
    try:
        version = words[0] if words else materials.installed().source_version
        lines, waiting = check(version, rehearsal)
    except (Refused, packages.Unknown) as reason:
        print(f"c-library: refused:\n{reason}", file=sys.stderr)
        return 1
    except (NoAnswer, OSError) as reason:
        print(f"c-library: nothing can be said: {reason}", file=sys.stderr)
        return 2
    end = f"those on record. Not accepted: {waiting}. A release stops here, and a rehearsal goes on" if waiting else "those accepted on record"
    for line in (*lines, f"glibc {version}: OSV has no entry but {end}"):
        print(f"c-library: {line}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
