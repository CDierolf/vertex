# ADR-0017 — The entry point of the statically linked command: X3's exception for `unsafe` amended for one `global_asm!`
Status: Accepted on 2026-12-22, by the merge of pull request #119 as `fdd121e` (VTX-035's first step), by the first row of `.claude/skills/vertex-rfc/SKILL.md`. Implemented by VTX-035's second step, on the branch `feat/VTX-035-secure-execution-entry` ("Validation"). Before that merge it was Proposed, and it was to merge only with a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of its exact head, a cross-vendor review of that head, and the owner told, who may overrule it. What acceptance changes outside this record is applied in the same pull request ("What acceptance applies"; "The charter and the harness"). It is the amendment of ADR-0011 X3 that ADR-0015's option A needs (question 4), with one answer, U1.

Date: 2026-12-22 (proposed, put forward for acceptance and accepted the same day; the status, point 5 of "What the owner is told" and "Validation" brought up to date by the implementing step)
Authors: Claude (Claude Code; implementer agent; task VTX-035, its first step)
Reviewers: at `ea51942`, before the pull request was opened, a Claude specification guardian agent and a Claude reviewer agent, whose reports are in the evidence folder (`coordinator/guardian-0017-ea51942.md`, `coordinator/reviewer-0017-ea51942.md`) and are not posted. On pull request #119, at `db54b96`: a Claude specification guardian agent's report (comment 7960189643, nothing blocking) and a Claude reviewer agent's (comment 7960418045, approved with nonblocking suggestions). At `01307da`: the same two agents' reports (comment 7960690367, three sentences to correct, and the comment after it, changes requested). The changes since then answer them. At `485db14`, the head that merged: the guardian agent's report (comment 7961005511, nothing blocking), the reviewer agent's (comment 7961056916, approved with a nonblocking suggestion, R119-10, which the implementing step carries: point 5 of "What the owner is told") and ChatGPT's cross-vendor review (review 6465353046, approved). Reviews by Claude agents are same-vendor agent reviews, not independent ones.
Decision authority (owner or delegated agents): the coordinator, under GOVERNANCE.md ("Delegated engineering authority"), by the first row of `.claude/skills/vertex-rfc/SKILL.md`: a specification guardian's report of exactly what changes for a user, a reviewer agent's approval of the record, and the owner told, who may overrule it. X3 is a first-row answer about a security boundary, and this narrows one of its rules (ADR-0011, line 431).
- That an ADR is enough, and not an RFC, is ADR-0015's question 4, answered by ChatGPT under the owner's delegation. The answer also asks for an exact-head cross-vendor review, and for an acceptance separate from the implementation (ADR-0015, line 356). It covers this amendment only.

Decision evidence (PR and reviewed SHA): pull request #119 at `485db14`, squashed as `fdd121e`. This record rests on ADR-0015 as accepted, in pull request #118, merged as `9559c12`.
Supersedes: none. U1 amends ADR-0011 X3 as ADR-0012's W4 amends it: item 2 of its check in words, what item 1 compares, and twenty-one sentences of ADR-0011 and five of ADR-0012 ("What X3 then reads"). ADR-0010 is not edited.

**Citations.** Lines of ADR-0010, ADR-0011, ADR-0012, the code and the harness are those of `main` at `b1644a4`, and lines of ADR-0015 and ADR-0016 those of `main` at `9559c12`, where the others are the same; all before this pull request's own changes, whose pointer in ADR-0011, after line 733, moves every later line there by one. V-numbers are ADR-0015's measurements. "The prototype" is the entry as first built, and "nb" is the form ADR-0015's condition 4 takes, the prototype with `O_NONBLOCK` (V2a).

## Question
May the crate `vertex-xfsz` hold, besides what X3 allows today, one `global_asm!` item, the entry point of the statically linked command, which the kernel enters before the C library's start; and if so, on what terms and by what argument is it sound?

## Context
- **What is decided.** v0.1's command is linked statically, with an entry point of its own that acts only in secure-execution mode, by the owner's answer to question 1 (ADR-0015, "The answers"). This record does not reopen that. It supplies what condition 3 asks for (line 257): X3 amended for items 1 and 2, `global_asm` counted by name as an unsafe item, and the entry's safety argument.
- **Why the entry must be assembly in this crate.** Only code that runs before the C library's start reaches issue #78 (ADR-0015, line 24), and nothing is relocated and no thread-local storage exists then. rustc's `unsafe_code` lint reports `global_asm!`, "using this macro is unsafe even though it does not need an `unsafe` block" (V7a). So it compiles only where `unsafe_code` may be allowed, which is the module `linux` of this crate.
- **What refuses it today.** With the entry in `lib.rs`, the test of the sources fails with exactly two findings, and every other rule passes (V7, lines 182 to 184): item 1, `tools/cli/xfsz/src/lib.rs`, "not the pinned text, byte for byte", and item 2, `tools/cli/xfsz/src/lib.rs:353`, the identifier `global_asm`. V7 ran the test of `48a93d9` on the prototype. It was not run on nb, which adds no name to the prototype.
- **What X3's count does not see.** The entry adds no keyword `unsafe`: nine before and after (V7, line 186). Unless `global_asm` is counted by its name, X3 would call the crate unchanged when it has gained a tenth unsafe item.

## Requirements
1. **The narrowest exception that lets the measured entry in.** One item, in one file, whose every byte is pinned.
2. **Every other rule of X3 stands**, and the test of the sources still guards it.
3. **Each step of the entry is argued sound, and its failure said**, a failing `fcntl(F_SETFL)` included (ADR-0015, condition 3, and lines 263 and 358). What is argued is not called measured.
4. **Every sentence the amendment makes false is listed**, with what it then reads.

## Alternatives
Each against `PILLARS.md`'s order: security and correctness, performance, developer experience, maintainability, independence. Only (a) was built. The others would hold the same instructions, so none is expected to differ in performance.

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
**Status:** put forward for acceptance in the pull request that adds this record, by the first row. It is accepted, and in force, once that pull request merges, and not before.

X3, as ADR-0012's W4 amends it, also allows this, and nothing more:

> The crate `vertex-xfsz` may hold one `global_asm!` item, the entry point of the statically linked command.
> 1. **Where.** It stands once, in `tools/cli/xfsz/src/lib.rs`, in the module `linux`, behind `#[cfg(target_feature = "crt-static")]`. The identifier `global_asm` occurs in no other source.
> 2. **What it holds.** It defines one global symbol, `vertex_entry`, which is hidden, in the section `.text.vertex_entry`, and its constant strings in `.rodata.vertex_entry`. It puts nothing in any other section, and names one symbol that it does not define, the C library's `_start`. Its template is string literals written in that file, with no operand and no macro among them, `include_str!` and `concat!` included, and no directive in it reads another file, `.include` and `.incbin` included. So the pinned text holds every byte of it.
> 3. **What it does.** Where the kernel does not give `AT_SECURE` a nonzero value, it makes no system call and goes on to `_start`. Where it does, it makes only the system calls ADR-0017 lists, on the descriptors ADR-0017 lists. Any change to its text, in the implementing step or later, is an amendment of X3 of its own: a call, the arguments of one, the memory it touches or a symbol.
> 4. **How it is counted.** It is an unsafe item, counted by the name `global_asm`, since the keyword `unsafe` does not occur in it. The crate then holds ten: nine by the keyword and this one.
> 5. **What it does not allow.** No build flag, Cargo configuration, build script or toolchain file. The flags that make the entry the ELF entry point live in the release recipe (ADR-0015, question 3). The amendment of pull request #66 (ADR-0011, lines 464 to 472) stands whole, and binds the recipe's steps in `orchestration/checks.sh` and CI as it binds the others. It does not cover the recipe's own file or a release workflow: an extra linker argument there is review's to stop, as it is today (ADR-0011, line 450).

