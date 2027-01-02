"""Fills the release's text, docs/release/release-notes.md, from the manifest.

A field is written {{NAME}}. NAME is the path to a string or a number in the
manifest, with dots, or `open_entries`: the passage on the entries on the C
library's security that have no fix.
"""

import re

from components import Refused

GLIBC = " glibc has fixed it, and Ubuntu has not taken the fix over."
FIELD = re.compile(r"(?<!\{)\{\{([^{}]*)\}\}(?!\})")


def filled(template, manifest):
    if re.search(r"\{\{|\}\}", FIELD.sub("", template)):
        raise Refused("release-notes.md: there are {{ or }} that belong to no field")
    return FIELD.sub(lambda field: _value(field[1], manifest), template)


def _value(name, manifest):
    if name == "open_entries":
        return _entries(manifest["c_library"]["open"], manifest["c_library"]["open_asked"])
    value = manifest
    for part in name.split("."):
        value = value.get(part) if isinstance(value, dict) else None
    if isinstance(value, bool) or not isinstance(value, (str, int)) or value == "":
        raise Refused(f"release-notes.md: {{{{{name}}}}}: the manifest has no such value")
    return str(value)


def _entries(entries, asked):
    """The release's text has to be true with entries, without, and for a
    version that nobody asked about, which a candidate can have."""
    if entries is None:
        return "Nobody has asked which entries on its security have no fix from Ubuntu: this version is not for a release."
    if not entries:
        return f"On {asked} there was no entry on its security without a fix from Ubuntu."
    lines = [f"- {one['id']}: {one['about']}.{GLIBC if one['fixed_by_glibc'] else ''} Assessment: {one['assessment']}. Accepted: {one['accepted'] or 'no'}" for one in entries]
    return (f"These entries on its security had no fix from Ubuntu on {asked}. Each line says two things that stand apart: this project's own assessment "
            "of the entry for this executable, and whether the project's owner accepted it: by its name, on the day given, and for the assessment shown here:\n\n" + "\n".join(lines))
