#!/usr/bin/env python3
"""Throwaway feasibility probe for the proposed Vertex v0.1 executable shape.

NOT compiler source. It hand-writes a few tiny static ELF64 files (no assembler,
linker or libc) to observe how THIS host's kernel treats the layout proposed in
docs/architecture/compiler.md, so the architecture review cites observations
instead of assumptions. Linux x86-64 only.

Usage: elf_probe.py <empty-output-dir>
"""
import os
import signal
import struct
import subprocess
import sys
import time

BASE = 0x400000
PAGE = 0x1000
EHDR_SIZE, PHDR_SIZE = 64, 56
PT_LOAD, PT_GNU_STACK = 1, 0x6474E551
PF_X, PF_W, PF_R = 1, 2, 4

# _start: call main ; mov edi, eax ; mov eax, 231 (exit_group) ; syscall
START = bytes.fromhex("e809000000" "89c7" "b8e7000000" "0f05")
EXIT_GROUP_EAX = bytes.fromhex("89c7" "b8e7000000" "0f05")

MAINS = {
    # mov eax, 120 ; ret
    "ret120": bytes.fromhex("b878000000" "c3"),
    # mov rax, -1 ; ret
    "ret_minus1": bytes.fromhex("48c7c0ffffffff" "c3"),
    # mov eax, 1 ; cqo ; xor ecx, ecx ; idiv rcx ; ret
    "div_zero": bytes.fromhex("b801000000" "4899" "31c9" "48f7f9" "c3"),
    # mov rax, INT64_MIN ; cqo ; mov rcx, -1 ; idiv rcx ; ret
    "min_div_minus1": bytes.fromhex(
        "48b80000000000000080" "4899" "48c7c1ffffffff" "48f7f9" "c3"),
    # same operands; the remainder also comes from idiv, so it faults too
    "min_rem_minus1": bytes.fromhex(
        "48b80000000000000080" "4899" "48c7c1ffffffff" "48f7f9" "4889d0" "c3"),
    # mov eax, 34 (pause) ; syscall ; xor eax, eax ; ret
    "pause": bytes.fromhex("b822000000" "0f05" "31c0" "c3"),
}


def phdr(p_type, flags, offset, vaddr, filesz, memsz, align):
    return struct.pack("<IIQQQQQQ", p_type, flags, offset, vaddr, vaddr,
                       filesz, memsz, align)


def build(code, layout, gnu_stack):
    """layout 'one': single R+X PT_LOAD over headers+code.
    layout 'two': R PT_LOAD for headers, separate page-aligned R+X PT_LOAD."""
    phnum = (1 if layout == "one" else 2) + (1 if gnu_stack else 0)
    headers_size = EHDR_SIZE + phnum * PHDR_SIZE
    if layout == "one":
        code_off = headers_size
        phdrs = phdr(PT_LOAD, PF_R | PF_X, 0, BASE,
                     code_off + len(code), code_off + len(code), PAGE)
    else:
        code_off = PAGE
        phdrs = phdr(PT_LOAD, PF_R, 0, BASE, headers_size, headers_size, PAGE)
        phdrs += phdr(PT_LOAD, PF_R | PF_X, code_off, BASE + code_off,
                      len(code), len(code), PAGE)
    if gnu_stack:
        phdrs += phdr(PT_GNU_STACK, PF_R | PF_W, 0, 0, 0, 0, 16)
    ident = b"\x7fELF" + bytes([2, 1, 1, 0]) + bytes(8)
    ehdr = ident + struct.pack("<HHIQQQIHHHHHH", 2, 62, 1, BASE + code_off,
                               EHDR_SIZE, 0, 0, EHDR_SIZE, PHDR_SIZE, phnum,
                               0, 0, 0)
    image = ehdr + phdrs
    return image + bytes(code_off - len(image)) + code


def describe(returncode):
    if returncode < 0:
        return f"killed by {signal.Signals(-returncode).name}"
    return f"exit status {returncode}"


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    print(f"host: {os.uname().sysname} {os.uname().release} {os.uname().machine}")
    for name in ("ret120", "ret_minus1", "div_zero", "min_div_minus1",
                 "min_rem_minus1"):
        for layout in ("one", "two"):
            path = os.path.join(out, f"{name}-{layout}")
            image = build(START + MAINS[name], layout, gnu_stack=True)
            with open(path, "wb") as f:
                f.write(image)
            os.chmod(path, 0o755)
            again = build(START + MAINS[name], layout, gnu_stack=True)
            rc = subprocess.run([path]).returncode
            print(f"{name:16} layout={layout} size={len(image):5} "
                  f"deterministic={image == again} -> {describe(rc)}")
    for gnu_stack in (True, False):
        path = os.path.join(out, f"pause-stack{int(gnu_stack)}")
        with open(path, "wb") as f:
            f.write(build(START + MAINS["pause"], "two", gnu_stack))
        os.chmod(path, 0o755)
        proc = subprocess.Popen([path])
        time.sleep(0.2)
        with open(f"/proc/{proc.pid}/maps") as f:
            maps = f.read()
        proc.kill()
        proc.wait()
        print(f"--- /proc/PID/maps, layout=two, PT_GNU_STACK={gnu_stack}")
        print(maps, end="")


if __name__ == "__main__":
    main()
