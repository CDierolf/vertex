# ADR-0017 — The entry point of the statically linked command: X3's exception for `unsafe` amended for one `global_asm!`
Status: Proposed: the amendment of ADR-0011 X3 that ADR-0015's option A needs (question 4). One answer, U1. Nothing is implemented, and only an accepted record binds.

Date: 2026-12-22 (proposed)
Authors: Claude (Claude Code; implementer agent; task VTX-035, its first step)
Reviewers: none yet
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the first row of `.claude/skills/vertex-rfc/SKILL.md`: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of the record, and the owner told, who may overrule it. X3 is a first-row answer about a security boundary, and this narrows one of its rules (ADR-0011, line 431).
- That an ADR is enough, and not an RFC, is ADR-0015's question 4, answered by ChatGPT under the owner's delegation. The answer also asks for an exact-head cross-vendor review, and for an acceptance separate from the implementation (ADR-0015, line 356). It covers this amendment only.

Decision evidence (PR and reviewed SHA): none yet. This record rests on ADR-0015 as accepted, which is not on `main` at `b1644a4`: pull request #118 accepts it. So this record is put forward only once #118 has merged.
Supersedes: none. U1, once accepted, amends ADR-0011 X3 as ADR-0012's W4 amends it: item 2 of its check in words, what item 1 compares, and eighteen sentences ("What X3 then reads"). ADR-0010 is not edited.

**Citations.** Lines of ADR-0010, ADR-0011, ADR-0012, the code and the harness are those of `main` at `b1644a4`. Lines of ADR-0015 are those of `065698d`, the head of #118 when this was written. V-numbers are ADR-0015's measurements. "The prototype" is the entry as first built, and "nb" is the form ADR-0015's condition 4 takes, the prototype with `O_NONBLOCK` (V2a).

## Question
May the crate `vertex-xfsz` hold, besides what X3 allows today, one `global_asm!` item, the entry point of the statically linked command, which the kernel enters before the C library's start; and if so, on what terms and by what argument is it sound?

## Context
- **What is decided.** v0.1's command is linked statically, with an entry point of its own that acts only in secure-execution mode, by the owner's answer to question 1 (ADR-0015, "The answers"). This record does not reopen that. It supplies what condition 3 asks for (line 257): X3 amended for items 1 and 2, `global_asm` counted by name as an unsafe item, and the entry's safety argument.
- **Why the entry must be assembly in this crate.** Only code that runs before the C library's start reaches issue #78 (ADR-0015, line 24), and nothing is relocated and no thread-local storage exists then. rustc's `unsafe_code` lint reports `global_asm!`, "using this macro is unsafe even though it does not need an `unsafe` block" (V7a). So it compiles only where `unsafe_code` may be allowed, which is the module `linux` of this crate.
- **What refuses it today.** With the entry in `lib.rs`, the test of the sources fails with exactly two findings, and every other rule passes (V7, lines 182 to 184): item 1, "`tools/cli/xfsz/src/lib.rs`: not the pinned text, byte for byte", and item 2, "`tools/cli/xfsz/src/lib.rs:353`: `global_asm`". V7 ran the test at `48a93d9` on the prototype. Not run on nb, which adds no name to the prototype.
- **What X3's count does not see.** The entry adds no keyword `unsafe`: nine before and after (V7, line 186). Unless `global_asm` is counted by its name, X3 would call the crate unchanged when it has gained a tenth unsafe item.

## Requirements
1. **The narrowest exception that lets the measured entry in.** One item, in one file, whose every byte is pinned.
2. **Every other rule of X3 stands**, and the test of the sources still guards it.
3. **Each step of the entry is argued sound, and its failure said**, a failing `fcntl(F_SETFL)` included (ADR-0015, conditions 3 and 4). What is argued is not called measured.
4. **Every sentence the amendment makes false is listed**, with what it then reads.

