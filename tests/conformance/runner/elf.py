"""Reads an ELF file and says what is wrong with it.

The checks are those of `../README.md` ("ELF checks"). The numbers they ask
for are in `docs/architecture/compiler.md`, "x86-64 and ELF" and "Bootstrap
implementation contract": ELF64, little-endian, x86-64, ET_EXEC, 4096-byte
pages, no mapping both writable and executable, a PT_GNU_STACK that is not
executable, no interpreter and nothing dynamic. The language's specification
says nothing about the form of the executable.
"""

import struct

ET_EXEC, EM_X86_64 = 2, 62
PT_LOAD, PT_DYNAMIC, PT_INTERP, PT_GNU_STACK = 1, 2, 3, 0x6474E551
SHT_DYNAMIC = 6
EXECUTE, WRITE, READ = 1, 2, 4
PAGE = 4096
# The first address past what a program may map on x86-64 with four levels
# of page tables.
END_OF_ADDRESSES = 0x7FFFFFFFF000


def problems(data):
    """Every fault found in the ELF file `data`, in words."""
    if len(data) < 64 or data[:4] != b"\x7fELF":
        return ["not an ELF file"]
    if data[4:7] != b"\x02\x01\x01":
        return ["not a 64-bit little-endian ELF file of version 1"]
    header = struct.unpack_from("<HHIQQQIHHHHHH", data, 16)
    kind, machine, version, entry, table, sections, _, size, entry_size, count, section_size, section_count, _ = header
    found = []
    if machine != EM_X86_64:
        found.append(f"machine {machine}, expected {EM_X86_64} (x86-64)")
    if kind != ET_EXEC:
        found.append(f"type {kind}, expected {ET_EXEC} (ET_EXEC)")
    if version != 1 or size != 64:
        found.append(f"version {version} and a header of {size} bytes, expected 1 and 64")
    if entry_size != 56 or count == 0 or table + 56 * count > len(data):
        return found + ["the program headers are missing or not in the file"]
    segments = [struct.unpack_from("<IIQQQQQQ", data, table + 56 * i) for i in range(count)]
    return found + _segments(segments, entry, len(data)) + _sections(data, sections, section_size, section_count)


def _segments(segments, entry, length):
    found = []
    types = [segment[0] for segment in segments]
    if PT_INTERP in types:
        found.append("it has a PT_INTERP: it asks for an interpreter")
    if PT_DYNAMIC in types:
        found.append("it has a PT_DYNAMIC: it asks for dynamic linking")
    stacks = [segment for segment in segments if segment[0] == PT_GNU_STACK]
    if len(stacks) != 1 or stacks[0][1] & EXECUTE:
        found.append("it has no PT_GNU_STACK, or several, or one that makes the stack executable")
    for number, (kind, flags, offset, address, _, in_file, in_memory, align) in enumerate(segments):
        if in_file and offset + in_file > length:
            found.append(f"segment {number} goes past the end of the file")
        if kind == PT_LOAD:
            found += [f"segment {number} {fault}" for fault in
                      _load_faults(flags, offset, address, in_file, in_memory, align)]
    loads = [segment for segment in segments if segment[0] == PT_LOAD]
    for before, after in zip(loads, loads[1:]):
        if before[3] + before[6] > after[3]:
            found.append("the loadable segments overlap or are not in the order of their addresses")
    if not any(s[1] & EXECUTE and s[3] <= entry < s[3] + s[5] for s in loads):
        found.append(f"the entry {entry:#x} is not in an executable segment")
    return found


def _load_faults(flags, offset, address, in_file, in_memory, align):
    if flags & WRITE and flags & EXECUTE:
        yield "can be both written and executed"
    if not flags & READ or flags & ~(READ | WRITE | EXECUTE):
        yield f"has the flags {flags:#x}"
    if in_file > in_memory:
        yield "is larger in the file than in memory"
    if address + in_memory > END_OF_ADDRESSES:
        yield "goes past the addresses a program may use"
    if align < PAGE or align & (align - 1) or address % align != offset % align:
        yield f"at address {address:#x} and offset {offset:#x} does not fit its alignment {align:#x}"


def _sections(data, table, size, count):
    """No section is required; one that is there may not be dynamic."""
    if count == 0:
        return []
    if size != 64 or table + size * count > len(data):
        return ["the section headers are not in the file"]
    types = [struct.unpack_from("<I", data, table + size * i + 4)[0] for i in range(count)]
    return ["it has a dynamic section"] if SHT_DYNAMIC in types else []
