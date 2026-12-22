"""The escapes of the fixture files, and the characters that a line of the
compiler may not hold."""

import re

_ESCAPE = re.compile(r"\\x([0-9a-fA-F]{2})|\\([nrt])")
_NAMED = {"n": b"\n", "r": b"\r", "t": b"\t"}

# The table of section 6.2 of the specification, but for the backslash,
# which a message may hold.
_ESCAPED_RANGES = (
    (0x0000, 0x001F), (0x007F, 0x009F), (0x2028, 0x2029),
    (0x061C, 0x061C), (0x200E, 0x200F), (0x202A, 0x202E), (0x2066, 0x206F),
    (0x200B, 0x200D), (0x2060, 0x2064), (0xFEFF, 0xFEFF),
)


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


def shown(data, most=300):
    """Bytes as one printable line of a report."""
    cut = data[:most]
    return ascii(cut.decode("utf-8", errors="backslashreplace")) + (" ..." if len(data) > most else "")