## Alternatives
Each against `PILLARS.md`'s order: security and correctness, performance, developer experience, maintainability, independence. None differs in performance: each gives the same instructions.

**(a) `global_asm!`, allowed once and counted by name.** Recommended.
- Security: one refused name is allowed, once, in the file whose every byte item 1 pins. It is the form that was built and measured (V1 to V8, V2a). rustc, Miri and the test check nothing inside the assembly, so review alone stands behind it.
- Maintainability: one name moves from "nowhere" to "once, in the exception".

**(b) A naked function**, `#[unsafe(naked)]` with one `naked_asm!`. The pinned toolchain has it: CI pins 1.100.1 (`.github/workflows/ci.yml`, line 31), whose `rustc --explain E0787` gives the form without a feature gate.
- Security: the count of the keyword would see it, which is its one advantage. The body is the same assembly, and nothing more of it is checked: E0787 asks for "a single `naked_asm!` assembly block". Its signature would state a calling convention that the kernel does not follow when it enters the process.
- It opens more of X3, not less. `-e` needs a fixed symbol name, so the function needs `no_mangle` or `export_name`. Three refused or counted names would move: `naked_asm`, one of those two, and `unsafe`, from nine to eleven.
- Not built, so ADR-0015's measurements would have to be made for it.

**(c) An assembly source of its own, assembled by the release recipe** and given to the linker.
- Security: the weakest. X3's words would stand while the program gained code that no rule sees. The test reads `.rs` files and manifests, and no lint of rustc sees an object file. ADR-0011 names this route as what the test cannot stop: "a linker argument can bring in code with none" (line 450).
- Developer experience and maintainability: the recipe assembles and links a second source, whose pin would be a new rule.
- Independence: the build would need an assembler besides the toolchain.
- Not built.

**(d) Allow `global_asm` in the exception without a count.** Item 1 would still pin the text. But the claim that X3 lists what the crate holds would be false in number, and ADR-0015's condition 3 asks for the count.

`PILLARS.md` line 17 says "Prefer audited dependencies over unsafe reinvention". No crate was looked for: the harness allows none (`.claude/skills/vertex-task/SKILL.md`, line 22).

## Decision
**Proposed: (a), as U1.**

### U1 — X3's exception for the entry
**Status:** Proposed. First row.

X3, as ADR-0012's W4 amends it, also allows this, and nothing more:

> The crate `vertex-xfsz` may hold one `global_asm!` item, the entry point of the statically linked command.
> 1. **Where.** It stands once, in `tools/cli/xfsz/src/lib.rs`, in the module `linux`, behind `#[cfg(target_feature = "crt-static")]`. `global_asm` occurs in no other source.
> 2. **What it holds.** It defines one global symbol, `vertex_entry`, which is hidden, in the section `.text.vertex_entry`, and its constant strings in `.rodata.vertex_entry`. It puts nothing in any other section, and names one symbol that it does not define, the C library's `_start`. Its template is string literals written in that file, with no operand and no macro among them, `include_str!` and `concat!` included, so that the pinned text holds every byte of it.
> 3. **What it does.** Where the kernel does not give `AT_SECURE` a nonzero value, it makes no system call and goes on to `_start`. Where it does, it makes only the system calls ADR-0017 lists, on the descriptors ADR-0017 lists. Any other call, any other memory it touches and any other symbol is an amendment of X3 of its own.
> 4. **How it is counted.** It is an unsafe item, counted by the name `global_asm`, since the keyword `unsafe` does not occur in it. The crate then holds ten: nine by the keyword and this one.
> 5. **What it does not allow.** No build flag, Cargo configuration, build script or toolchain file. The flags that make the entry the ELF entry point live in the release recipe (ADR-0015, question 3), and the amendment of pull request #66 (ADR-0011, lines 464 to 472) binds the recipe's steps in `orchestration/checks.sh` and CI as it binds the others.

