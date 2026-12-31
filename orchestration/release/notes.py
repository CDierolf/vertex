"""Fills the release's text, docs/release/release-notes.md, from the manifest.

A field is written {{NAME}}. NAME is the path to a string or a number in the
manifest, with dots, or `open_entries`: a list of the entries on the C
library's security that have no fix.
"""

import re

from components import Refused

GLIBC = "; glibc has fixed it, and Ubuntu has not taken the fix over"
FIELD = re.compile(r"(?<!\{)\{\{([^{}]*)\}\}(?!\})")


def filled(template, manifest):
    if re.search(r"\{\{|\}\}", FIELD.sub("", template)):
        raise Refused("release-notes.md: there are {{ or }} that belong to no field")
    return FIELD.sub(lambda field: _value(field[1], manifest), template)


def _value(name, manifest):
    if name == "open_entries":
        return _entries(manifest["c_library"]["open"])
    value = manifest
    for part in name.split("."):
        value = value.get(part) if isinstance(value, dict) else None
    if isinstance(value, bool) or not isinstance(value, (str, int)) or value == "":
        raise Refused(f"release-notes.md: {{{{{name}}}}}: the manifest has no such value")
    return str(value)


def _entries(entries):
    if entries is None:
        return "Nobody has asked: this version is not for a release."
    return "\n".join(f"- {one['id']}: {one['about']}{GLIBC if one['fixed_by_glibc'] else ''}; "
                     f"{'accepted: ' + one['accepted'] if one['accepted'] else 'not accepted'}" for one in entries) or "None."
