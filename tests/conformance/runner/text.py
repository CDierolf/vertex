"""The escapes of the fixture files, and the characters that a line of the
compiler may not hold."""

import re

_ESCAPE = re.compile(r"\\x([0-9a-fA-F]{2})|\\([nrt])")
_NAMED = {"n": b"\n", "r": b"\r", "t": b"\t"}

# What rules 1 and 2 of section 6.2 of the specification write.
_WRITTEN = re.compile(rb"\\u\{[0-9a-f]+\}|\\x\{[0-9a-f]{2}\}")
# The table of section 6.2 of the specification, but for the backslash,
# which a message may hold.
_ESCAPED_RANGES = (
    (0x0000, 0x001F), (0x007F, 0x009F), (0x2028, 0x2029),
    (0x061C, 0x061C), (0x200E, 0x200F), (0x202A, 0x202E), (0x2066, 0x206F),
    (0x200B, 0x200D), (0x2060, 0x2064), (0xFEFF, 0xFEFF),
)
# For `str.translate`: takes those away but for the line feed, and with them the
# backslash and U+FFFD, which often stands for a byte that is not UTF-8.
_LEFT_OUT = dict.fromkeys([c for low, high in _ESCAPED_RANGES for c in range(low, high + 1) if c != 0x0A] + [0x5C, 0xFFFD])


def unescape(text):
    """The bytes of a value: `\\xHH`, `\\n`, `\\r` and `\\t` stand for bytes,
    and every other backslash for itself."""
    out = bytearray()
    end = 0
    for match in _ESCAPE.finditer(text):
        out += text[end:match.start()].encode("utf-8")
        out += bytes([int(match[1], 16)]) if match[1] else _NAMED[match[2]]
        end = match.end()
    return bytes(out + text[end:].encode("utf-8"))


def repeated(value):
    """The bytes of `COUNT x TEXT`."""
    count, separator, text = value.partition(" x ")
    if not separator or not count.isascii() or not count.isdigit():
        raise ValueError(f"not `COUNT x TEXT`: {value!r}")
    return int(count) * unescape(text)


def unescaped_characters(written):
    """The characters of the table that stand in what the compiler wrote,
    the line feeds that end its lines aside."""
    present = set(written.decode("utf-8", errors="replace")) - {"\n"}
    return sorted(c for c in present if any(low <= ord(c) <= high for low, high in _ESCAPED_RANGES))


def has_raw_byte(written, argument):
    """Whether what the compiler wrote has, as it is, one of the argument's
    bytes that rule 1 of section 6.2 escapes: those that are not part of a
    well-formed UTF-8 sequence, here or there."""
    escaped = _malformed(argument)
    return bool(escaped) and not escaped.isdisjoint(_malformed(written))


def _malformed(data):
    """The bytes that are not part of a well-formed UTF-8 sequence, each as
    the lone surrogate that Python decodes it to."""
    return {c for c in set(data.decode("utf-8", errors="surrogateescape")) if "\udc80" <= c <= "\udcff"}


def has_raw_line_feed(written, argument):
    """Whether what the compiler wrote quotes the argument with one of its
    line feeds as it is. How many lines a compiler writes is its own affair,
    so a line feed is the argument's only where the text before it ends with
    the argument's line before its own, and the text after it begins with the
    argument's line after it. The characters to be escaped, raw or as rules 1
    and 2 write them, the backslash and U+FFFD are left out of the comparison.
    One that the argument begins or ends with is not told from the end of a
    line; and one is missed in an argument that is quoted in part, that has
    anything else put into its text on those lines, such as an indentation, or
    that has another character spelled wrongly there."""
    if b"\n" not in argument:
        return False
    lines = _plain(_WRITTEN.sub(b"", written))
    parts = _plain(argument).split("\n")
    return any(before and after and f"{before}\n{after}" in lines for before, after in zip(parts, parts[1:]))


def _plain(data):
    """The characters that every compiler writes as they are, and the line
    feeds."""
    return data.decode("utf-8", errors="ignore").translate(_LEFT_OUT)


def shown(data, most=300):
    """Bytes as one printable line of a report."""
    cut = data[:most]
    return ascii(cut.decode("utf-8", errors="backslashreplace")) + (" ..." if len(data) > most else "")