**Why term 2 names those two directives and no other.** What `.section`, `.comm`, `.weak`, `.symver` or `.reloc` could bring in is a section or a symbol that its first two sentences leave out, and `.macro`, `.rept` and `.set` make nothing but what the pinned text spells. A directive that reads a file is the one kind known to this record that brings in bytes the pin does not hold: a `global_asm!` of two string literals, one with `.include` and one with `.incbin`, was assembled by rustc with both files in it (measured by the Claude reviewer agent of `ea51942`).

**Item 1 of the check** keeps its words. What it compares changes: the test's copy of `tools/cli/xfsz/src/lib.rs`, today 340 lines with SHA-256 `6728e335185db5383fe52f207e2417b932bf3d077a271825b31883ab11f98f34`, becomes the file that "The pinned text" below gives, 498 lines and 19,633 bytes, with SHA-256 `172a5e8f23d06d857c05a922b351d7b14d83f5ac39702c920f1b22ab37025f82`. The manifest and the test's copy of it do not change. Its description (line 3) names the start and the call, not the entry, which leaves it incomplete and not false. **Since VTX-049's implementing step** the file and the test's copy are RFC-0006's text, 606 lines and 24,710 bytes, SHA-256 `6b203961f12dd4b21b48b4133b9b0bd09683c9e2da12851b49fb2ba05ea05096`.

**Item 2 of the check**, line 352, reads: "The identifier `global_asm` occurs only in the exception, once, for the entry of the statically linked command (ADR-0017). The identifiers `asm`, `naked_asm`, `include` and `macro_export` occur nowhere, in any position: not as a macro's name, an alias, a re-export or a path segment. This is the reviewer of `69c8895`'s rule (J1)." The counts of W4 stay: `unsafe` nine times, `unsafe_code` once and `link_section` once, in the exception only, and `no_mangle` and `export_name` nowhere (ADR-0012, line 900).

**Items 3, 4, 5, 6 and 7** are unchanged, and so is "Any other `unsafe` needs a decision of its own" (line 746).

### How the test of the sources changes
In words; the implementing step writes the code, its probes first.
- `source_rules/pinned.rs`: the copy of `lib.rs` becomes the text below, and the module comment says that ADR-0017 adds the entry to W4's text.
- `source_rules/rules.rs`: `global_asm` leaves the list of names that occur nowhere, which then holds six, and joins the list of names counted in the exception, with the count 1. The doc comments of the two rules say so.
- In any other source `global_asm` is still refused, bare, as `r#global_asm`, in a `use` or as an alias. The finding comes from the counting rule ("`global_asm`, 1 time(s) here, 0 allowed") and no longer from the list. So the two cases of `rules_tests.rs` that hold `global_asm` (lines 134 and 135) expect that rule's name.
- `rules_start_tests.rs`: the test of the counts in the pinned text gains `global_asm`, once, on line 363, and its line numbers move by eight: `unsafe` on 189, 209, 227, 242, 275, 302, 315, 331 and 339, `unsafe_code` on 152 and `link_section` on 209. The same 201 in the test of a second `link_section` (line 253) becomes 209 too. **Since VTX-049's implementing step** the same counts stand on other lines: `unsafe` on 256, 276, 294, 310, 331, 398, 411, 439 and 447, `unsafe_code` on 211, `link_section` on 276 and `global_asm` on 471 (RFC-0006).
- New probes, each written first. Today's rules refuse every one of them already, since this change only loosens a rule; what differs is which finding does it:

  | Probe | Today's rules | The changed rules |
  | --- | --- | --- |
  | a second `global_asm!` in the exception; one in `tools/cli/src/main.rs`; one in `compiler/lib.rs` through an alias | the list of names that occur nowhere | the counting rule's finding on `global_asm`, which today's rules do not give |
  | the exception's own, with `include_str!` for its template | item 1, and the list, for `global_asm` | item 1 alone: the count is still one, and no rule reads the template |
  | `asm!` or `naked_asm!` in the exception | item 1, and the list, for that name | the same two |

  This is what the probes of the Claude reviewer agent of `ea51942` printed when the coordinator ran them again, with the rules so changed and with today's (`VTX-035/rerun-2026-12-22/probes-changed-rules.log` and `probes-todays-rules.log`, in the evidence folder). A template of `concat!`, or with an `.include` directive, was refused as `include_str!` is. With the pinned text in place, today's list also finds the entry's own `global_asm`, on line 363, whatever the probe.

  In the exception, item 1 refuses the first kind as well, before and after. The first kind is seen to fail against today's rules, for want of its finding. The other two cannot be: they guard what must stay refused, and each is seen to fail with the rule it rests on taken out, item 1's comparison for the second, and the name's place in the list for the third.
- `unsafe_exception.rs`: the header's words on item 2 (lines 7 to 12), and the name of the test at line 69, `no_source_names_inline_assembly_include_or_an_exported_macro`, which would no longer be so (since the implementing step: `no_source_holds_a_name_that_item_2_allows_nowhere`).
- No rule reads the `cfg`, the module or the template: neither whether it is a string literal, nor what stands in it, the symbols' names and any directive included, since the test sets literals aside. Item 1's copy alone holds them.

### The pinned text
This change to `tools/cli/xfsz/src/lib.rs` at `b1644a4` (blob `e972d3a4`) gives it. To check it, from the repository's root:

```sh
sed -n '/^```diff$/,/^```$/p' docs/decisions/0017-secure-execution-entry.md | sed '1d;$d' | git apply
sha256sum tools/cli/xfsz/src/lib.rs
```