**Item 1 of the check** keeps its words. What it compares changes: the test's copy of `tools/cli/xfsz/src/lib.rs`, today 340 lines with SHA-256 `6728e335185db5383fe52f207e2417b932bf3d077a271825b31883ab11f98f34`, becomes the file that "The pinned text" below gives, 498 lines and 19,633 bytes, with SHA-256 `172a5e8f23d06d857c05a922b351d7b14d83f5ac39702c920f1b22ab37025f82`. The manifest and the test's copy of it do not change. Its description (line 3) names the start and the call, not the entry, which leaves it incomplete and not false.

**Item 2 of the check**, line 352, reads: "The identifier `global_asm` occurs only in the exception, once, for the entry of the statically linked command (ADR-0017). The identifiers `asm`, `naked_asm`, `include` and `macro_export` occur nowhere, in any position: not as a macro's name, an alias, a re-export or a path segment. This is the reviewer of `69c8895`'s rule (J1)." The counts of W4 stay: `unsafe` nine times, `unsafe_code` once and `link_section` once, in the exception only, and `no_mangle` and `export_name` nowhere (ADR-0012, line 900).

**Items 3, 4, 5, 6 and 7** are unchanged, and so is "Any other `unsafe` needs a decision of its own" (line 746).

### How the test of the sources changes
In words; the implementing step writes the code, its probes first.
- `source_rules/pinned.rs`: the copy of `lib.rs` becomes the text below, and the module comment says that ADR-0017 adds the entry to W4's text.
- `source_rules/rules.rs`: `global_asm` leaves the list of names that occur nowhere, which then holds six, and joins the list of names counted in the exception, with the count 1. The doc comments of the two rules say so.
- In any other source `global_asm` is still refused, bare, as `r#global_asm`, in a `use` or as an alias. The finding comes from the counting rule ("`global_asm`, 1 time(s) here, 0 allowed") and no longer from the list. So the two cases of `rules_tests.rs` that hold `global_asm` (lines 134 and 135) expect that rule's name.
- `rules_start_tests.rs`: the test of the counts in the pinned text gains `global_asm`, once, on line 363, and its line numbers move by eight: `unsafe` on 189, 209, 227, 242, 275, 302, 315, 331 and 339, `unsafe_code` on 152 and `link_section` on 209.
- New probes, each written first and refused by the changed test: a second `global_asm!` in the exception; one in `tools/cli/src/main.rs`; one in `compiler/lib.rs` through an alias; the exception's own with `include_str!` for its template; and `asm!` or `naked_asm!` in the exception.
- `unsafe_exception.rs`: the header's words on item 2 (lines 7 to 12).
- No rule reads the `cfg`, the module or the symbols' names, which stand in string literals that the test sets aside. Item 1's copy alone holds them.

### The pinned text
This change to `tools/cli/xfsz/src/lib.rs` at `b1644a4` (blob `e972d3a4`) gives it. To check it, from the repository's root:

```sh
sed -n '/^```diff$/,/^```$/p' docs/decisions/0017-secure-execution-entry.md | sed '1d;$d' | git apply
sha256sum tools/cli/xfsz/src/lib.rs
```

It is nb's text with other comments: every line of it that is not blank and not a comment, 327 lines, is the same, in the same order, in the file nb was built from (`VTX-030-entry.patch`, then `VTX-030-entry-nb.patch`, both in `docs/handoffs/evidence/`). `rustfmt --check --edition 2024` (1.100.1) passes it. This text itself was not compiled. A byte that differs, in the implementing step, is an amendment of U1.