It is nb's text with other comments: every line of it that is not blank and not a comment, 327 lines, is the same, in the same order, in the file nb was built from (`VTX-030-entry.patch`, then `VTX-030-entry-nb.patch`, both in `docs/handoffs/evidence/`). `rustfmt --check --edition 2024` (1.100.1) passes it. This text was not compiled when it was written. The Claude reviewer agent of `ea51942` (a same-vendor agent review) then built it: it compiles, its entry is 311 bytes, the same as nb's in the release build, and the debug build has the same instructions. The coordinator built that copy again, debug and release (`build-static.log`, in the folder of that run). On it, today's test of the sources gives the two findings foreseen, `global_asm` on line 363. In the implementing step, a byte of this file that differs is an amendment of U1. After it, any change to the entry's text still is one (term 3), and a change elsewhere in the file is judged by X3 and W4, as today. **RFC-0006** (pull request #149) gives a new pinned text by that rule, as an amendment of W4. The entry in it is this one, byte for byte. Since VTX-049's implementing step the file is RFC-0006's, and no longer the one below.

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

### The entry's safety argument
W4's argument for the start does not cover the entry (ADR-0015, line 192). This one is of the pinned text above.

**The marks.** [A] is argued, from the source named. [M] is measured, in ADR-0015's V-number: "prototype", debug and release unless said, or "nb", release only. [R] was read for this record, and nothing was run for it: in the host's headers and manual pages (man-pages 6.17); with `readelf` and `objdump` in the executable V2a measured, `vertex-staticnb-release` (SHA-256 `b13ddf66…`, in the evidence folder), whose 92 instructions and nine `syscall` sites are nb's; in the ABI; or in Linux's source. "The ABI" is the x86-64 psABI's `x86-64-ABI/low-level-sys-info.tex`, master on 2026-12-22 (SHA-256 `2d42f2ab76b99a3b8456e6bc07e18314e85991119f72db90ca1175328e27b705`). Its Linux conventions are `x86-64-ABI/kernel.tex`, the same day's (SHA-256 `f4756c5f1103de96e0f91fc663d7f089b06789d9a8d796ec0b3e5097f368f1c7`). Linux's source is that of tag v7.0: `fs/binfmt_elf.c`, `fs/fcntl.c`, `drivers/char/mem.c` and `arch/x86/include/asm/elf.h`. What is read there is said of v7.0 only: the host runs Ubuntu's 7.0.0-48, which carries patches of its own.

[E] is the entry run alone: 37 cases in which an ordinary process jumps to the entry's own bytes, taken from a debug and from a release build of the pinned text, on a stack the process made up, some with a filter that refuses calls or answers them wrongly. **It is not a start in secure-execution mode**: `AT_SECURE` is only a word on that stack, and the C library's start does not follow. The Claude reviewer agent of `ea51942` (a same-vendor agent review) wrote the harness (`VTX-035/review-ea51942/harness.c` in the evidence folder, SHA-256 `3c7acef7…`). What is cited is the output of the coordinator's run of it (`VTX-035/rerun-2026-12-22/harness-output.txt`, SHA-256 `2c77a465…`), whose rows are the same for the two builds but for the numbers of pipes. A row is cited by its name there: three letters give descriptors 0, 1 and 2, `c` closed and `u` open. A second harness, by the Claude reviewer agent of `db54b96` (`VTX-035/review-db54b96/h/all.c`, the same kind of review), ran each of 3,456 combinations of descriptors closed, answers of `F_GETFD` and calls refused, on both builds. Every row is what the step table says, by that agent's model of it, which was read and run again for this record (`model.py`). Its rows are named by the state, the three answers (0 the true one, 1 `EPERM`, 9 `EBADF`) and the calls refused, a sum of 1 for `openat`, 2 for `epoll_create1`, 4 for `close` and 8 for `F_SETFL`.

[W] is the pinned text as the whole command, in secure-execution mode, by the same agent of `db54b96`: debug and release builds, with a file capability in a user namespace, as in V2. The rows are in the evidence folder (`VTX-035/review-db54b96/sec/`), and were read for this record; the counts are for each build.
- In V2's seven environments, 1,512 rows, each equal to nb's stored row (`rel.rows`, `dbg.rows`). At V3's limits on open files, 72 rows, equal too (`VTX-035/review-01307da/end-both.txt`, SHA-256 `00702124…`).
- Under a system-call filter (`filt.txt`): for each filter 128 rows, eight command lines in each of the eight states, with the usual `/dev` (`dev`) and with one that has `/dev/full` and no `/dev/null` (`fullonly`), beside today's command. The two builds' rows are the same.
- With a directory, a symbolic link to the null device, a socket and a read-only regular file at `/dev/null` (`odd.txt`): 160 rows, release only.

**What it assumes at the kernel's entry and of its calls**, on x86-64 Linux:

| | Assumption | Mark |
| --- | --- | --- |
| S1 | The kernel enters the process at `vertex_entry`, with no loader before it | [M] `e_entry` is its address in both static builds (V0, prototype). [R] The same in nb's executable, which has no `PT_INTERP`, and such a file is entered at its own `e_entry` (`binfmt_elf.c`, lines 1246, 1280 and 1380). |
| S2 | `rsp` points at `argc`, a word of eight bytes; above it lie the `argv` pointers and a null, the `envp` pointers and a null, then the auxiliary vector, pairs of eight-byte words that end with `AT_NULL` | [R] The ABI's figure "Initial Process Stack", lines 1163 to 1188, and the kernel, which writes the words in that order (`binfmt_elf.c`, lines 304 to 361 and 1380). For `AT_NULL` the ABI promises one word and the kernel writes two; the entry reads the first. [M] In effect: with a descriptor closed in secure-execution mode, the entry found `AT_SECURE` and acted on it in every row (V2; V2a for nb). |
| S3 | `rdx` holds a function to register with `atexit`, or 0. The entry does not use it; it keeps it for `_start` | [R] The function is the ABI's (lines 1203 and 1204). The kernel sets 0 (`binfmt_elf.c`, line 1376; `elf.h`, lines 153 to 167), and `_start` passes it on. |
| S4 | No other register means anything. `_start` needs only `rsp` and `rdx` as they were | [R] The ABI lists only `rbp`, `rsp` and `rdx`, and calls the content of `rbp` "unspecified" (lines 1194 to 1205). `_start` clears `rbp`, `r8` and `rcx`, sets the others it uses, and reads `rax` only to push it. [A] That the pushed word is padding. |
| S5 | Nothing is relocated, no thread-local storage exists and no IFUNC is resolved, and the entry needs none of them | [R] It addresses its strings relative to `rip` and jumps to `_start` directly, and no relocation of the executable lies below its first writable segment. |
| S6 | One thread runs, and no signal handler is installed | [R] `execve(2)`: other threads are destroyed, and caught signals go back to their defaults. |
| S7 | `AT_SECURE` nonzero means secure-execution mode, by the kernel's word and not the caller's | [R] `ld.so(8)`, and the ABI, lines 1335 to 1337: one "if the program is in secure mode", "Otherwise zero". The kernel writes it in every start, from a field of its own, `bprm->secureexec` (`binfmt_elf.c`, line 265). What sets that field was not read. It is one bit (the host's `include/linux/binfmts.h`, line 40), so the value is 0 or 1. The entry compares all eight bytes of it: with only an upper bit set it takes the start as secure and fills [E, "AT_SECURE = 1<<32 (upper half only), cuu"], where the C library, which keeps the lower four (`__libc_enable_secure`, in nb's executable), would take it for an ordinary one. It would then not look at descriptors that are already open [A]. |
| S8 | Each tag of the vector fills its word of eight bytes, the upper four being zero. The entry compares all eight | [R] **By the kernel, not by the ABI**, whose `auxv_t` has `int a_type` (lines 1231 to 1239) and promises nothing of the four bytes after it. The kernel writes each tag and value as an `elf_addr_t`, eight bytes, and clears the rest (`binfmt_elf.c`, lines 233 to 239, 294 and 361; the type, in the host's `include/linux/elf.h`, line 57). The host's `/usr/include/elf.h` has `uint64_t a_type` (line 1187), and the C library's own walk in nb's executable, `_dl_aux_init`, compares the whole word too. |
| S9 | A system call destroys `rax`, `rcx` and `r11`, and no other register. Across its calls the entry keeps N in `rbx`, which descriptors were closed in `r14`, the kernel's `rdx` and `rsp` in `r12` and `r13`, and `rsp` itself | [R] The ABI's Linux conventions, `kernel.tex`, lines 35 to 37: the kernel "clobbers registers" `rcx` and `r11` "but preserves all other registers except" `rax`. Their section calls itself "informative only" (line 21), so this is what the kernel does and not what the ABI promises. The kernel's own entry code was not read: the stored sources do not hold it. [M] In effect: every closed descriptor was filled, and the C library's start then ran, in V2 and V2a. [E] In each of the 23 cases that reached `_start`, `rsp` and `rdx` were as given, and every descriptor the entry had found closed was filled at its number. |

**If S8 did not hold** [A; E for the entry, with an `AT_SECURE` tag whose upper bytes are set: "tag 23 with upper bytes, cuu", where 0 stays closed]: an `AT_SECURE` with other upper bytes is passed over, by the entry and then by the C library, and both take the start for an ordinary one. An `AT_NULL` with other upper bytes, met only where no `AT_SECURE` was recognised, does not end the walk. It reads on above the vector to a tag's word that is 0 (then `_start`) or 23 (then secure-execution mode, if the next word is not zero), or to the end of the stack, where SIGSEGV ends the process. The walk writes nothing.

**What it touches before the C library's start runs:**
- **Memory it reads** [A, from the text]: `argc`, by which it steps over `argv`; each `envp` slot up to the null; the vector up to `AT_SECURE` or `AT_NULL`; and its own strings, which the kernel reads for it. It follows no pointer from the stack, so it reads no byte of an argument or of the environment.
- **What ends the walk** [R, v7.0]: `argc` is one step, not a loop. The loop over `envp` ends at the null written after its last pointer, and every pointer before that is an address on the stack, not zero (`binfmt_elf.c`, lines 345 to 357). The loop over the vector ends at `AT_SECURE`, which has at most 15 pairs before it, none with the tag 0 (lines 248 to 265; `elf.h`, lines 331 to 337); without it, it would end at `AT_NULL` (line 294). So the walk is linear in the number of environment strings. A made-up `envp` of 500,000 words, none of them a string's address, was walked [E, "argc 100000, 500000 env strings, secure, cuu"].
- **Memory it writes** [A]: one word of eight bytes below the kernel's stack pointer, the signal set, and only on the path that ends the process. `_start` pushes at the same place [R], so it asks for no stack that a start does not need.
- **Descriptors** [A]: it asks about 0, 1 and 2, changes only those that `fcntl` reported closed, and closes only a number that its own `openat` or `epoll_create1` has just returned. It neither closes nor changes one that the caller gave.
- **System calls**: none outside secure-execution mode [A; M in two starts traced, V5a, prototype, debug]. In it, those below. [R] Their numbers, flags and signal numbers are those of the host's headers.

**Each step**, for N from 0 to 2. Every step after the walk rests on S9 too, for what the calls before it left in the registers:

| Step | Why it is sound | When it fails, what the entry does |
| --- | --- | --- |
| The walk to `AT_SECURE` | S2 and S8. Each loop ends ("What ends the walk") [R] | `AT_SECURE` absent, as it never is in v7.0: taken as 0, and `_start` runs [E, "no AT_SECURE, ccc"] |
| `fcntl(N, F_GETFD)` | Reads a number's flag and no memory [R, `fcntl.c`, line 467]. Asked of all three before anything is opened. S9: N, and which were closed | `EBADF` is closed. Any other error is taken as open, as the C library takes it. Where no higher number is reported closed, `_start` runs and N is left to the C library and to W4's start [E, "F_GETFD all answer EPERM, ccc"; W, `getfd0err`, `cuu`: 16 rows, the same as without the filter]. **Where N is in truth closed and a higher number is reported closed**, whatever the entry opens for the higher one lands on N and is closed again, first the file at `/dev/null`, if it opens, and then the placeholder, and the process ends as below: status 2, with the line of the higher number, which does not name the cause, or with nothing where 2 is closed, as it is where the higher number is 2 [E, "F_GETFD(0) answers EPERM though closed, ccu"; W, `getfd0err`, `ccu`, `cuc` and `ccc`: status 2 in the 48 rows]. The C library's own check ends the process by SIGSEGV there [R, `__libc_check_standard_fds` in nb's executable; W, today's command in the 24 of these rows that are of `dev`, where it gives a status without the filter; in the 24 of `fullonly` it is ended so without it too] |
| `openat(AT_FDCWD, "/dev/null", …, 0)`, `O_WRONLY` for 0 and `O_RDONLY` for 1 and 2, with `O_NONBLOCK` and `O_NOFOLLOW` | The path is a constant string with its zero. Without `O_CREAT` or `O_TRUNC` it makes and empties nothing. Every lower number is open, so a new descriptor lands on N [A]. S9: N, compared with the result | An error: the placeholder, next [M, V2 and V3, both forms]. A FIFO does not make it wait [M, V2a, nb]. Another number, M: M is closed, then the placeholder, which lands on M too, and the end [E, the case above, and "F_GETFD(1) answers EBADF though open, uuu", whose line calls an open descriptor closed]. It can come only of a wrong or refused answer from `fcntl` |
| `fcntl(N, F_SETFL, 0)` | N was just returned, by one thread. It clears `O_NONBLOCK` and changes nothing else that was set [R, `fcntl.c`, lines 37 and 83]. S9: N | Its result is not read ("A failing `fcntl(F_SETFL)`"). Refused, it leaves `O_NONBLOCK` and nothing else, by the flags against those of "secure, ccc" [E, "F_SETFL refused EPERM, ccc"] |
| `close(M)`, at two sites | M is a new descriptor that nothing else holds [A]. S9: N, for what follows | Its result is not read. M stays open. Where M is above N, the placeholder does not land on N, and the process ends as below [E, "the same, close refused too"]. Where M is below N, which needs a wrong answer about M as well, the placeholder can land on N: the entry then goes on, with `/dev/null` on M, `O_NONBLOCK` still set, and the placeholder on N [E, "ccu 100 4"] |
| `epoll_create1(EPOLL_CLOEXEC)` | Takes a number and touches no memory. It is W4's placeholder (ADR-0012, line 938) [A]. S9: N, compared with the result | An error, or another number (closed first): the end [M for an error at a limit on open files, V3, both forms; E for another number, in the cases above; A for `ENFILE` from a full table] |
| The end: `rt_sigprocmask` blocks SIGPIPE and SIGXFSZ; one `write` of N's line of 103 bytes to descriptor 2, unless `fcntl` called 2 closed; `exit_group(2)` | The set is one valid word on the stack, and the line is a constant. Blocked, neither signal can end the process before `exit_group` [A]. S9: N, which picks the line; whether 2 was closed; and `rsp` | Status 2, with the line or with nothing [M, V3, both forms]. If the mask is refused, the `write` can end the process by a signal [E for SIGXFSZ, "end, the same and the mask refused"; A for SIGPIPE]. A `write` that fails or is cut short loses the rest, and the status stays 2, as C13 and W2 allow [E for one that fails, "end, 2 at a file size limit of 0, ucu"; A for one cut short]. If `exit_group` is refused, `hlt` ends the process by SIGSEGV, after the line [E, "end, exit_group refused, ucu"]. With nothing that would raise a signal, a refused mask leaves status 2 [W, `endmask`, 112 rows]; so does a refused `write` [W, `endwrite`, 112], and a refused `exit_group` gives SIGSEGV [W, `endexit`, 112] |
| `mov rsp`, `mov rdx`, `jmp _start` | S3, S4 and S9: `_start` finds what the kernel left [E: `rsp`, `rdx` and the words of the stack were as given in each of the 23 cases that reached it]. The C library's check then finds no descriptor closed [M in effect: no end by a signal in the 1,512 rows of seven environments, nor in the 72 at a limit, V2, V2a and V3, both forms; W, the same rows of the pinned text] | Nothing in it can fail |

**A failing `fcntl(F_SETFL)`** (ADR-0015, lines 263, 358 and 370). It was made to fail with `EPERM` in the entry run alone, with all three descriptors closed [E], and in starts in secure-execution mode [W, `setflerr`].
- **Can it fail?** On the null device, in v7.0, only where a security module or a system-call filter refuses it. With the argument 0 [R, `fcntl.c`]:
  - `EBADF` (lines 592 to 598) needs a number that is not open, or was opened with `O_PATH`. N was just returned, without `O_PATH`, and no other process shares the table of descriptors [R, `execve(2)`].
  - `security_file_fcntl` is asked next, and its error is the call's (lines 600 to 604). Which modules refuse was not read.
  - `setfl`'s own errors (lines 48 to 65) need a change of `O_APPEND` on an append-only file, or `O_NOATIME` or `O_DIRECT` in the argument. The entry opens without `O_APPEND`.
  - The file's `check_flags` may refuse, and its `fasync` where `O_ASYNC` changes (lines 67 to 81). The null device has neither (`mem.c`, lines 660 to 668), and `memory_open` sets no such flag (lines 723 to 743).
  - **For another file at `/dev/null`**, it is not established whether its `check_flags` refuses 0, or its own `open` sets `O_APPEND` or `O_ASYNC`, which the entry does not.
- **What is then left** [R for `setfl`, which sets the flags last, line 83; E, the flag and nothing else, on all three; A for the rest]. `O_NONBLOCK` stays on the open file description on N, which the entry made and to which only N refers.
- **Who could notice** [A, but for what is marked]. Nobody, in this command:
  - It reads its source only through a file it opens by path (`tools/cli/src/source.rs`, line 63), and never reads descriptor 0. N is write-only for 0, and read-only for 1 and 2, so a read of 0, or a write of usage or diagnostics to 1 or 2, fails with the flag or without it.
  - Opening a path that names N makes a new open file description with its own flags [R, `open(2)`].
  - `poll`, which W4's start and the runtime call, does not regard the flag [R, `open(2)`].
  - The command starts no process that could inherit N (ADR-0011, line 320).
- **So the entry does not read the result and goes on to `_start`** [E], and the command ends with the same status, output and files as when the call succeeds: with `/dev/null` the null device, in all 56 rows of `dev` with a descriptor closed, where status, both streams, the links and the names of the files are those without the filter [W; that the entry makes the call in each of the 56 is seen where a filter kills it, below]; elsewhere [A]. To close N and put the placeholder there instead would trade a flag that nothing sees for another state of the descriptor.
- **A filter that kills the call is another matter.** The process then ends by SIGSYS, where today's command, whose C library makes no such call there, can give a status. In secure-execution mode [W], of 56 rows with a descriptor closed in each environment:
  - `fcntl(F_SETFL)` killed: SIGSYS in the 56 of `dev`, where today's command gives a status in all 56. In `fullonly` the entry does not make the call.
  - `openat` with `O_NONBLOCK` killed: SIGSYS in the 56 of `dev`, where today's gives a status in all 56, and in the 56 of `fullonly`, where today's gives a status in 8 and SIGSEGV in 48.
  - `epoll_create1` killed: SIGSYS in the 56 of `fullonly`, where today's does as just said. In `dev` the entry does not make the call.
  - It is of issue #98's kind, a call that the fix adds. ADR-0015 records that a filter can count the entry's calls (line 155), and not this.

**Judgements that the reviewers should question:**
- **The C library's check of the device is given up.** It requires that what it opened be the null or the full device, or it ends the process. The entry keeps whatever file it opens at `/dev/null`, as W2 allows (ADR-0015, line 50), and the C library then finds the descriptor open and does not look. Only a symbolic link in that place is not followed (`O_NOFOLLOW`, the C library's flag too): the open fails, and the descriptor gets the placeholder (ADR-0015, line 305) [W, `odd.txt`: a link there gives the status and the message of nb's rows with no `/dev/null` at all, in the 35 rows that have one to compare]. In a privileged start whose `/dev/null` is another file, the command goes on with that file on the descriptor, where it was ended before. What bounds it: the entry never creates or empties a file, and 1 and 2 are read-only, so nothing the command prints reaches the file [A]; neither regular file was written in any row of `nullfile` [M, V2; nb's rows there equal the prototype's whole, V2a].
- **The open can still wait for a file system.** A FIFO was measured. A `/dev/null` on a file system that another process serves may make any open wait, `O_NONBLOCK` or not. The C library's own open would wait there too [A; not run].
- **S8 rests on the kernel, where the ABI promises less.** A compare of the tag's low four bytes would hold by both. The pinned text keeps nb's compare of all eight: it is what was measured, and the C library beside it does the same.

### What X3 then reads
ADR-0011 keeps X3's words of 2026-12-10, and W4's replacements stand in ADR-0012, whose line is given. Each sentence below is false once the entry is in the crate, or would be read as leaving it out. "…" marks words that do not change.

| | ADR-0011, line | Now | Then |
| --- | --- | --- | --- |
| 1 | 4, the status line | "one function, in a crate of its own"; W4 (919): "one function and the command's start, in a crate of its own, amended by ADR-0012 W4" | "one function, the command's start and the entry point of the statically linked command, in a crate of its own, amended by ADR-0012 W4 and ADR-0017 U1" |
| 2 | 18, the summary | the same words, and W4's (919) | the same as 1 |
| 3 | 274, form (i) | "Its `src/lib.rs` is the function above and nothing else."; W4 (920): "the function above and the command's start, and nothing else" | "the function above, the command's start and the entry point of the statically linked command, and nothing else" |
| 4 | 311, "Checked on scratch copies" | "In form (i) that crate holds only the pinned function, …"; W4 does not name it | "In form (i) that crate holds only the pinned text, …" |
| 5 | 316, "Why it is sound" | "Nothing is written before `main`."; W4 (917): "…, except the start's one line when it ends the process, which then never reaches `main`; the start ignores SIGPIPE and SIGXFSZ, by the same call, before it writes that line (ADR-0012 W4)." | W4's sentence, then: "In the statically linked command the entry writes one line of its own, before the C library's start, when it ends the process; it blocks the two signals first (ADR-0017)." |
| 6 | 318, "Why it is sound" | "**It links nothing new.** … The binary with (a1) has the same 81 undefined dynamic symbols as today's."; W4 (918): "it links two symbols more from the same C library, … 83 undefined dynamic symbols in the debug build against 81, and 82 against 80 in the release build (E66); …" | W4's sentence, then: "That is the dynamically linked command. The statically linked one has no undefined dynamic symbol, since the C library is linked into it (ADR-0015, "Consequences and risks"); the entry names one symbol of it, `_start`." |
| 7 | 352, item 2 of the check | "The identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` occur nowhere, in any position: …" | as U1 gives it, above |
| 8 | 476, the claim | "holds one `unsafe` call, `signal(SIGXFSZ, SIG_IGN)` with constant arguments, and nothing else, …"; W4 (913): "holds the call that ignores SIGXFSZ, and the command's start before the Rust runtime's, with nine `unsafe` in one module, seven foreign functions of the C library and one static in `.init_array`, and nothing else, …" | "holds the call that ignores SIGXFSZ, the command's start before the Rust runtime's, and the entry point of the statically linked command before the C library's start, with nine `unsafe` and one `global_asm!` in one module, seven foreign functions of the C library and one static in `.init_array`, and nothing else, …" |
| 9 | 724, X3's heading | "One function, in a crate of its own, may use `unsafe`"; W4 (888): "One crate may use `unsafe`: one function, and the command's start before the Rust runtime's" | "One crate may use `unsafe`: one function, the command's start before the Rust runtime's, and the statically linked command's entry point before the C library's" |
| 10 | 737, X3's answer | "yes, in form (i) of (a1), and nothing more."; W4 (889): "yes, in form (i) of (a1), with the command's start as ADR-0012 W4 adds it, and nothing more." | "yes, in form (i) of (a1), with the command's start as ADR-0012 W4 adds it and the entry point as ADR-0017 U1 adds it, and nothing more." |
| 11 | 738 | "holds `ignore_file_size_signal` and nothing else."; W4 (890): "holds `ignore_file_size_signal` and the command's start, and nothing else: a module `start` in safe code, and a module `linux` that holds every `unsafe` of the crate." | "holds `ignore_file_size_signal`, the command's start and the entry point of the statically linked command, and nothing else: a module `start` in safe code, and a module `linux` that holds every `unsafe` of the crate and its one `global_asm!`." |
| 12 | 740 | what the function holds; W4 (892), what `linux` holds, ending "…; and a `#[used]` static in `.init_array` that holds `start::run`. `start` holds no `unsafe`." | W4's, ending "…; a `#[used]` static in `.init_array` that holds `start::run`; and, compiled only with `crt-static`, the one `global_asm!` that ADR-0017 U1 describes. `start` holds no `unsafe`." |
| 13 | 758, what the owner is told, point 1 | "**The call.** X3 permits one `unsafe` call, …"; W4 (914): "**The call and the start.** … and nine `unsafe` in one module." | "**The call, the start and the entry.** …", W4's text, then: "As amended by ADR-0017 U1, it also permits the statically linked command's entry point, one `global_asm!` in the same module, which the kernel enters before the C library's start and which makes system calls of its own in secure-execution mode only." |
| 14 | 782, the same, point 8 | "the identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` occur nowhere in Rust sources, as ordinary names too;" | "the identifier `global_asm` occurs only in the exception, once; the identifiers `asm`, `naked_asm`, `include` and `macro_export` occur nowhere in Rust sources, as ordinary names too;" |
| 15 | 797, the same point 8 | "No rule is narrowed." | "No rule was narrowed at X3's acceptance. ADR-0017's U1 narrows one: `global_asm` occurs in the exception, once." |
| 16 | 1092, "Follow-up" 5 | the same sentence as 14 | the same as 14 |
| 17 | 1131, "Amendments" | "with one allowed function that a test pins."; W4 (922): "with one allowed module, which holds the function's call and the command's start, that a test pins (ADR-0012 W4)." | "with one allowed module, which holds the function's call, the command's start and the entry point of the statically linked command, that a test pins (ADR-0012 W4, ADR-0017 U1)." |
| 18 | 1132, "Amendments" | the same sentence as 14, within the row | the same as 14 |
| 19 | 1132, "Amendments", later in the row | "Their costs, and why none is narrowed, are under (a1): …" | "Their costs, and why none was narrowed at X3's acceptance, are under (a1); ADR-0017's U1 narrows the one on `global_asm`: …" |
| 20 | 1134, "Amendments", on ADR-0010's requirement 6 | "the compiler has one pinned `unsafe` call"; W4 (922): "the compiler has one pinned module with `unsafe`: the call that ignores SIGXFSZ and, as amended by ADR-0012 W4, the command's start" | W4's words, then: "and, as amended by ADR-0017 U1, the entry point of the statically linked command, in assembly" |
| 21 | 1148, "Consequences and risks" | "**X3 puts one `unsafe` call, in one crate, into the program.**"; W4 (923): "X3, as amended by ADR-0012 W4, puts nine `unsafe`, seven foreign functions and one entry in `.init_array`, in one module of one crate, into the program." | "X3, as amended by ADR-0012 W4 and ADR-0017 U1, puts nine `unsafe`, seven foreign functions and one entry in `.init_array`, and into the statically linked command one entry point in assembly, in one module of one crate, into the program." |

- **Line 1152 gains a sentence**, after the one W4 gave it (923): "The entry runs on every start of the statically linked command, before the C library's start. Outside secure-execution mode it reads the kernel's stack and makes no system call; in that mode the arguments of its calls are constants, the numbers 0 to 2, descriptors it made, and the addresses of its constant strings and of one word on the stack."
- **ADR-0010, requirement 6** (line 166): "Each answer can be built with the standard library alone and without `unsafe`, as the compiler must be." It is not edited. "As the compiler must be" is qualified by row 20, as X3 and W4 qualified it. The requirement still binds ADR-0010's own answers.
- **Lines that stay true**, read for this list: 350 and 351 as W4 has them, since `unsafe` still occurs nine times and `unsafe_code` once; 477, 739, 741, 746, 752, 753, 755, 759, 774, 777, 781, 1122, 1133 and 1149 to 1156. Line 754, "a list of spellings that the test refuses in every file it reads", has been loose since X3, which allows `unsafe` in the exception. Lines 324, 325 and 331, with 774, as W4 has them (915 and 916), stay true of what they name, the declarations, the constants and the layout that the function and the start need. The entry declares nothing. The numbers in its assembly are written by hand too, and were read against the host's headers ("System calls", above). Lines 188, 288, 433 ("**Whether to narrow a rule now.** I narrow none."), 520, 662, 667, 677, 686, 690 and 1317 are records of the weighing at X3's acceptance, which W4 left as such (ADR-0012, line 925), and so does U1.
- **Against ADR-0015's list** (lines 274 to 281): the eight sentences it names are here, at 274, 316, 318, 352, 476, 737, 758 and 1148. The other thirteen are new. For item 2 it cited W4's lines 348 and 349, which are 350 and 351 on `main` and stay true. The sentence that becomes false is the next one, 352, the one V7's finding is about, and this pull request corrects ADR-0015's line 281 to it.
- **ADR-0012's five sentences on the exception's text** are W4's, of the text W4 pinned. Each is no longer the file's once the entry is in it:

| | ADR-0012, line | Now | Then |
| --- | --- | --- | --- |
| 1 | 538, "The exception's text" | "The whole of `tools/cli/xfsz/src/lib.rs`, 13,531 bytes in 340 lines, SHA-256 `6728e335…`, …. The test pins it byte for byte: …" | the whole of the file as W4 has it. ADR-0017's "The pinned text" gives the file since, with its length and SHA-256: this text's code, unchanged, and the entry. The test pins that. So of VTX-035's step; since VTX-049's implementing step that text is RFC-0006's, with this entry in it |
| 2 | 896, the counts | "`unsafe` 9, at lines 181 … and 331 …; `unsafe_code` 1, line 144; `link_section` 1, line 201; …" | the same counts, each eight lines lower, and `global_asm` 1, line 363; since VTX-049's implementing step on the lines that RFC-0006 gives |
| 3 | 899, item 1 | "the test's copy of `lib.rs` is the text above" | the text ADR-0017 gives; since VTX-049's implementing step the one RFC-0006 gives |
| 4 | 900, item 2 | "`IN_THE_EXCEPTION` becomes `[("unsafe", 9), ("unsafe_code", 1), ("link_section", 1)]`, …, and `LISTED` gains `"no_mangle"` and `"export_name"`" | with `("global_asm", 1)` as well, and `LISTED` without it |
| 5 | 910, the six texts | "A byte that differs is an amendment of W4, by the first row. From then on item 1 of the check keeps the source equal to the pinned text." | of W4's step only, the SHA-256 list it names included. Since then the pinned text is ADR-0017's, and U1 says what a change to it is. Since VTX-049's implementing step it is RFC-0006's, and what U1 says of a change to the entry stands |

- **Other accepted records** state no rule that this makes false: ADR-0012, line 130 ("The one place where `unsafe` is allowed is `vertex-xfsz`, whose text the test pins byte for byte") and lines 66, 1078 and 1087, which say what W4 did, ADR-0008, line 38, and ADR-0016, line 156, stay true. What option A, and not U1, makes false in ADR-0012 is on ADR-0015's list (line 273), and is the implementing step's. Two sentences are not on that list and need a word then, by the same step: line 464, W4's answer "with the command still dynamically linked", which stays so only of a plain `cargo build`; and line 939, which says that glibc calls the entries of `.init_array` "after the dynamic loader has relocated the program" and that "a statically linked build was not run". The static command has no dynamic loader, the C library's own start does that work [A], and such a build has been run since (V4).

**What acceptance applies.** As for W4, the sentences above are not edited in place. This pull request adds one item to ADR-0011, under X3's "Amended since acceptance", after line 733, in the form of pull request #66's. The implementing step, which edits ADR-0012 for what option A changes there, adds a pointer to the five sentences. The item:

> - in pull request #119, put forward there and in force only once it merges: ADR-0017's U1 amends X3, so that the crate `vertex-xfsz` also holds the entry point of the statically linked command (ADR-0015, option A): one `global_asm!`, in the module `linux`, behind `cfg(target_feature = "crt-static")`, counted by its name as an unsafe item. It narrows item 2 of the check, where `global_asm` occurred nowhere. The whole amendment, sentence by sentence, is ADR-0017's "What X3 then reads". Until VTX-035's implementing step merges, the code is as ADR-0012's W4 has it, and the test of the sources checks that.

### The charter and the harness
- **No governance file becomes false, so there is no question for the owner here.** `CLAUDE.md`, `CODE_REVIEW.md` and `GOVERNANCE.md` do not hold the word `unsafe`. `AGENTS.md`, line 29, asks to "Document unsafe assumptions", which the safety argument does. `PILLARS.md`, line 17, is weighed under "Alternatives".
- **Three files of the harness state the rule, and four of their sentences become false or incomplete.** They are not governance: a change under `.claude/` is "a pull request like any other, with a reviewer's verdict" (`.claude/README.md`, line 72). This pull request makes the change, in VTX-035's `allowed_paths`:
  - `.claude/skills/vertex-task/SKILL.md`, line 23: "as ADR-0012's W4 amends it" becomes "as ADR-0012's W4 and ADR-0017's U1 amend it", and "holds `ignore_file_size_signal` and, once VTX-026's implementing step merges, the command's start, with no `unsafe` but what X3 lists" becomes "holds `ignore_file_size_signal`, the command's start and, once VTX-035's implementing step merges, the entry point of the statically linked command, with no `unsafe` and no `global_asm!` but what X3 lists". VTX-026's implementing step merged as `b828fbe`;
  - the same file, line 26: "the identifiers `asm`, `global_asm`, `naked_asm`, `include` and `macro_export` occur nowhere in Rust sources, as ordinary names too: …" becomes "the identifier `link_section` occurs only in the exception, once; so does `global_asm` once VTX-035's implementing step merges, and until then it occurs nowhere; the identifiers `asm`, `naked_asm`, `include`, `macro_export`, `no_mangle` and `export_name` occur nowhere in Rust sources, as ordinary names too: …". The three names that are new there are W4's, which the test already refuses or counts (`source_rules/rules.rs`, lines 16 to 29);
  - `.claude/skills/vertex-review/SKILL.md`, line 25, and `.claude/agents/vertex-implementer.md`, line 7: "the `unsafe` its X3 lists", "as ADR-0012's W4 amends it", become "the `unsafe` and the one `global_asm!` its X3 lists" and "as ADR-0012's W4 and ADR-0017's U1 amend it".
- **The comments of the root `Cargo.toml`** (lines 5 to 8 and 23 to 30) say nothing false: the crate still "holds no `unsafe` but what X3 lists". But lines 6, 7 and 24 name W4 as the amendment, which is then incomplete, as the reviewer agent of #118 found (comment 7959007992, R118b-2). This pull request adds U1 to both, in comments only.
- **`tools/cli/xfsz/Cargo.toml` stays as it is.** The test pins it, and its description and its comment name W4 alone. Whether they name the entry is the implementing step's to choose, and it would need that file added to its `allowed_paths`.

## Rationale
- **Security and correctness.** The owner chose the entry. What is left to choose is how X3 sees it. (a) lets one name through, once, in the one file that is compared byte for byte, and says in X3's own words that the crate has gained an unsafe item. (b) lets three names move for the same assembly. (c) leaves X3's words whole and its purpose defeated.
- **What the exception costs the claim.** X3's rules and `forbid` are tripwires, not proofs (ADR-0011, line 335). Inside the assembly there is not even a tripwire but the pin: a wrong instruction passes every check that reads sources. So the argument above is written out step by step, and the evidence that stands behind it is the runs.
- **The terms bind the text, not only its place.** Without "string literals, no macro", `global_asm!(include_str!("…"))` would keep the count at one and move the code to a file that the test does not read, and so would the assembler's `.include`. Item 1's copy refuses both, as it refuses any change to the file. No other rule would, so U1 says it in words, for whoever changes that copy.

**What would change it:** a step of the argument shown false, or a run that ends by a signal or waits in the start in secure-execution mode; a toolchain that asks for another spelling of `global_asm!`; or nb's assembly built as a naked function to the same instructions, which would take (b)'s first cost away and leave its three names.

## Consequences and risks
- **For a user of the command: nothing, by this record.** It changes no code, no specification text and no status. What the implementing step then changes is what ADR-0015 measured (V2, V2a, V3 and V5), chosen with option A, and one thing that ADR-0015 does not record, and that was not chosen with it: the end by SIGSYS under a system-call filter that kills a call the entry adds (point 6 below). Question 1 named neither that nor, of what was measured, what follows where `/dev/null` is another file (point 5). The owner is told both here.
- **A rule of X3 is narrowed.** The next request for assembly will cite this one. U1 answers it: any other is an amendment of its own.
- **The entry runs first in every start of the official executable**, and no check reads what it does. In a start without secure-execution mode, that is a walk over the kernel's stack and a jump.
- **The ordinary build and its lints do not see the entry**, which `cfg(target_feature = "crt-static")` leaves out (ADR-0015, line 197). A plain `cargo build` neither compiles it nor would notice that it no longer compiles.
- **`-e` with a misspelled or missing name** gives an executable whose start address is 0, with only a warning, and it is ended by SIGSEGV (V8a, line 196). X3 does not guard that; the recipe's ELF check does.
- **x86-64 Linux only**, as the module is.

**What the owner is told at acceptance:**
1. **Ordinary starts do not change.** This record changes no program. It permits one piece of code that a later pull request adds. That code acts only in secure-execution mode, which is how Linux starts a program that gains privilege. In any other start it looks once and passes on. What linking the command statically changes in ordinary starts was in question 1, and is not new here.
2. **What is permitted.** One piece of assembly: the entry point that belongs to option A, your choice for issue #78, where a privileged start with standard input, output or error closed can crash. It is the first code to run in the official executable. It opens `/dev/null` in place of what is closed, before the C library looks. Where `/dev/null` cannot be opened, it puts a stand-in there that can be neither read nor written, and the command goes on. Where that fails too, the command ends with status 2, as the specification says.
3. **Which rule is loosened.** Code that Rust cannot check for memory safety is allowed in one file, which a test compares byte for byte with an agreed text. That test also refuses this kind of assembly everywhere. It will now allow it once, in that file. Every other rule of that test stands. Any later change to the assembly needs a decision like this one.
4. **No tool checks the assembly.** The Rust compiler does not look inside it, and the test only compares it with the agreed text. What stands behind it is review, the written argument in this record, and the runs of point 7.
5. **Where `/dev/null` is not the usual device, the command can now use the file it finds there.** Question 1 did not name this. With an ordinary file there and something closed, today's command crashed in every run (in those runs `/dev/full`, which it also tries, was not the usual device either). With the entry it goes on:
   - If standard input is closed, and the command may read and write that file, `vertex check /dev/stdin` reads it as its source. That was measured with an empty file, which is rejected for having no `main`. With a file that it may only read, standard input gets the stand-in of point 2, and `check /dev/stdin` ends with status 2.
   - If standard output or standard error is closed, the command may read that file, and `vertex build` is told to write to a link that leads to that descriptor, the build replaces the link. With a file it may not read, and with the usual device, it refuses, with status 2, and the link stays.
   - If standard input is closed, the command may write to that file and in `/dev`, and `vertex build` is told to write to `/dev/stdin`, the build ends with status 0 and replaces the link `/dev/stdin` itself.
   - The command wrote to that file in no run.
   - With a symbolic link at `/dev/null`, which is not followed, what is closed gets the stand-in.

   Corrected by pull request #121, after acceptance (R119-10): the bracket on `/dev/full`, the conditions in the second bullet, and the third bullet. The words the owner was told at acceptance are those at `fdd121e`; the owner is told of the correction by the coordinator's note on #121.
6. **A strict sandbox can end the command.** Question 1 did not name this either. Some sandboxes kill a program that makes a system call they do not allow. In a privileged start with something closed, the entry can make three kinds of call that today's command does not make there. Where a sandbox kills one of them, the command is ended by a signal (SIGSYS), and today's command can finish. This was measured for each of the three. It is a limitation of the kind you had recorded for issue #98. A sandbox can also make the system answer falsely; what the compiler may do then is an open question of the specification, and nothing is decided. Once this record merges, both go to an issue and to the release evidence (VTX-011) as open. Neither is waived. (Since the merge: the false answers are issue #120, and the end by SIGSYS is recorded on issue #98.)
7. **What was run, and what was not.** Another Claude agent, so not an independent reviewer, built the exact text and ran it as the whole command in privileged starts, with seven arrangements of `/dev` and at low limits on open files. In those runs it did not crash, and each of the 1,584 results was the same as in the measurements behind option A. In 18 of them it waited, reading a pipe that stood at `/dev/null` and that nobody wrote to. One call whose failure the entry ignores was made to fail, and no result changed. All these starts gained privilege by a file capability, on one machine. Set-user-ID and set-group-ID starts, and those under a security module such as AppArmor, were not run.
8. **You can overrule this.** Before the later pull request merges, that undoes one line in ADR-0011, some sentences in the agents' instructions and two comments in the root `Cargo.toml`, and option A cannot be built as decided. After it, the assembly, the build that uses it and the changes to the test come out as well, and the crash of issue #78 is back until there is another fix.

## Validation
The implementing step shows, in a pull request of its own after U1 is accepted, tests first (ADR-0015, "Validation", conditions 1, 2 and 4, and the two duties of lines 263 and 358):
1. **The text.** `tools/cli/xfsz/src/lib.rs` has the SHA-256 above, and the disassembly of `vertex_entry` in the built executable is read against it.
2. **The test of the sources**, changed as above, with its new probes seen to fail as said there for each kind: the first against today's rules, the other two with the rule they rest on taken out. And, since a rule is narrowed, **the probes that ADR-0011 lists run again** against the changed test (ADR-0011, line 431 and lines 1045 to 1056).
3. **The regression test**: a start in secure-execution mode with `/dev` empty and a descriptor closed gives 139 without the entry and W2's status with it.
4. **The recipe's build**: the executable has no `PT_INTERP`, and its `e_entry` is `vertex_entry`'s address. The repository's tests, and the start of 3, run against it in `orchestration/checks.sh` and CI.
5. **nb in full**: V2 to V8 on that head and on the recipe's executable, debug and release, V4's matrices included, with nothing in class `other`, and no signal and no wait in the start in secure-execution mode. V7 then finds nothing.
6. **`fcntl(F_SETFL)` made to fail**, with an error, in secure-execution mode: the rows equal those where it succeeds, in every row where a descriptor was filled with `/dev/null`. V3 found that no filter could be combined with these starts, because the launcher sets `no_new_privs` (`VTX-026-launch4.c`, line 87). `seccomp(2)` also lets a thread with `CAP_SYS_ADMIN` in its user namespace install a filter without it, and such a filter reaches the start if it is installed after the nested namespace is made. The Claude reviewer agent of `db54b96` did so (`VTX-035/review-db54b96/sec/filt2.c`), and reports that, installed before it, a filter that kills this call killed `unshare`. With the same means, the other steps that no start in secure-execution mode had met when this was first asked: an error from `F_GETFD` other than `EBADF`, a descriptor that lands on another number, a failing `close`, a refused `rt_sigprocmask`, a `write` that fails or is cut short, and a refused `exit_group`; and a filter that kills the call, recorded against issue #98. Whether the entry run alone [E] can serve for any of these is for that step to propose. The runs of [W] do not discharge this point or 5: the step measures the recipe's executable, on its own head.
7. **Lints on the static build**: clippy with `-D warnings`, with `crt-static` set, since the ordinary run leaves the entry out.

**What the implementing step found**, on the recipe's executables, debug and release, on one machine (`docs/handoffs/VTX-035-secure-execution-entry.md`, with the numbers and where the rows are):
- 1 to 4 and 7 are met. The probes that ADR-0011 lists were rebuilt, 84 of them, and all did as they must.
- 5: no row differs from ADR-0015's, nb's for V2 and V3 and the prototype's for V4, but in what is not the command's, the digest of the program it builds, which pull request #115 changed, and the directory of the run. V4's matrices, 104,760 debug rows and 18,360 release rows, have nothing in class `other`. In secure-execution mode, without a filter, no start ended by a signal, and none waited in the start: the 18 waits a build are of a command that reads a FIFO as its source.
- 6: with `fcntl(F_SETFL)` refused, every one of the 448 rows equals the row where it succeeds, for each of three errors. The other steps it names were made to fail in secure-execution mode too, in seven arrangements of `/dev`, and none needed the entry run alone [E]: a refused `close`, `ENFILE` (given by a filter, not by a full table), a `write` cut short, and a signal where the mask is refused among them. The entry ended as the step table says. The filters that kill a call end the command by SIGSYS where the entry makes the call, and nowhere else (issue #98).

**Not established by this record** (the implementing step has since established the first two):
- V4's matrices for the pinned text, in any build.
- In a start in secure-execution mode: the entry at `ENFILE`, with a refused `close`, or with a `write` cut short; a signal where the mask is refused; and any filter with another `/dev` than the two of [W]. [E] shows the refused `close` and SIGXFSZ, for the entry alone.
- The entry in a set-user-ID or set-group-ID start, or under a security module (ADR-0015, "What could not be run").
- Which security modules refuse `fcntl(F_SETFL, 0)`, and whether a file other than the null device can.
- S9, beyond what the ABI's text says and the runs show. For any kernel but v7.0, Ubuntu's included, what was read in its source.

## Where the specification does not decide
U1 has no specification text. The questions that the entry meets, among them with what access and by which name `/dev/null` is opened, are in ADR-0015 under the same heading, and are left as they are.

One question is new, and is left open. **What the compiler may do where the operating system answers falsely.** Under a filter that makes `fcntl` call an open descriptor closed, the entry ends with status 2 and a line that calls that descriptor closed, or, where the open descriptor is 2, with status 2 and nothing written [E, "uuu 009 0"]. Under one that hides a closed descriptor below another closed one, it ends with status 2 and names the higher, or writes nothing where 2 is closed (the step table, `F_GETFD` and `openat`). What section 6.3 says:
- Its paragraph on the descriptors is about one that "is closed when the compiler starts, or is open only to name a file", not about what a system call says of it.
- It gives status 2 and one line where an open of `/dev/null` "for such descriptors" is refused with an error, and then the file of the compiler's own is refused too. Here no open need be refused: each succeeds, on another number.
- It does not say what the compiler does where an answer is false. Whether that status and that line are then allowed, this record does not decide.

This question, and the end by SIGSYS under a filter ("A failing `fcntl(F_SETFL)`"), go to an issue and to the release evidence (VTX-011) as open once this record merges, and neither is a waiver. Since the merge the first is issue #120, and the second is recorded on issue #98.