```diff
--- a/tools/cli/xfsz/src/lib.rs
+++ b/tools/cli/xfsz/src/lib.rs
@@ -1,5 +1,7 @@
 //! The one crate of the workspace that may use `unsafe` (ADR-0011 X3, as
-//! amended by ADR-0012): the call that ignores SIGXFSZ, and the start of the
-//! `vertex` command, which runs before the Rust runtime's.
+//! amended by ADR-0012 and ADR-0017): the call that ignores SIGXFSZ, the
+//! start of the `vertex` command, which runs before the Rust runtime's, and
+//! the entry point of the statically linked command, which runs before the
+//! C library's start.
 //!
 //! Before `main`, the Rust runtime asks `poll` which of descriptors 0, 1 and
@@ -20,4 +22,10 @@
 //! - when that cannot be done either, it ends the process with status 2,
 //!   after one line on standard error if standard error is usable.
+//!
+//! The entry, `vertex_entry`, is compiled only with `crt-static`, and runs
+//! only in an executable linked with `-e vertex_entry`. In secure-execution
+//! mode it puts a file on each of descriptors 0, 1 and 2 that is closed,
+//! before the C library's start looks at them (issue #78). In any other it
+//! makes no system call and goes on to that start.

 /// Ignores SIGXFSZ, as the Rust runtime ignores SIGPIPE before `main` (ADR-0011).
@@ -140,5 +148,5 @@

 /// The foreign calls and the entry in `.init_array`, each behind a safe
-/// function or type.
+/// function or type, and the entry point of the statically linked command.
 #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
 #[allow(unsafe_code)]
@@ -338,3 +346,153 @@
         }
     }
+
+    // The entry point of the statically linked command (ADR-0017; issue
+    // #78). The kernel enters the process here, before the C library's
+    // start. In secure-execution mode that start opens a file of its own on
+    // a closed descriptor 0, 1 or 2, and stops the process at `hlt` when it
+    // cannot. So where `AT_SECURE` is set, each of the three that
+    // `fcntl(F_GETFD)` finds closed gets `/dev/null` here, or else an epoll
+    // descriptor; where neither can be put on it, the process ends with
+    // status 2, after one line where standard error was not closed. Then,
+    // and at once where `AT_SECURE` is not set, it jumps to the C library's
+    // `_start` with the stack pointer and `rdx` as the kernel left them.
+    //
+    // SAFETY: see "The entry's safety argument" (ADR-0017). Only system
+    // calls: no relocation, no thread-local storage and no IFUNC is ready.
+    #[cfg(target_feature = "crt-static")]
+    std::arch::global_asm!(
+        ".pushsection .text.vertex_entry,\"ax\",@progbits",
+        ".globl vertex_entry",
+        ".hidden vertex_entry",
+        ".type vertex_entry,@function",
+        "vertex_entry:",
+        "    mov r12, rdx",
+        "    mov r13, rsp",
+        // argc, argv and its null, envp and its null, then the vector.
+        "    mov rcx, qword ptr [rsp]",
+        "    lea rsi, [rsp + 8*rcx + 16]",
+        ".Lvx_env:",
+        "    mov rax, qword ptr [rsi]",
+        "    add rsi, 8",
+        "    test rax, rax",
+        "    jnz .Lvx_env",
+        ".Lvx_aux:",
+        "    mov rax, qword ptr [rsi]",
+        "    test rax, rax",
+        "    jz .Lvx_go",
+        "    cmp rax, 23",
+        "    je .Lvx_secure",
+        "    add rsi, 16",
+        "    jmp .Lvx_aux",
+        ".Lvx_secure:",
+        "    cmp qword ptr [rsi + 8], 0",
+        "    je .Lvx_go",
+        // r14: bit N set where fcntl(N, F_GETFD) gives EBADF.
+        "    xor ebx, ebx",
+        "    xor r14d, r14d",
+        ".Lvx_ask:",
+        "    mov eax, 72",
+        "    mov edi, ebx",
+        "    mov esi, 1",
+        "    syscall",
+        "    cmp rax, -9",
+        "    jne .Lvx_asked",
+        "    bts r14d, ebx",
+        ".Lvx_asked:",
+        "    inc ebx",
+        "    cmp ebx, 3",
+        "    jb .Lvx_ask",
+        // Each closed one, lowest first, so that each lands on its number.
+        "    xor ebx, ebx",
+        ".Lvx_fill:",
+        "    bt r14d, ebx",
+        "    jnc .Lvx_next",
+        // openat(AT_FDCWD, "/dev/null", O_WRONLY|O_NONBLOCK|O_NOFOLLOW) for
+        // 0, O_RDONLY|O_NONBLOCK|O_NOFOLLOW for 1 and 2: the C library's
+        // modes, and O_NONBLOCK so that a FIFO does not make the open wait.
+        // fcntl(N, F_SETFL, 0) clears it once the file is on N. Its result is
+        // not read: the command reads nothing through 1 or 2 and writes
+        // nothing through 0, so the flag, left set, changes nothing (ADR-0017).
+        "    mov eax, 257",
+        "    mov rdi, -100",
+        "    lea rsi, [rip + .Lvx_null]",
+        "    mov edx, 0x20800",
+        "    test ebx, ebx",
+        "    jnz .Lvx_flags",
+        "    mov edx, 0x20801",
+        ".Lvx_flags:",
+        "    xor r10d, r10d",
+        "    syscall",
+        "    cmp rax, rbx",
+        "    jne .Lvx_other",
+        "    mov eax, 72",
+        "    mov edi, ebx",
+        "    mov esi, 4",
+        "    xor edx, edx",
+        "    syscall",
+        "    jmp .Lvx_next",
+        ".Lvx_other:",
+        "    test rax, rax",
+        "    js .Lvx_place",
+        "    mov rdi, rax",
+        "    mov eax, 3",
+        "    syscall",
+        ".Lvx_place:",
+        // epoll_create1(EPOLL_CLOEXEC), which must land on that number.
+        "    mov eax, 291",
+        "    mov edi, 0x80000",
+        "    syscall",
+        "    cmp rax, rbx",
+        "    je .Lvx_next",
+        "    test rax, rax",
+        "    js .Lvx_end",
+        "    mov rdi, rax",
+        "    mov eax, 3",
+        "    syscall",
+        "    jmp .Lvx_end",
+        ".Lvx_next:",
+        "    inc ebx",
+        "    cmp ebx, 3",
+        "    jb .Lvx_fill",
+        ".Lvx_go:",
+        "    mov rsp, r13",
+        "    mov rdx, r12",
+        "    jmp _start",
+        // The end: SIGPIPE and SIGXFSZ blocked, one line where standard
+        // error was not closed, status 2.
+        ".Lvx_end:",
+        "    mov eax, 0x1001000",
+        "    push rax",
+        "    mov eax, 14",
+        "    xor edi, edi",
+        "    mov rsi, rsp",
+        "    xor edx, edx",
+        "    mov r10d, 8",
+        "    syscall",
+        "    bt r14d, 2",
+        "    jc .Lvx_exit",
+        "    mov eax, 1",
+        "    mov edi, 2",
+        "    lea rsi, [rip + .Lvx_line0]",
+        "    imul rcx, rbx, 103",
+        "    add rsi, rcx",
+        "    mov edx, 103",
+        "    syscall",
+        ".Lvx_exit:",
+        "    mov eax, 231",
+        "    mov edi, 2",
+        "    syscall",
+        "    hlt",
+        ".size vertex_entry, . - vertex_entry",
+        ".popsection",
+        ".pushsection .rodata.vertex_entry,\"a\",@progbits",
+        ".Lvx_null:",
+        "    .asciz \"/dev/null\"",
+        ".Lvx_line0:",
+        "    .ascii \"vertex: cannot start: descriptor 0 is closed, and neither /dev/null nor a placeholder can be put on it\\n\"",
+        ".Lvx_line1:",
+        "    .ascii \"vertex: cannot start: descriptor 1 is closed, and neither /dev/null nor a placeholder can be put on it\\n\"",
+        "    .ascii \"vertex: cannot start: descriptor 2 is closed, and neither /dev/null nor a placeholder can be put on it\\n\"",
+        ".popsection",
+    );
 }
```
