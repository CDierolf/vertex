# Engineering handoff

Task ID: VTX-012
Primary: Claude (implementer agent)
Reviewer: of the change that accepts the RFCs, a Claude specification guardian agent's same-vendor report on `51b3a5e` (RFC needed, which this pull request is, and three corrections), and a Claude reviewer agent's same-vendor agent review of the same head (approved with nonblocking suggestions, R130-1 to R130-5), the guardian agent's same-vendor report on `fe8d7b1` (RFC needed, one correction), the reports of both agents on `a4b3cd2` (the reviewer's approved with one nonblocking suggestion, R130-6; the guardian's with nothing to fix), the reviewer agent's review of `4eb2fb1` (approved with two nonblocking suggestions, R130-7 and R130-8), the reports of both agents on `88cc361` (the reviewer's approved without a finding; the guardian's with nothing that must be fixed), the guardian agent's same-vendor report on `3ef14c3` (RFC needed, which this is, with G4 to G8), and a same-vendor agent review of the whole change at `3ef14c3` by a Claude reviewer agent that had not read it before (approved with nonblocking suggestions, R130b-1 to R130b-14), and the same-vendor reports of these two agents on `800c047` (the guardian's: RFC needed, which this is, with G9 to G11 to correct and G12 as advice; the reviewer's: approved with nonblocking suggestions, R130b-15 to R130b-20), all answered under "What this step changed"; none of the head that holds this text. What else it gets is on its pull request. The reviews of the heads of pull request #93 are listed in RFC-0001's header and answered in the tables at the end; none is independent.
Branch: `docs/VTX-012-accept-rfcs`. The RFCs merged as Proposed from `docs/VTX-012-memory-type-rfcs`, in pull request #93, as `1061dad`.
Base SHA: `3daf7f02f355cd06de8edc11019ec2e5592e58c4`, `main` with pull request #146, merged the ordinary way and without a conflict. It brings no conformance fixture and changes no file whose lines the RFCs or this handoff cite. Before it `main` was merged at `4362656a1de4b97c69c07e8d59db7dff0545014b`, with pull requests #143 and #145, the ordinary way and without a conflict, as `main` was before it at `3e12c7a` (pull request #142). Of the files whose lines the RFCs cite, the merges of `3e12c7a` and `4362656` change the specification (l.4, 5, 8, 9, 131 and 362), ADR-0008 (l.46) and ADR-0010 (l.389). Each change stands in its own line, so no line moves, and none of the specification's six is cited by its line. Before them `main` was merged at `5ad30dd441ea48c29c5a6ba00df998f90cb80065`, pull request #132 (VTX-031 done), without a conflict, and at `85c8c00f2bc9cadadeb9855c9add774f9e463a58`, pull request #125 (VTX-011's conformance suite). Of the files whose lines the RFCs or this handoff cite, #125 changes none, and #132 changes only the status lines of RFC-0004, `targets.md` and ADR-0001 and moves no line in them. So what is said below of `8eb90ed` still holds, but for those three status lines. Earlier, `main` was merged at `3c9bfb551c9315496ed695a21a1d7cfe205704cc`, pull request #128 (RFC-0004's acceptance), by `git merge -s ours`. This step began on `8eb90ed35c615874cb804413b55fc5f237b2e3e0`, #128's head. #128 was squashed, so its commits conflict with themselves; the two commits have the same tree, `5db6690dc70c568a9a0e5daac5be4bd631ffbb3a`, so that merge left this branch's tree as it was, and what is said below of `8eb90ed` holds of `3c9bfb5`. The task's first base was `4b95dda`.
Head SHA: the coordinator is told it; a file cannot name the commit that holds it. The commits of this step, on `8eb90ed`: `1c9b22f96ca7195077578f21c8968105043c8cfc`, the three RFCs; `59067f717abea1bc35bfddbb2c09e3629fd7c461`, this handoff; `9219210525c05c8b7ff633829132e727d55a41c7`, the two edits the coordinator asked for after reading `59067f7`; `1a154a45519c2c4bdfc688676a3e67d5bb9cb07b`, this handoff; `51b3a5e6e5ea2c5b3f124fc81f6156c8e559cc42`, the coordinator's: the pull request's number and VTX-012's board entry; `ee432fac26d8ad065b59ec22407727d1d9e4f56a`, the RFCs after the guardian's report on `51b3a5e`; `e4d761378f32f00d8c4a3c0ca2a34774ef15585b`, this handoff; `39179947a87032f05ae04204ff3cf373fde88a6b`, RFC-0002's list after the reading of the other accepted texts; `ae7e93985ce9526e8d578376d9d6c5e72843065b`, the merge of `3c9bfb5`; `3d5f9ffabecb23d9fd394b3295bdb027862687c9`, this handoff and the board's base; `67278ba7bdec4cc07b80b49edf385eceb641ab03`, the RFCs after the review of `51b3a5e`; `fe8d7b1afbe580ce0f563a4441819445bf1e88ca`, this handoff; `065c9c7f7ea8cb22c8b407297aa69a863b43fa33`, the RFCs after the guardian's report on `fe8d7b1`; `a4b3cd237f26a0f91baf92e10e4abf4b1f9715d2`, this handoff; `7d4c8dd145442a9ad5c6a8e32eccc0a8ce8e9035`, the RFCs after the review of `a4b3cd2`; `fdc90c1e4f60cb5a4ee2205c6667ea92496b91f2`, this handoff; `5ed09d351a212d9744232ebe824ec1e25d805b57`, A5 and G4 in RFC-0003's rows; `339a0a39bd349dc5a1e3d3f95c54435a04e9db19`, the merge of `85c8c00`; `b7e19245af5da5fdfdc9efef16b0e887b5c13c6f`, this handoff and the board's base; `f9fbdb01ee2320ed1f71e3d8d808a98bfc0f86e5`, the merge of `5ad30dd`; `4eb2fb168eada066734009df727a4ae449249ada`, this handoff and VTX-012's board object; `88cc3617da789dbf74a4e86d7fa78439a5241738`, RFC-0003 after the review of `4eb2fb1` and this handoff; `421c0da0024e2b9c5636411a7480a2465a28e623`, V3 and the run-time flag, with three points for step 4's record; `c124389295286186010cf292eca2ab248069f15e`, the merge of `3e12c7a`; `3ef14c3a68421e4cca45d9e44601712cb514acdc`, the merge of `4362656`; `0a5e2b037c7fe766ed2d26429cdf3b0360f22b49`, RFC-0001 and RFC-0003 after the guardian's report on `3ef14c3`, this handoff and VTX-012's board object; `800c0471aea217fe12d303406019d641c04c73bd`, the three RFCs after the review of `3ef14c3` and this handoff; `48bdc2f2a39ddd9d3de081267d5e13f94a5f5a87`, the merge of `3daf7f0`; then the one that holds this text, the three RFCs after the reports on `800c047`, this handoff and VTX-012's board object. The board's `head_sha` for VTX-012 names the merge `48bdc2f`. This step's own commits change documents and the board only; its merges also bring `main`'s scripts, tests and CI. Any later commit is in the pull request.

Status: Accepted, in pull request #130: in force when that pull request merges, and not before. That needs, at the exact final head, a specification guardian's report, ChatGPT's formal GitHub review, a reviewer agent's posted approving verdict and the report to the owner (GOVERNANCE.md, "Delegated engineering authority"). Which of them exist is on the pull request, not here. RFC-0004 had to be accepted no later than these RFCs (pull request #92, comment 7914475689, point 5), and it is: pull request #128 merged as `3c9bfb5`.

This step puts RFC-0001, RFC-0002 and RFC-0003 forward for acceptance. It is documents only: the three RFCs, one sentence of RFC-0004, this handoff, and in `orchestration/tasks/board.json` VTX-012's own object (its base, branch and head), which the coordinator's commit `51b3a5e` changed. It touches no specification, decision, governance file or source, nor `targets.md`. Four lines are added: RFC-0003's open question 3 (l.103), and three rows of RFC-0002's list of amendments (l.175, l.192 and l.193). So where the eighth revision's record below cites a line of RFC-0003 after l.102, or of RFC-0002 from l.175 to l.190, that line is now one further down, and a line of RFC-0002 after l.190 is three further down; every other line number in it still holds. VTX-031's handoff cites RFC-0002 l.183 and l.201 as they were at `8eb90ed`; they are l.184 and l.204 now. That file is VTX-031's, so it is not changed here.

## What this step changed
**Status and acceptance.** The three status lines, RFC-0001's list of reviews (l.5) and who accepts (l.6), RFC-0002 l.6, and in RFC-0003 the title, l.2, l.7, l.35, l.75 and l.107 to l.109: the RFCs are accepted together, by the first row as GOVERNANCE.md has it since pull request #90 (`cc4eae2`). Decision 12's answer, "Rule on main at acceptance", therefore means #90's rule. RFC-0002 l.88 says VTX-031's B3 rests on "ABI", not that it waits for it.

RFC-0003 l.75 is more than a status edit. As merged in pull request #93 it had RFC-0001 and RFC-0002 "accepted, part by part as the table says". Now all of both is accepted at once, RFC-0002's generics (G) included, and the table says only which parts each step needs.

**The points carried from pull request #93:**

| Point | Verified against | Where it is answered |
| --- | --- | --- |
| Guardian, comment 7914012065: a source with `struct S { x: Foo }` changes its first error and was in no kind listed | `grammar.ebnf`: a v0.1 program is functions only, so `struct` is a `syntax` error; `Foo` is an error of the checking phase in v0.2 | RFC-0002 l.199, which also says the list names kinds of source, not every source |
| Guardian: `f(x: 1)` changes its error only if a label is not a matter of syntax | ADR-0003's L9 (specification l.160), still open | RFC-0002 l.199, as a condition |
| Guardian: the amendments list left out what `compiler/ir/mod.rs` says of parameter slots | `compiler/ir/mod.rs` l.35–37, "slots hold the arguments, in order" | RFC-0002 l.191, for steps 1, 4 and 6 |
| Guardian: l.51 said why modules may come at any time in other words than the owner was shown | comment 7913373460, "since it needs nothing from the memory model" | RFC-0003 l.51; "Its" in the next sentence became "v0.2's", which it meant |
| Guardian and ChatGPT: say what P8 restricts, as the coordinator's reading | RFC-0001 l.225 | RFC-0003 l.107, which quotes it, and l.109; RFC-0001 l.6 |
| ChatGPT, review 6447281528: the record that lets the runtime take a caller-frame place reference settles its provenance, bounds, non-escape and lack of access to other slots and descriptors, with negative verifier evidence | RT1 and RT3 (RFC-0003 l.39 to l.44), which cover none of it for a runtime function | RFC-0003 open question 2 (l.102), which stays open, and the rows of steps 4 to 7 (l.27, l.28, l.31, l.32); RFC-0001 l.179. See "Which step is first" |
| ChatGPT, the same review: T1's qualified guarantees apply to running out of memory | specification section 5.2; ADR-0005 T1 as ADR-0014's Y1 amends it | RFC-0001 M9 and M10 (l.43, l.44); RFC-0002 l.41 and l.154 |
| R93-121: this handoff's specification lines had moved | `language-v0.1.md` and ADR-0005 at `8eb90ed` | "Specification and ADR references": C1 is l.293, O5 l.383, W2's text begins at l.408, and ADR-0005's sentence is l.81 |
| `GOVERNANCE.md` read again on `main` | l.7 to l.13 | RFC-0001 l.6; RFC-0003 l.108 and l.109 |

RFC-0002 l.184 also follows RFC-0004's third round: ADR-0005 l.34 is amended for a missing capability and for the C layout.

**Added after the coordinator read `59067f7`:**
- **RFC-0003, open question 3 (l.103):** the paragraph for `ROADMAP.md` puts user generics after their own RFC, and step 6 names RFC-0002's G. Whether G is that RFC or another is owed is not decided, and the question says so without favouring either.
- **RFC-0004, the last sentence of l.7:** it said each of these RFCs is accepted by a change of its own. One pull request accepts all three. The edit is made here because pull request #128's head was under review then.

**Changed after the guardian's report on `51b3a5e`**, whose points the coordinator confirmed:

| Point | Verified against | Where it is answered |
| --- | --- | --- |
| This handoff said the step touches no board file | `51b3a5e` changes VTX-012's object | The paragraph above "What this step changed" |
| The owner list says it holds every foundational change, and three are in no item | Items 1 to 16; the index trap is RFC-0002's A3, the stack guarantee step 3's row, RT1 to RT5 RFC-0003's | RFC-0003 l.106 and l.109; the report to the owner, below. The sixteen items are word for word as they were |
| The list of amendments left out ADR-0004's S2 | ADR-0004 l.46, "nested scopes arise only from `if`, `else` and `while` bodies"; A2's arms | RFC-0002 l.175, step 2; and step 6, whose type parameters (G1) are names in no block |
| It left out what `compiler/ir/mod.rs` l.43–47 says of traps | M9, A3, G5 and RT1 | RFC-0002 l.192. The guardian gave steps 1, 4 and 5. I add 6: shared code learns a size at run time, and one that overflows is a trap (G5, *Data*) |
| Open question 3 left out facts | RFC-0002's status and "Implementation dependencies"; step 1's row, which needs G5's *Data*; `None`, which needs G4 | RFC-0003 l.103. G5's *Data* is my addition |
| P8 allows no decision against a collector before a measurement, and RFC-0001 l.13 decides against one | Comment 7633408845, where ChatGPT asked for the measurement as "a VTX-013/collector-decision gate, **not** a demand to implement RC/GC in #93" | RFC-0001 l.225: P8 binds decisions made after this RFC. P8's own words stand. It says what P8 was asked for, so I read no change of meaning |
| Step 4's platform calls left out the trap prelude | `targets.md` l.199, one of the v0.1 runtime's four operations; specification section 5.2, step 1 of a trap | RFC-0003 l.38 and RT2 (l.43) |

**What a second reading of the list of amendments found.** I read section 4 of the specification, ADR-0004 and `compiler/ir/mod.rs` again from start to end. These record what the RFCs' rules already imply; none is a new rule:
- **ADR-0004's second requirement** (l.36) asks for more than item 14 names: rules checkable "in one pass over the syntax tree". `recursive-type` (A7) and `recursive-instantiation` (G5) are found by following mentions and calls between declarations (RFC-0002 l.179, for steps 1, 2, 5 and 6). The report to the owner says so beside item 14.
- **Section 4.2:** a payload name has its value from a `match` arm and not from a `let` (l.178); in a generic call "exactly the declared type" (l.181) is the type at the inferred arguments; the table of mismatches (l.192–202) gains constructs (RFC-0002 l.176).
- **`compiler/ir/mod.rs`:** seven more places, in one row (RFC-0002 l.193). The weightiest is l.53–55: `verify` "checks every rule that this file states", which RT1 and RT2 do not promise of a place reference's lifetime or of a trusted primitive's contract.
- **Step 6** was missing from three rows whose rule reaches it: type parameter lists in the grammar (l.172), generic calls (l.176) and a discarded type parameter (l.181).

**The reading of the other accepted texts**, which the coordinator asked for on `e4d7613`. I read from start to end `language-v0.1.md` outside section 4, `grammar.ebnf`, ADR-0002, 0003, 0005 to 0010 and 0014, and `compiler.md`, and compared them with the list. I found no contradiction. One row named the wrong section and ten left something out; none is a new rule, and no row is added:

| Row of RFC-0002 | What was missing | Step |
| --- | --- | --- |
| l.166, sections 1 and 7 | a file holds declarations of types, not only of functions (l.13); section 7's list of future features | each |
| l.168, L4 | it stands in section 2.3, not 2.2; `invalid-token` in section 6.2 names `_` too | 2 |
| l.171, section 2.4 | two consequences of D1 that `?` and square brackets change (l.76, l.78) | 2 |
| l.172, section 3 | `?` is not in the table of precedence (l.85–95); `match` begins a statement (l.112); labels and modes | 1, 2, 5 |
| l.173, section 3.2 | N2, the list of what stands side by side | 1, 2, 5 |
| l.181, section 5.1 | "Recursion is permitted" (l.238), which G5 narrows | 6 |
| l.183, section 5.4 | "no conformance test depends on it" (l.282), and T5's words like it; RFC-0002's own tests include one | 3 |
| l.186, section 6.2 | five kinds that stay have conditions that do not speak of types (l.370–374) | each |
| l.188, ADR-0009 | a premise of its proof (l.53) falls: no generic code, and nothing the compiler repeats | 5, 6 |
| l.190, `compiler.md` l.19 | shared code's arguments and its storage of run-time size; step 6 was missing | 6 |
| l.194, `compiler.md` l.22 | step 4's ADR may choose a mapping made at start, which changes `_start` and not the segments | 4 |

These need no row:
- **ADR-0007** is Proposed, so it is not accepted text.
- **ADR-0010** needs no row but C1's (l.185): it is about the command, and says nothing of types or memory.
- **ADR-0014:** Y1's three steps hold for every new trap. Its "at most 43 bytes" (l.297) stays true: the new messages have 28 and 33.
- **ADR-0002 l.112** asks for D1 to be revisited if an expression can hold a block. `match` is a statement (A2), so it does not apply unless RFC-0002's open question 3 is answered yes.
- **ADR-0003 l.24**, that nothing accepted in v0.1 should change meaning later, holds: a reserved word makes a program invalid and gives none another meaning, and l.67 says that later keywords do so.
- **ADR-0005 l.79** says what v0.1's program needs, and l.81 leaves a guaranteed stack check to VTX-013, as the shared table does.
- **`compiler.md` l.20** stays true. V3 is a further check, and is in the list for l.8.
- What speaks of v0.1 by its own words, such as section 5.2 l.268, section 5.4 l.279 and l.280 and section 6.2 l.332.

Two points for the steps' own texts, which make no accepted sentence false:
- "Nesting" does not say whether a chain of fields (`a.b.c`) or of `?` opens levels. ADR-0008 lets later passes recurse over the tree without a guard (l.32), so the texts of steps 1 and 2 must say.
- If each exit had its own copy of every destruction, code would grow with variables times exits, and ADR-0009's bound rests on nothing growing faster than the source (l.53). G5's indirection does not prevent that, so step 5's lowering must, for instance by letting exits share their destructions. RFC-0003's row for step 5 (l.28) says so since the guardian's report on `fe8d7b1`; RFC-0002 l.188 names the bound for steps 1 to 6.

**Changed after the review of `51b3a5e`**, a Claude reviewer agent's same-vendor agent review, "APPROVED WITH NONBLOCKING SUGGESTIONS", as the coordinator gave it to me. It approves the decision at that head only. The coordinator found R130-1, R130-2, R130-3 and R130-5 true against the text; R130-4 is probable, by the reviewer's own word:

| Finding | Verified against | Where it is answered |
| --- | --- | --- |
| R130-1, open question 2 leaves out lifetime, what the call does to the value, and overlap; and strings (step 7) may come before generics (step 6) | ChatGPT's review 6448719011, "caller-frame reference provenance/lifetime"; RFC-0003's later steps, which have no order between 6 and 7 | RFC-0003 l.102, which cites both reviews and answers none of the questions; the rows of steps 6 and 7 (l.31, l.32). Both then owed an answer on the condition the rows of steps 4 and 5 have; step 6's now has none (the next table). Step 6 passes a place reference only if its record keeps such values on the stack |
| R130-2, M5 gives no place in the order to the temporaries of a `match` left by a `return` in an arm | M5: that `match` is neither the `return`'s own statement nor a scope. Its rule, "the reverse of their creation", decides the case: `mk()`'s array is made before `find`'s result, and that before `v` | RFC-0001 l.36; the fixture in l.205 |
| R130-3, the names an arm binds never leave the move rule's set | The table: a block drops what it declares, and an arm's names are bound by its pattern. Read so, the loop on `pop(inout a)` would be refused | RFC-0001 l.70 and l.76; the positive fixture in l.205 |
| R130-4, a descriptor built in a frame for generic types that contain each other | RT1 builds one from descriptor references the function already has; A7 accepts the two types | A question in step 6's row (RFC-0003 l.31), with a test, which RT5 names (l.46). Nothing says that no way exists |
| R130-5, "inline unless they hold an array or string" | RFC-0002's G5, whose only measure is K; RFC-0003 l.102 | RFC-0001 l.143 |
| A caveat that stood only here: whether a numbering exists that a walk can search within ADR-0009's bound | "Other choices a reviewer should question", *Numbers*, below | RFC-0001 l.96, "Bounded stack" |

Owner items 1, 2, 10, 14 and 16 rest on M5, the move rule or both. I read each against the new text, and each stays true as worded: item 14's "a forward analysis over the tree with no fixed point" among them, since dropping an arm's names is one more step of that same pass.

**Changed after the guardian's report on `fe8d7b1`**, a Claude specification guardian agent's same-vendor report: RFC needed, which this pull request is, one correction that had to be made and some advice. It reads R130-2 and R130-3 as changing no decision and no answer of the owner. It covers that head only:

| Point | Verified against | Where it is answered |
| --- | --- | --- |
| Must fix: "with negative verifier tests of each" covered lifetime too | RT1, RFC-0003 l.40: whether what a kept reference reaches still lives rests on M6, M7 and the compiler, "and V1 checks it". Review 6447281528 asks for verifier evidence of its four conditions only | RFC-0003 l.102, in the guardian's words |
| "Step 6 at latest", ChatGPT's words in review 6447281528, was gone | True: the text gated the first use but no longer promised an answer by step 6 | RFC-0003 l.102 and step 6's row (l.31), on no condition. Step 7's row (l.32) keeps its condition, for strings that come first |
| "Only" is too strong for `unknown-name` and `wrong-arity` | Specification l.370 and l.373, which speak of names and calls | RFC-0002 l.186 |
| Code for destruction: G5 alone was credited | ADR-0009 l.53; G5's indirection bounds types and generics, not copies at exits | Step 5's row (RFC-0003 l.28); RFC-0002 l.155 |
| Two known gaps that the RFCs admit were not in the report to the owner | RFC-0003 l.31; RFC-0001 l.96 | "What the coordinator reports to the owner at acceptance", below |
| The fixture's loop never ends if `c` is true | RFC-0001 l.205: nothing in its body changes `c` | RFC-0001 l.205 |

**Changed after the review of `a4b3cd2`**. Two same-vendor agent reports are on that head, and cover no later one:
- the reviewer agent that reviewed `51b3a5e`: "APPROVED WITH NONBLOCKING SUGGESTIONS", with one finding, R130-6. It ran `checks.sh` there, by its report with all 12 checks passing;
- the specification guardian agent (report on `a4b3cd2`): its verdict stands, RFC needed, which this pull request is; its correction is met, and nothing must be fixed. It notes that VTX-012's `head_sha` on the board was still `1a154a4`. It has been set since ("Head SHA").

| Finding | Verified against | Where it is answered |
| --- | --- | --- |
| R130-6, step 1's row does not name A7, which gives `recursive-type` | RFC-0002's list has `recursive-type` from step 1 (l.179, l.187). `struct S { s: S }` can be written in step 1, `enum L { Cons(i64, L); Nil }` in step 2 | RFC-0003's rows of steps 1 and 2 (l.24, l.25) name A7 as far as each step goes: with no array, no type mentions itself, directly or through others. Step 5 (l.28) brings the rest, "behind an array". Step 2 is in RFC-0002's two rows. Each of the two steps owes a negative fixture (RFC-0003 l.24, l.25; RFC-0002, "Conformance tests") |

**The reviewer's correction of its earlier model.** On `51b3a5e` its model of the move rule and M5 destroyed every temporary before any scope, and did not check order. So its zero faults there said nothing about M5's order. Its new model does check order, by a stamp each owner gets when it is made: by its report, 120,000 accepted random programs with no fault and none out of order, and the old text, read to the letter, leaks. It models no user generics, shared code, descriptors or runtime. I ran neither model.

**Is another rule of A or E named too late?** I read each rule of the two sections against the steps' rows, asking for the first step in which a program can break it:
- **No fault:** A1 (step 1; what it says of `inout` comes with M6 in step 5); A2 and E1 to E4 (step 2; owning payloads and type parameters, which come later, only make them named early); A3 (step 5); A8 (step 1; the first owning type comes with M4 in step 5); E5 (a size that overflows in step 1, an index in step 5). A6 and E6 refuse no program that v0.1's text does not, A4 waits for the strings RFC, and A9 defers.
- **A5, equality:** step 1 names it "limited to plain structs", and no later row does. In step 2 a program can compare two values of an enum that does not declare itself equatable, and in step 5 two arrays of them. RFC-0002's list has "new types and equality" for steps 1, 2, 5 and 6 (l.176), so only RFC-0003's rows are short.
- **Beside A and E, G4, inference:** step 6 alone names G, but E1 brings `None`, `Ok` and `Err` in step 2, where `let x = None` is `cannot-infer`. The same row of the list names G4 from step 2 on.

These two are not part of R130-6. RFC-0003's rows of steps 2 and 5 now name them (l.25, l.28), in commit `5ed09d3`, which holds nothing else. It changes no rule, only which step owes the text.

**Changed after the review of `4eb2fb1`**, by the same reviewer agent, a same-vendor agent review: "APPROVED WITH NONBLOCKING SUGGESTIONS", with two findings. It covers that head only. By its report `checks.sh` passes there, 15 of 15, the conformance suite included:

| Finding | Verified against | Where it is answered |
| --- | --- | --- |
| R130-7, RFC-0003 promised that every step keeps every v0.1 conformance test passing. Since pull request #125 those tests exist, and at least six cannot stay as they are | RFC-0002 l.197 and l.199, which name the kinds of source whose meaning changes; the search below | RFC-0003 l.69 states the exception, once; l.10 and step 1's row (l.24) point to it |
| R130-8, step 5's row does not name G4, by which an empty array is written (`Array[i64]()`, RFC-0002 l.48) | RFC-0002 l.176 has G4 at step 5; A3 does not say how an array is made | RFC-0003 l.28, "with A5 and G4 for arrays" |

R130-7 changes no rule and no answer of the owner: item 13 already reports the reserved words as a breaking change. It makes RFC-0003 say what RFC-0002's list says.

**The search for R130-7.** `python3 -I fixtures_against_list.py <worktree>` read, on 2026-12-31 at `4eb2fb1`, the source of each of the 440 fixtures and 16 fixtures with two errors; it leaves comments out, and looks for the words, tokens and forms that l.197 and l.199 name: the five reserved words, `.`, `[`, `]` and `?`, a labelled argument, an identifier where a type is expected, and the prelude's names. Its result (`fixtures_against_list.txt`) is six fixtures, those the reviewer named:
- step 1: `2.3-tokens/words-that-are-not-reserved` (`struct`; `match` follows in step 2), `2.3-tokens/dot`, `3-syntax/unknown-type-name`;
- step 2: `2.3-tokens/opening-bracket`, `2.3-tokens/closing-bracket`, `2.3-tokens/question-mark`.

A search cannot name every declaration, statement or argument that v0.1's grammar refuses and v0.2's accepts. So I also read the 88 fixtures whose expected error is `syntax` (`fixtures_syntax.txt`) and those with `invalid-token`. That gave no more under l.197 and l.199, and three that depend on an answer still open, which RFC-0002's table names and its two paragraphs do not:
- `2.3-tokens/underscore-as-a-variable` and `underscore-as-a-parameter`, if step 2 spells the explicit discard with `_` (open question 1 of RFC-0002; its row for L4);
- `2.3-tokens/double-quote`, when the strings RFC brings literals (the row for L1).

So l.69 names those two rows as well. At `88cc361` these nine are the fixtures found so far, not a closed list: each step's change names its own.

**Run again on 2027-01-01, at `3ef14c3`,** since `main` had brought 51 fixtures and one source with two errors: 491 and 17 now. The script finds the same six. I read the 52 new ones, 29 of them with `syntax` expected. None is of a kind that l.197, l.199 or the table's two rows name.

**Three more, which I had passed over** and the review of `3ef14c3` found (R130b-9). They depend on RFC-0002's open question 6: `3-syntax/missing-return-type`, `3-syntax/return-then-semicolon` and `3-syntax/return-without-a-value`. If a function may end without a `return`, or have nothing to return, step 5 may change all three. L.69 covers them. So twelve fixtures are known: six that change, and six that depend on an open answer.

**The same promise elsewhere.** Step 3's row (l.26) says "v0.1 conformance unchanged" and stays, since that step brings no syntax and touches no such source. RFC-0004 l.90 says that nothing changes for v0.1's conformance fixtures; it speaks of that RFC and of R0 to R4, and is true of them. RFC-0001, RFC-0002 and `targets.md` do not make the promise.

**Changed after `88cc361`**, for four notes of another Claude session, from reading alone. No line moves. The guardian's report on `3ef14c3` covers it:

| Note | Verified against | Where it is answered |
| --- | --- | --- |
| V3 and the run-time flag contradict each other. V3 reuses a check that follows blocks and knows no flag's value, so it refuses `let a = Array(); if c { eat(a) } return 0` with a *destroy* behind a flag, and without one the value leaks | True. `compiler/ir/initialization/mod.rs` reports a load that some way reaches with the slot empty, and "a way" is one through the blocks. The move rule accepts the program (the row of `if`), so "accepts at least what this rule accepts" was false of it | RFC-0001 l.78 and V3 (l.211): emptiness is a state of the variable's place, the IR has a *destroy* that does nothing on an empty one, and the flag is the code generator's. What a program does is as before (M5) |
| The references in a descriptor need 64 bits from step 4 on | True, unless a mark tells a static descriptor from a built one: RT1's operation reads both, B5 gives a static one offsets from itself | RFC-0003 l.38, (i), for step 4's record |
| Destroying without allocating needs room in every block | True of a value larger than K words on the heap; an array has words to lend | RFC-0003 l.38, (ii) |
| A mapping made at start needs a place for its own address | True. Besides the note's fixed address and writable segment there is the thread pointer, which comes with VTX-013 | RFC-0003 l.38, (iii), for the ADR of step 4's row, which decides |

Only the first changes what an RFC says. How the executable tells an empty place from a full one, and whether such a *destroy* hands the runtime the whole place or only its owned pointers, is not said here. Both are for step 4's record, and open question 2 stays open for what a runtime function may be given.

**Changed after `3ef14c3`**, for the guardian agent's same-vendor report on that head. No line of an RFC moves, and no program means anything else:

| Finding | Verified against | Where it is answered |
| --- | --- | --- |
| G4, RFC-0001 gives the IR a *destroy* on a place, and RFC-0003's RT1 refuses it | True: by the letter RT1 refused V3's own example. I read every place in the three RFCs that says what *destroy* takes: only RT1 and open question 2 contradict V3 | RFC-0003 l.39: *destroy* alone takes a place, in that one form. L.102: the form does not answer open question 2 |
| G5, V3 is a rule of the IR and is not in what the owner is told | GOVERNANCE.md, l.11 | RFC-0003 l.109, and the list for the owner below. The changes outside the sixteen items stay three |
| G6, the base, the commits, the search and a heading were out of date | `git log`, `git diff`, and the search run again | The lines above, and VTX-012's board object |
| G7, `README.md` l.94 calls the memory model proposed | True once this merges | Not here: the coordinator changes it after the merge |
| G8, a temporary's place can be empty too | `let b = c && f(mk())`, and M5's own example with `c && f(mk())` as the argument, `match pick(c && f(mk())) { Some(v) { return 0 } None { } }`, tried in a small model of V3 that I wrote for it (`v3_model.py`) | RFC-0001 l.78 and l.95 |

The model takes nine programs, lowered by hand, and follows each place along the blocks. In the eight that have a place which may be empty, V3 accepts the *destroy* for such a place, and refuses the plain one and none. On every path the model followed, the values go in M5's order. It is a model of the rule as written, not the verifier, which does not exist yet.

**Changed after the review of `3ef14c3`**, a Claude reviewer agent's same-vendor agent review of the whole change, "APPROVED WITH NONBLOCKING SUGGESTIONS", with fourteen findings. It covers that head only. The coordinator took all fourteen and decided how each is settled. No line of an RFC moves:

| Finding | Verified against | Where it is answered |
| --- | --- | --- |
| R130b-1, a `match` on a place of a plain type: A2 and M7 say that it copies, M6 and both lists of tests that its names are parts of the place | True, and step 2 has only such payloads | A2 and M7 hold: the names are copies, and an arm may write the place. RFC-0001 l.13, l.40, l.41, l.70, l.85, l.202, l.205; RFC-0002 l.27, with the reviewer's program, which returns 1, and l.208; RFC-0003 l.25 (the write accepted, step 2) and l.28 (refused on an owning type, step 5) |
| R130b-2, V3's *destroy* and RT1 | G4, above | There; and RFC-0003 l.102 says that the form by itself does not make step 4 owe the answer to open question 2. RFC-0001 l.78 points to both |
| R130b-3, V3 does not say what it checks of a place that a function was given | True: nothing gave the verifier the mode | V3 (RFC-0001 l.211): four modes, what holds at entry, at every return and at a call. RT1 (RFC-0003 l.39): the signature states the mode. RT5 (l.46): a negative for each. RFC-0002 l.189 |
| R130b-4, nothing named tests the run-time flag, and V3 does not say what holds where a place is certain | True: the flag stands outside the IR | V5 (RFC-0001 l.213) has its three mutants, each with a program that kills it; RFC-0003 l.27 and l.28. V3: certainly empty, no *destroy* is accepted. No exception was needed; see below |
| R130b-5, a large value's storage on the heap may leak when the value is moved out | True of G5's choice of the heap | RFC-0002 l.50: the record that chooses the heap says what frees it, with the reviewer's program as its test; RFC-0001 l.81 and l.88; RFC-0003 l.27 |
| R130b-6, `README.md` l.90 and l.94 become untrue when this merges | The file at `4362656` | RFC-0003 l.111, and "Next ready tasks" below. The coordinator makes the change after the merge |
| R130b-7, open question 4 of RFC-0002 has to be settled before step 1 | Step 1 compares structs | RFC-0002 l.30, l.207 and l.218; RFC-0003 l.24. A5 no longer reads as if it decided |
| R130b-8, lines of this handoff and of the board describe an earlier head | The lines named | Most in `0a5e2b0`; the sizes, the reviews and the checks in this commit |
| R130b-9, three more fixtures depend on an open answer | The three files | Under "The search for R130-7", above |
| R130b-10, steps 1 and 2 do not name the rules of RFC-0001 that they need | RFC-0002 l.181 | RFC-0003 l.24 and l.25, with Owner decisions 1 and 16; RFC-0002 l.181 says that destruction comes in step 5; l.207 has the two examples as tests |
| R130b-11, the order of a read that is no argument has no test | M12 | RFC-0001 l.46 and l.205; RFC-0002, "ABI"; RFC-0003 l.28 |
| R130b-12, V3's time where moves make slots common that no store dominates | `compiler/ir/initialization/mod.rs`, "Cost" | RFC-0003 l.27 (on IR) and l.28 (from source): three sizes. Nothing was measured |
| R130b-13, a comment says that a `let` variable can be assigned again | M6 | RFC-0001 l.50 |
| R130b-14, small cases that a step's text must decide | The rules named | RFC-0003 l.24, l.25 and l.28, each at its step; RFC-0002 l.77 for `Array[i64]()` and `a[i]` |

**V3 where a place is certain.** The coordinator asked for a program that the move rule accepts and whose lowering needs a *destroy* on a place that is certainly empty. I found two that come close: `if c && consume(a) { return 0 } return 1`, and `eat(a); while c { if d { a = new(); eat(a) } } return 0`. In both the move rule's set has `a` as possibly moved, and along the blocks it is certainly empty. Neither needs the *destroy*: a lowering that follows the state along its blocks emits none. So V3 has no exception. The price is that the lowering computes that state, which costs about what V3's own pass costs; step 5 measures it.

`v3_modes.py` is a second small model of V3, with the modes and the flag. Thirteen programs pass and eight are refused, each for the reason written beside it before the run. Each of the three mutants of the flag gives a fault in the program that V5 names for it. `if c { eat(a) } a = new()` does not show a flag that an assignment leaves unchanged, so V5 names one with a second `if`. Like the first, it is a model of the rule, not the verifier.

**Changed after the reports on `800c047`,** the guardian's and the reviewer's, each of that head only. The coordinator took all ten points. No line of an RFC moves:

| Finding | Verified against | Where it is answered |
| --- | --- | --- |
| G9 and R130b-17, RT1's one form of *destroy* does not name parameters, and shuts out what RT5's step 6 test needs | True of both: `if c { eat(a) }` on an `owned` parameter, `if c { eat(a) } a = new()` on an `inout` one; and `o`, which is certainly full | RT1 (RFC-0003 l.39) names *owned* and *inout* parameters, and its one form stands until a record answers open question 2 and allows more; l.46, l.102; RFC-0001 l.78, l.95, l.211 |
| G10, A2's `o = None` has no expected type by G4's letter | True | G4 (RFC-0002 l.48) counts the type of an assignment's target, a field and an element included. I looked for the same gap elsewhere. A field or a payload part at construction (`S(x: None)`) had it, and is named too. `replace(inout o, None)` follows from the words that were there, and is now said. An `inout` argument is a place, with nothing to infer. L.176; RFC-0003 l.25 |
| G11, M12 and "ABI" disagree on when a copy may be left out | True: M12 said it of arguments only | The condition stands once, in RFC-0002's "ABI" (l.91). L.100 reads it for operands and parts, and M12 (RFC-0001 l.46) points to it |
| G12, the entry on equality for the owner speaks of a struct only | Open question 4 | The list for the owner, below: a struct or an enum |
| R130b-15, no test has an `inout` argument before a plain one of the same place | The tests named | RFC-0002 l.207, with the reviewer's program; RFC-0001 l.205; V5 (l.213), with the lowering that looks only at later arguments as a mutant; RFC-0003 l.28 |
| R130b-16, two more defects of the flag survive V5's programs | `v3_flag2.py`, below | V5 (RFC-0001 l.213), each with its program |
| R130b-18, V3 gives a plain value passed `owned` the mode *shared*, and shared code has one signature for every `T` | True | RFC-0002 l.222: the mode is part of what open question 8 leaves open. RFC-0001 l.211 points there. Nothing is decided |
| R130b-19, two duties of V3 stand in no step's row | The rows | Step 1's (RFC-0003 l.24): the checks of *shared* and *result*, and a place filled part by part. Step 4's (l.27): the rest of V3, and a place emptied part by part. L.69; RFC-0001 l.211 |
| R130b-20, `p == bump(inout p)` does not type-check beside that `bump` | True: it returns an `i64` | `next`, which returns the changed struct, in RFC-0002 l.100, RFC-0001 l.46 and l.205 and RFC-0003 l.28 |

`v3_flag2.py` adds the two defects to the model of `v3_modes.py`. A flag that is not full at entry leaks in `g`. A flag that a *destroy* leaves as it was frees twice in the loop. V5's three earlier programs show neither. V3 accepts both new programs, and without a defect neither has a fault.

**What a guardian should weigh.** No owner's answer changes. The first three limit what is claimed or what a later step may do, and I read none of them as changing which programs are valid or what one does. 4 and 5 complete a rule. 6 to 9 came with the review of `3ef14c3`, 10 and 11 with the reports on `800c047`:
1. RFC-0001's memory-safety claim (l.179) now also depends on an answer to open question 2 before a runtime function is given a place reference. The hole was already named; the claim did not say so.
2. Open question 2 now says what its record must settle, and that no code of that step comes first. Steps 4, 5, 6 and 7 name the duty, and step 6's record at the latest gives the answer. It also asks for lifetime, the effect on the value, and overlap (R130-1). Its last sentence extends the question to references to elements, which name a place in a block and not in a frame. Pull request #93's question was about a caller's frame only, so this is a further limit on a step's record.
3. A trap for running out of memory promises what T1 promises and no more. M10 said a trap ends the process "at once"; T1 waits for the `write`.
4. M5 now gives an order that it left out: the temporaries of a `match` left by a `return` or a `?` in an arm (R130-2). "Destroyed exactly once" already asked for their destruction. The order cannot be observed in v0.2, which runs no user code when it destroys, except in V4's record of frees.
5. The move rule now drops the names an arm binds when the arm ends (R130-3). This one decides which programs pass: to the letter, the old table refused `while c { match pop(inout a) { Some(v) { eat(v) } None { } } }`, and the new one accepts it. I read that as what the rule meant, since it already dropped what a block declares, and M5 has the payload moved into the arm's names.
6. M6 now excepts a `match` on a place of a plain type (R130b-1). This one decides which programs pass: to M6's letter a write to that place in an arm was refused, and by A2 and M7 it was accepted. It is accepted.
7. V3 is a wider rule than before: it follows the places that a function is given, by modes that are new in the IR's signature (R130b-3), and refuses every *destroy* of a place that is certainly empty (R130b-4). No program of the language gets another meaning by it.
8. A5 no longer says that a struct or an enum must declare itself equatable (R130b-7). It is open question 4, due in step 1's record.
9. A record that puts a frame's storage on the heap owes the rule that frees it (R130b-5). That limits a later record.
10. G4 takes the expected type from an assignment's target, and from a field or a payload part at construction (G10). This one decides which programs pass: to the old letter `o = None` was `cannot-infer`, and A2's own example uses it.
11. RT1 lets the one form of *destroy* take a parameter's place, and leaves the *destroy* of a full place through its descriptor to the record that answers open question 2 (G9). No program means anything else by it.

## Which step is first to give the runtime a caller-frame place reference
Read from RT1, RT3 and the step rows; there is no code to test it on.
- **Step 6 must, if its record keeps shared code's values of run-time size on the stack.** `destroy(o, dO)` is then given the address of storage in the caller's frame. G5 lets the record choose the heap instead.
- **Step 4 need not.** RT1 gives copy and compare owned pointers and descriptors, and *destroy* also the place of a variable, a parameter or a temporary that may be empty (RFC-0001, V3). That is an operation of program IR, and it gives the runtime no place by itself. Step 4 is first only if its own record gives a runtime function that destroys, copies or compares the place of a value.
- **Step 5 need not, but could.** A struct or an enum that owns arrays can stand in a slot. Program code can take it apart down to its owned pointers. Doing so inline would double the code at each level of a doubling chain of owning structs; one helper program function for each type avoids that, since RT1 already covers a place reference passed between program functions. Handing the runtime the struct's address instead would make step 5 the first.
- **Step 7 may come before step 6,** since strings build on step 5. A string in a slot raises the question a struct that owns arrays raises in step 5.

So the rows of all four steps name the duty, and whichever record first allows it must answer. If none has by then, step 6's does, whether or not step 6 passes one.

## Earlier revisions, merged as Proposed in pull request #93
The commits of `docs/VTX-012-memory-type-rfcs`, before `main` took them as `1061dad`: `55116ac` (the first draft); `8309ade`, `9eb3a32`, `a65e5e1`, `026fa81`, `b9c6736`, `1915808` with `d38f1a2`, and `124df8d` (the first seven revisions); and the coordinator's commits `b17ed5a`, `e2f47a0`, `d49e9a8`, `2e2d070`, `76a99da`, `31ca1c5`, `2f74305`, `60a160a`, `7acf2c9`, `6bb415c`, `c24bd2d`, `14399e2` and `b0c0194` (merges of `main`, the last at `576d2f4`, and board changes). After them came `fa14e7b`, the fifth commit of the eighth revision, then the board change `be1b04a` and three merges of `main`, `b02b085`, `34cc415` and `1103c4c`, the last the head that merged. The sections below keep the eighth revision's record under headings that say so; "this revision" there is the eighth.

The eighth revision, as its handoff described it then: This eighth revision, in five commits (`06d2050` and `862e17f` on `6bb415c`, `a1858ca` on the coordinator's `c24bd2d`, `b3c8487` on the coordinator's `14399e2`, then, on the coordinator's `b0c0194`, the one that holds this text), answers R93-60, R93-61 and R93-62 of a Claude reviewer agent's same-vendor agent review of `6bb415c` (pull request #93, comment 7857454853, approved with nonblocking suggestions), each confirmed by the coordinator there; R93-63, the pull request's description, is the coordinator's. The second commit answers the coordinator's question after `06d2050`: whether a place reference must reach a later block or the next pass of a loop. One must, and RT1 now says how. The third answers R93-70 and R93-71 of the same reviewer agent's same-vendor agent review of `c24bd2d` (comment 7857872032, approved with nonblocking suggestions), each confirmed by the coordinator there; R93-72, the pull request's description, is the coordinator's. The fourth answers a Claude specification guardian agent's same-vendor report on `14399e2` and #92's `34818d1` together (comment 7913393354), whose points the coordinator confirmed as claims to verify, and records the owner's answers that the coordinator reports in comment 7913373460: that the clauses of decisions 4 and 11 the questions of 2026-12-17 left out stand, and decision 12's answer, the owner's choice of "Rule on main at acceptance". `main` is still at `576d2f4`, against which each point was checked. The fifth answers R93-90 and R93-91 of the same reviewer agent's same-vendor agent review of `b0c0194` (comment 7913665287, approved with nonblocking suggestions), each confirmed by the coordinator there; R93-92, the pull request's description, is the coordinator's. The revision changes what RT1 allows, and declares each change of meaning below. No Owner decision of VTX-012 waits, and this revision accepts nothing: the three RFCs stay Proposed, and acceptance is the coordinator's step by the first row of the RFC skill after review. VTX-031's draft (pull request #92) is not touched, and the shared table does not change.

## Scope and acceptance criteria
A design task: three RFCs, no code. The acceptance text of VTX-012 in `orchestration/tasks/board.json`, clause by clause:

| Clause | Where it is answered |
| --- | --- |
| Evaluate ownership, GC and reference counting | RFC-0001, "Five options against PILLARS.md" (A, A′, B to E) |
| Evaluate errors, generics and aggregates | RFC-0002, "Summary" and "Alternatives" |
| An approved roadmap for v0.2 | RFC-0003: the order of steps, put to the owner as a change to `ROADMAP.md` (Owner decision 9, answered yes on 2026-12-17 as the coordinator reports it); the change itself is owed once the RFCs are in force |
| It waited for VTX-027 | No longer: the owner's decision of 2026-12-11; `depends_on` is empty on `main`. RFC-0003 proposes that the implementation steps wait for VTX-011 and VTX-027 |
| Each of issue #83's mechanisms: accepted, changed, deferred or rejected, with reason and evidence | RFC-0001, "The mechanisms of issue #83" (nine rows), marked "from my knowledge" where it relies on other languages; nothing was measured |
| The compiler–runtime contract after the issue's table | RFC-0001, "The compiler–runtime contract of issue #83" (seven rows) |
| Compare ownership alone, counting, tracing, actor-local collection and hybrids against PILLARS.md | RFC-0001, "Five options against PILLARS.md" |
| Observable semantics before any mechanism and any performance claim | RFC-0001, M1 to M12 and "The move rule", before "The baseline mechanism"; no performance claim |
| Each safety and concurrency invariant: taken, changed, declined or deferred | RFC-0001, "The invariants of issue #83" (seven rows) |
| Choose the baseline, record what is deferred | RFC-0001, "Summary" and the mechanisms table; Owner decisions 3 and 4, on which they rest, answered yes on 2026-12-17 (RFC-0001's header) |
| Reproducible measurements and verification | RFC-0001, V1 to V7 and P1 to P8; step 4's RT1 to RT5 in RFC-0003 |
| "Independent-of-author" review | RFC-0003, Owner decision 12: the owner's choice between offered answers, "Rule on main at acceptance", the review GOVERNANCE.md requires on `main` when the RFCs are accepted, as the coordinator reports it (comment 7913373460). Pull request #90 merged first, so that is both vendors' approval at the exact final head; no Claude review is called independent |
| Coordinated with issue #48 in VTX-013 | RFC-0001's #48 table; RFC-0003, "What this leaves to other tasks" |
| Changes neither v0.1's scope nor any dependency | RFC-0001, "Problem and motivation"; RFC-0002, "Amendments" (every change is v0.2's, by a step) |
| Issue #84: what depends on the target, and whether the semantics stay portable | RFC-0001 and RFC-0002, "Target dependence" |
| Issue #86: native handles, pinning, callback roots, ARC and JNI | RFC-0001, "What the model allows of issue #86" |

## Specification and ADR references
For this step: the files the table under "What this step changed" names, at `8eb90ed`; `GOVERNANCE.md` l.7 to l.13; ADR-0014's Y1; RFC-0004; and pull request #93's comments and reviews, from the copies the coordinator saved, not from GitHub. The rest of this section was written for the eighth revision, with its specification and ADR-0005 lines corrected.

`docs/specification/language-v0.1.md` sections 1 to 7 (l.44 L5, the reserved words, with no `break` or `continue`; l.49 L4; l.104; l.145 S1; l.177 S4; l.205–216 S5 and S6; l.293 C1; l.383 O5; W2's text begins at l.408), the lines as they are at `8eb90ed` (R93-121); `grammar.ebnf` l.9 and l.11 (the six statements); ADR-0002 (D1, D2, D4), ADR-0004 (S1 to S8 and "Requirements"), ADR-0005 (T1 to T5, l.34, l.35, l.81), ADR-0006 (O5, O8), ADR-0008, ADR-0009 (Z1 to Z5); `docs/architecture/compiler.md` (l.6 and l.20); `compiler/ir/mod.rs` l.13–17 and l.29–39 (a value is used only later in its own block; a slot is a function's only storage that outlives a block; the arguments are in the first slots; the check of a load before every store) and `compiler/ir/verify.rs` l.8–14 ("earlier in the same block" is the whole rule for values), read on `6bb415c` for R93-60; `compiler/ir/lower/expressions.rs` l.97–144 (an operand's value is stored in a slot at the end of its block when a later operand leaves that block) and l.146–178 (`&&` and `||` lower to a branch), read for the place-reference question; RFC-0001's M6, M7 and M12 and RFC-0002's A2, A3 and G5 *Data*, on which the answer rests; `PROJECT.md`; `ROADMAP.md` l.7; `PILLARS.md`; `GOVERNANCE.md` l.11; `.claude/skills/vertex-rfc/SKILL.md`, the first row. Issues #83, #48, #84 and #86, read from the coordinator's copies in earlier revisions, not again; they are design input. Pull request #93's comments 7857454853 (the review of `6bb415c`, with the coordinator's dispositions) and 7856168415 (the owner's answer to decision 12), read with `gh api`; the reviewer agent's probe file was not read, its program being quoted in the review. VTX-031's draft at `6eedd3c`, for the shared table. For the fourth commit: comments 7913373460 (the owner's answers, as the coordinator reports them), 7913393354 (the guardian's report) and 7857966406 (the review of `14399e2`), read with `gh api`; section 2.2 of the specification (l.29–37, comments); `grammar.ebnf` l.29–30; ADR-0008 l.43–47; `compiler.md` l.6, l.8, l.19 and l.20; `compiler/ir/mod.rs` l.13–17 and l.27; and #92's record of its decisions 2 and 4 at `34818d1`, as the model for 4 and 11. For the fifth: comments 7913665287 (the review of `b0c0194`, with the coordinator's dispositions) and 7808288048 (the questions of 2026-12-17), read with `gh api`.

## Implementation and files changed
This step, in bytes:

| File | At `8eb90ed` | At `7d4c8dd` | In the commit that holds this text |
| --- | --- | --- | --- |
| `docs/rfcs/0001-memory-model.md` | 43,638 | 46,943 | 52,203 |
| `docs/rfcs/0002-types-aggregates-errors-generics.md` | 44,012 | 49,539 | 52,250 |
| `docs/rfcs/0003-v0.2-roadmap.md` | 45,181 | 51,470 with the last commit | 57,598 |
| `docs/rfcs/0004-target-independence.md` | 53,198 | 53,247 | 53,230 |

What changed in each is under "What this step changed".

### The eighth revision
Sizes in bytes, before this revision (`6bb415c`, where the merge of `main` left the three RFCs as they were at `124df8d`) and after it:

| File | Before | After |
| --- | --- | --- |
| `docs/rfcs/0001-memory-model.md` | 42,414 | 43,662 |
| `docs/rfcs/0002-types-aggregates-errors-generics.md` | 41,969 | 44,041 |
| `docs/rfcs/0003-v0.2-roadmap.md` | 34,899 | 44,880 |

- **RFC-0003**: RT1 (l.39) adds to the place references the storage a frame has at entry for a value larger than a slot holds, and keeps them only in a slot of their function's frame; the new sub-item *Place references across blocks* (l.40) says how one reaches a later block or the next pass of a loop, which one must, and why every other may be made again (the coordinator's question); that no parameter slot holding a place reference is stored to, the hidden result address's among them, and that a returned place reference is the one loaded from that slot (R93-70); and that its sentence on what leaves the frame holds for program functions, pointing to open question 2 (R93-71). RT1's *Descriptors* (l.41) gains use (e), a slot of the function's own frame of the descriptor-reference type, by which a reference reaches a later block or the next pass of a loop on the IR as it stands, and (a) gains the numbers by which a walk names the descriptors it meets; no place reference is made to such a slot or to the slot a descriptor is built in, which keeps other program functions out, runtime ones being open question 2 (R93-71); the lifetime sentence covers slots. *What the rule forbids, and why* (l.42) says why a store in one's own slot is allowed, and that a walk carries its descriptor in one and resolves numbers by a loop of its own (R93-60). RT3 (l.44) says its list does not yet cover a place reference a runtime function receives, and points to the new open question 2 (l.102), which names that gap, storing and offsetting such a reference alike, and the step that decides it (R93-61, R93-71). RT5 (l.46) gains the probe, the walk, place references kept or made again across blocks, and R93-70's `mk` with two variants as negatives, as tests, and its negative "stored in a slot" becomes "a place reference made to a slot that holds one". Owner decision 15 (l.126) says it leaves open the ABI of shared code's `T` (R93-61). The status (l.2), the owner list's bullets (l.106, l.107) and items 4, 11 and 12 (l.115, l.122, l.123) record the questions of 2026-12-17 as summaries, the clauses of 4 and 11 they left out and the owner's "Yes, both", and decision 12's answer as the owner's choice of "Rule on main at acceptance" (the guardian's report; R93-62's wording, which the second commit put in l.2 and l.123, is gone). Step 1's row (l.24) names RT1's rules for the place references it brings, steps 2 and 5 (l.25, l.28) those for tags, payloads and elements, step 4 (l.27) "the rest of RT1", RT1 (l.39) storage had at entry among step 1's references, and l.98 which steps meet RT1's place-reference rules (the guardian's report). Item 4 (l.115), the first owner bullet (l.106), the status (l.2) and the "Reported" bullet (l.108) record only what the two questions about 4 showed, that neither showed its reference to P8, the coordinator's reading of P8 marked as the coordinator's, and that the report at acceptance names it (R93-90). The paragraph proposed for `ROADMAP.md` (l.51) gives the modules RFC at any time and strings after step 5, and l.53 says which answer each sentence follows (R93-91).
- **RFC-0002**: "Tokens" (l.78) and the lists of valid programs that become invalid (l.194) and invalid sources whose first error changes (l.196) say "outside a comment"; l.196 adds labelled arguments, `f(x: 1)`; the amendments list adds ADR-0008 N3 (l.173), RT1's references, kinds of function and rules to `compiler.md` l.6 and l.8 (l.188), slots of up to K words to l.19 (l.189), and a row for `compiler/ir/mod.rs` l.14–15 and l.27 (l.190); the header (l.6) records decision 4's later answer in the words put (the guardian's report; R93-90). "ABI" (l.88) says what it states and points to the new open question 8 (l.219), the ABI of a `T` parameter or result of shared code, named under Owner decision 15 and decided by step 6's record, not answered (R93-61).
- **RFC-0001**: the header (l.5) lists the reviews of `6bb415c`, `c24bd2d` and `14399e2` and the guardian's report on `14399e2`, and (l.6) records decision 4's later answer in the words put, that P8 was not shown, with the coordinator's reading marked as such (R93-90), and decision 12's answer; "Bounded stack" (l.96) says how the walk carries its descriptor from pass to pass and finds one by number: two loops in one function, with no recursion and no allocation, and a fixed frame (R93-60).
- This handoff, rewritten for this revision.

This revision changes no board file, and no source, specification or decision; it merges nothing from `main`.

## Decisions (accepted vs proposed)
All are accepted when the pull request the status names merges, and proposed until then. What this step limits is under "What a guardian should weigh". The rest of this section is the eighth revision's record.

**Changes of meaning in this revision**, each against the text at `124df8d`:
1. **Widened: a descriptor reference may be stored in a slot of its own function's frame whose type is the descriptor reference, and loaded there** (RT1's (e)). At `124df8d` no operation but the build stored one, "in a slot" included, and RT5 tested that refusal. Without (e) a descriptor reference cannot leave the block that defines it on today's IR (`compiler/ir/mod.rs` l.29–34), so the probe's exits and every loop of a walk had no way to reach one. I chose a slot rather than a change of the IR's rule for values to dominance (`compiler.md` l.20): dominance would carry a reference to a later block but not round a loop whose descriptor changes from pass to pass, which needs a slot or a phi node; and a slot leaves the IR's rule as it is, so the step's record adds only the slot's type, by the first row, as it adds its others. The lifetime argument still holds: a slot ends with its frame, and what a reference names outlives that frame.
2. **Narrowed: no place reference is made to a slot that holds a descriptor reference, or to a slot a descriptor is built in.** Otherwise a callee given one could store, through it, a reference to a descriptor of its own frame into its caller's slot, or overwrite a descriptor's words. At `124df8d` nothing said this, place references reaching "a slot" of any type.
3. **Widened: (a) reads, beside the descriptors a descriptor holds, the numbers by which a walk from it names them.** A walk needs the number of the type it descends into, for the back-link it leaves; comparing descriptor references is not an operation, so the number cannot be found by search.
4. **Narrowed, for the implementing step: a walk finds a descriptor by its number by a loop in the walking function, not by recursion and not by a call that returns one** (RFC-0001, "Bounded stack"). At `124df8d` the method was the step's entirely. The reviewer agent argued that only recursion was left; with (e) a loop suffices, and a loop keeps the stack fixed.
5. **Widened: a place reference may be kept in a slot of its own function's frame whose type is that place reference, other than a parameter slot, and loaded there** (RT1, l.39 and *Place references across blocks*). At `06d2050` RT1 said "never stored in memory", which left open whether a slot is memory; the handoff read it as allowing only the parameter slot an argument arrives in. The second commit found one place reference that must cross blocks, the address of storage had at entry, and chose the slot for the same reasons as change 1.
6. **Widened: a place reference may be the address of the storage a frame has at entry for a value larger than a slot holds** (RFC-0002, G5, *Data*). RT1's list at `06d2050` named slots, parts and elements only, so it gave no type to the address through which G5 reaches such a value.
7. **Narrowed: no place reference is made to a slot that holds a place reference.** For the reason of change 2.
8. **Narrowed: no parameter slot that holds a place reference is stored to, the hidden result address's included, the verifier refusing the store; and a place reference a function returns is the value it loads from the hidden result address's slot in the block of the return** (R93-70). `862e17f` let change 5 reach parameter slots, so `fn mk() -> S { let t = S(a: 1, b: 2); return t }` could store the address of `t`'s slot into the hidden result slot and return it, giving the caller a dead slot; and nothing said how the verifier knows that a returned reference is the one received, so the same address kept in another slot and returned also passed. At `124df8d` "never stored in memory" refused the first; the second rests now on a check the text states. I checked the other parameter slots the widening reached: an `inout` or aggregate parameter's slot passes nothing out of the frame, since a place reference leaves only as an argument of a call the frame outlives or as the returned hidden result address, but it is closed the same way, because no lowering stores to it (a write to such a parameter goes through its reference, RFC-0001, M6); a descriptor reference's parameter slot passes nothing out either, since no function returns one, and (e) is left as it is.
9. Not a change of meaning: R93-61 names two gaps, each as an open question with the step that decides it, and qualifies the two sentences that read as complete over them; R93-62 corrects a quotation; R93-71 adds offsetting to open question 2 and says that two sentences hold for program functions.
10. Not a change of meaning: the fourth commit makes three claims true (no valid v0.1 program holds the new tokens outside a comment; the list of invalid sources whose first error changes, with labelled arguments; the amendments list, with N3, `compiler.md` l.6, l.8 and l.19 and `compiler/ir/mod.rs`), makes the steps table say what RT1 l.39 already said, that each step brings the place references it needs and RT1's rules for them, and records the owner's answers.
11. Not a change of meaning: R93-90 narrows the records of item 4 to what the questions showed, and R93-91 makes the paragraph proposed for `ROADMAP.md` say what the owner answered to item 11. Item 4's text, with its reference to P8, is unchanged.

**Changes of meaning of the seventh revision** (`124df8d`, R93-50 to R93-52), still in the text: the descriptor reference as a type of its own; reading by typed operations allowed in program functions; the build's sources including earlier-built descriptors; place references to an enum's tag and payload parts, and moves between place references; the code a descriptor names reached only by RT2's *call*; the rule kept for static descriptors with its reason stated; a work-list entry or back-link naming a type by a number.

**Other choices a reviewer should question:**
- **Why not rebuild a descriptor in each block instead of (e).** A built descriptor could be built again wherever needed, and an argument loaded from its parameter slot, with no new store. It covers the probe but not a walk, whose descriptor changes from pass to pass and is read from another descriptor, not built; so (e) is needed anyway, and one way is simpler than two.
- **Numbers.** "Bounded stack" asks that the step give numbers that a loop finds in a number of passes the source bounds. One way that meets it, a sketch and not a choice: each static descriptor holds a flat table of the descriptors a walk from it meets, with the numbers of their parts' types; a built descriptor's numbers are its own, 0, then those of each descriptor it was built from, in order. `Find` below then makes one pass per level of built descriptors, a depth the type expression bounds, and one at a static descriptor. The flat tables cost static data up to quadratic in the number of types, which the step weighs against ADR-0009's bound; a table per group of types (RFC-0002, A7) is linear but needs a number to say its group as well.
- **Why a slot for the address of storage had at entry, and not storage named as a slot is.** The IR could name that storage, so that any block makes its address again and the backend keeps it where it likes; but that storage is a slot of more than K words, of run-time size in shared code, which G5 *Data* ("a slot of a frame holds at most K words") excludes. Changing G5 is the larger change, and the slot is what G5's "reached through an address" already describes.
- **Made again or kept.** RT1 leaves every other place reference to the lowering. Making one again repeats index checks that cannot fail and reads its descriptors again; keeping it costs a slot and depends, for what it reaches, on M6 as within a block. I did not choose between them.
- **The gaps of R93-61 are named, not designed.** Open question 2 of RFC-0003 is a rule for runtime functions on the shape of note 3; open question 8 of RFC-0002 is the ABI.

## Exact test commands and observed results
This step. The scripts and their outputs are kept outside the repository, in the coordinator's evidence folder (`vertex-evidence/VTX-012/accept/`), so a reviewer who has only the repository repeats them by reading. `<worktree>` is this branch's checkout.

- **The expected changes, written before any edit.** `python3 -I expect.py <worktree>` holds 136 expected changes, each a line with the words it must gain and lose, and 19 invariants. The first 40 were written on `8eb90ed`, where none passed; four were added for the second round and failed on `59067f7` (`expect-base.txt` has all 44 on `8eb90ed`, `expect-second-before.txt` those four on `59067f7`); 20 were added for the guardian's report and failed on `51b3a5e` (`expect-third-before.txt`); 17 were added for the reading and the merge of `3c9bfb5` and failed on `e4d7613` (`expect-fourth-before.txt`); 19 were added for the review of `51b3a5e` and failed on `3d5f9ff` (`expect-fifth-before.txt`); ten were added for the guardian's report on `fe8d7b1`, and nine of them failed there (`expect-sixth-before.txt`), the tenth holding step 7's row to what it already said. Two of the 19 were changed with them, because "step 6 at the latest" came back: one no longer forbids those words, and the other asks for step 6's duty on no condition. Ten were added for the review of `a4b3cd2` and failed there (`expect-seventh-before.txt`), with an earlier one that now asks for step 2 in RFC-0002 l.179. Three more, for A5 and G4, failed on `fdc90c1` (`expect-seventh-second-before.txt`). Four more, all about this handoff, and two invariants came with the merge of `85c8c00`; the four failed on `339a0a3`, and so did one of the two, on the board's base (`expect-eighth-before.txt`). Two more, and two more invariants, came with the merge of `5ad30dd`. The two failed on `f9fbdb0`, with an earlier one changed to ask that `head_sha` is set, and so did the invariants on the board's base and head (`expect-ninth-before.txt`). Seven more, and one invariant, came with the review of `4eb2fb1`. All eight failed there, with an earlier one changed to ask what `head_sha` names now (`expect-tenth-before.txt`); the one on A5 in step 5's row now allows G4 beside it. What this branch changes, the board and RFC-0004 included, is now compared with `5ad30dd`, and the other texts still with `8eb90ed`. On `51b3a5e` the first two rounds' invariant "nothing outside the task's files" failed as well, for the board entry, and now allows VTX-012's base, branch and head and nothing else in that file. The invariant that each row of the list begins as at the base now allows two rows to begin otherwise, l.168 and l.173, by their exact words; I allowed l.173 only after the edit, when the invariant reported it. The invariant that the move rule's table stays as at the base now lets what its `match` row gives differ, and no other row. After the edits, at `88cc361`: 136 of 136 pass and every invariant holds (`expect-after.txt`). The check finds words; it does not show that a sentence is right.
- **The citations.** `python3 -I citations.py <worktree> --handoff` prints each cited line beside its citation: the 41 line citations of the RFCs (none in RFC-0001, 39 in RFC-0002, 2 in RFC-0003), 36 names and quotations cited without a line, and 34 references of this handoff. It also looks up each rule that a row of the list names with a section, 18 of them, in that section. It fails for a line citation in an RFC that its table does not hold. On `8eb90ed` six fail (`citations-base.txt`): RFC-0002 l.190's new citation (l.191 now) and five references of this handoff. On `51b3a5e` the 17 added for the guardian's report fail (`citations-third-before.txt`). On `e4d7613` 13 fail, L4's section among them (`citations-fourth-before.txt`). After the edits none fails (`citations-after.txt`).
- **After the guardian's report on `3ef14c3`** (`vertex-evidence/VTX-012/corrections-3ef14c3/`). No expected change was written before these edits. `citations.py` gives no failure. `expect17.py` is `expect.py` with `main` at `4362656` in place of `5ad30dd`; one of its 136 changes and one of its invariants fail, both as they must. The change asks for the old sentence on what the commits after `head_sha` hold. The invariant says that `main` brought no file whose lines the texts cite, and it brought the specification, ADR-0008 and ADR-0010, as the line on the base says.
- **After the review of `3ef14c3`** (the same folder). `expect18.py` holds 32 expected changes in the RFCs and one line for each of the fourteen findings here. All 46 were written on `0a5e2b0` before the edits and failed there (`expect18-before.txt`); two named a wrong line, which I corrected. At `800c047` all passed (`expect18-after.txt`). `expect17.py` failed there as before, and in one invariant more: the move rule's table now also differs in its `match` row's first cells, by R130b-1. `citations.py` gave no failure.
- **After the reports on `800c047`** (the same folder). `expect19.py` holds 38 expected changes, 25 in the RFCs and 13 here. All were written on `48bdc2f` before the edits and failed there (`expect19-before.txt`); all pass now (`expect19-after.txt`). Two of `expect18.py`'s fail now, on purpose: they ask for `bump` where R130b-20 has `next`. `expect20.py` is `expect17.py` with `main` at `3daf7f0`, and reports the same one change and the same two invariants, for the reasons above. `citations.py` gives no failure.
- **Citations left as they are, pinned by their own words:** the shared table read from `git show 6eedd3c:docs/rfcs/target-independence.md`, under that commit's path; the texts "at `124df8d`", "at `06d2050`" and "at `c24bd2d`"; and the sizes at `6bb415c`. All are in this handoff's record of the eighth revision. No RFC cites a line of an old commit.
- **The shared table,** from its heading to the next heading, in RFC-0003 and RFC-0004: 5,852 bytes each, sha256 `7d90262b0825866ddba4ce7f7e93b290741f11c3bb9f348488b48d8ce3c4a49c`, identical, and unchanged from `8eb90ed`. That covers the whole section: its heading, the opening paragraph, the blank lines and the table. The table's own 16 lines are 5,219 bytes.
- **The owner's sixteen items** in RFC-0003 are word for word those of `8eb90ed`.
- `python3 -I orchestration/check_board.py` and `python3 -I orchestration/check_harness.py`: both exit 0.
- `orchestration/checks.sh` builds the compiler, which this step does not change. Since pull request #125 it also runs the conformance suite on the official command. If it is run on the final head, the result is reported with that head, not here.

### The eighth revision
Decided by hand before the text was changed, as checks of the text: the reviewer agent's probe with `o` on the stack, R93-70's probe `mk` and its variant (refused), one iteration of V7's walk, a `match` whose arm uses a payload part in a loop, and the case that comes closest to needing a place reference kept, lower with only operations RT1 names, every value used in the block that defines it, as `compiler/ir/mod.rs` l.29–34 asks; RT5's tests say what RT1 now says; RFC-0003 l.2, l.107 and l.123, RFC-0001 l.6 and the criteria table give decision 12's answer as the owner's choice of "Rule on main at acceptance", and none gives the coordinator's earlier reading; the shared table keeps its 5,522 bytes and sha256 `4dc28ed6…dcb8`. No v0.2 compiler exists, so nothing was compiled and no model was run.

The probe, `fn h[T](owned x: T, c: Bool) -> i64 { let o = Some(x); if c { return 1 } return 0 }`, as shared code at an owning `T`. with `o` kept on the stack. `Option[T]`'s size is known only at run time, so `o` is reached through an address, its storage had at entry (RFC-0002, G5, *Data*). Slots: `p0`, `p1`, `p2`, the parameters; `sO`, where `Option[T]`'s descriptor is built; `sd`, a descriptor reference (e); `so`, a place reference at `Option[T]` (RT1, *Place references across blocks*).

```text
fn h·shared(dT: descriptor reference, x: place reference at T, c: Bool) -> i64    program function
b0  dT = load p0                        the argument, in its parameter slot
    dO = build Option[·] from dT in sO  (b): dT is its source
    store sd <- dO                      (e)
    o  = stack storage for Option[T]    (a): size and alignment from dO; had at entry, probed
    store so <- o                       kept: nothing later names that storage again
    pr = reference to o's Some payload  (a): its offset, from dO
    xr = load p1                        x, from its parameter slot
    move xr to pr, at T                 (a): the size, from dT; x is moved-from (V3)
    mark o as Some                      (a): how dO says the variant
    cv = load p2
    branch cv, b1, b2
b1  dO = load sd                        (e): the entry block's descriptor reaches b1
    o  = load so                        the place reference made in b0
    destroy(o, dO)                      (c); M5: o goes before the return
    return 1
b2  dO = load sd                        (e)
    o  = load so
    destroy(o, dO)                      (c)
    return 0
```

`x` is passed as an address, as "ABI" passes an owning value; whether shared code's `T` is passed so is RFC-0002's open question 8, and the lowering assumes it. Each value is used only in the block that defines it. The check of a load before every store sees `sd` and `so` stored in `b0` before each load in `b1` and `b2`. `o` is the case that must: made by one operation at entry, it has no root a later block could make it from. `dT` is stored only by the build, into `dO`'s words; `dO` only into `sd`, by (e); neither is returned. As RFC-0003's open question 2 says, `destroy` is given `o`, a place reference into `h`'s frame, which no rule of RT1 or RT3 yet covers for a runtime function.

One iteration of V7's walk: destroying a value of a group of two types, `struct A { bs: Array[B] }` and `struct B { xs: Array[A] }`, given the value and its descriptor `dR`. Slots: `p0`, `p1`, the parameters; `cur` and `up`, pointers; `at`, `n` and `left`, integers; `dcur` and `look`, descriptor references (e). Where pointer reversal keeps its links and back-links is the step's method (RFC-0001, "Bounded stack", from my knowledge); only what crosses a block is shown in full.

```text
L     d  = load dcur                    (e): the descriptor of what the walk is at, from the last pass
      c  = load cur ; i = load at
      m  = how many owning parts d gives the value at c    (a)
      branch i < m, Down, Up
Down  d  = load dcur ; c = load cur ; i = load at ; k = load n ; u = load up
      q  = c + the offset of part i, as d gives it         (a); inside c's block (RT3)
      dq = the descriptor d holds for part i               (a)
      r0 = load p1                      dR, from its parameter slot
      kq = the number a walk from dR names part i's type by, given k    (a), a read of dR
      b  = load q                       RT2 load: the block part i owns
      keep in b the link u, the number k and i + 1          a pointer and integers, no descriptor's address
      store cur <- b ; store up <- q ; store at <- 0 ; store n <- kq
      store dcur <- dq                  (e)
      jump L
Up    when every part of the value at c is done: read from c's block the parent's number kp,
      its next part j and the link above it; free c's block; store cur, up, at <- j, n <- kp
      r0 = load p1
      store look <- r0 ; store left <- kp                   (e)
      jump Find
Find  dl = load look ; r = load left
      branch r == 0, Found, Next
Next  dl = load look ; r = load left
      (dk, rk) = the descriptor dl holds that r leads to, and r's number there    (a)
      store look <- dk ; store left <- rk                   (e)
      jump Find
Found dl = load look
      store dcur <- dl                  (e)
      jump L
```

Every descriptor reference that crosses a block goes through `dcur` or `look`, slots of the walk's own frame; none is stored in a block or returned; the back-link holds integers and a pointer. Both loops keep a fixed frame and allocate nothing; `Find`'s passes are bounded as the numbers allow (above), so "Bounded stack" holds.

Every other place reference may be made again in each block that uses it. Two lowerings show the cases that come closest to needing one kept, both made again with only RT1's operations. First, a `match` whose arm uses a payload part on each pass of a loop: `fn g(inout a: Array[Option[Array[i64]]], i: i64) -> i64 { let mut k = 0; match a[i] { Some(p) { while k < len(p) { k = k + 1 } } None { } } return k }`. Slots: `p0`, `p1`, the parameters (`p0` a place reference, by "ABI"); `si`, the index as evaluated; `sk`, `k`.

```text
b0  k0 = 0 ; store sk <- k0
    iv = load p1 ; store si <- iv        the index, evaluated once (M12)
    ar = load p0
    e  = reference to element iv of ar   checked against len(ar); the match borrows a[i] (M7)
    t  = the tag of e
    branch t is Some, bW, bX
bW  ar = load p0 ; iv = load si          the next pass comes back here
    e  = reference to element iv of ar   made again: the check passes, since nothing writes a (M6)
    pp = reference to e's Some payload   the arm knows the variant
    n  = len(pp) ; k = load sk
    branch k < n, bB, bX
bB  k = load sk ; k1 = k + 1 ; store sk <- k1
    jump bW
bX  k = load sk
    return k
```

Second, an `inout` argument before an argument whose `&&` branches: `f(inout a[i], b && c)`, where today's lowering stores an earlier operand at the end of its block when a later one leaves it (`compiler/ir/lower/expressions.rs` l.97–144). M12 locates `a[i]`, and checks `i`, before `b` is evaluated, and the `inout` borrow covers `b && c`. The lowering checks in the first block and makes the reference again in the block of the call, from `p0` and the index kept in `si`; the check passes again because M6 lets nothing in `b && c` write `a`. Keeping it in a slot instead (`store se <- e`, `e = load se`) is what RT1 also allows, and what today's `operands` would do unchanged.

Neither must keep a place reference: each has a root in a slot or a parameter slot, its index in an integer slot, and a borrow that keeps its path unchanged. Nor does a loop over an array's elements in program code, `while j < len(a) { bump(inout a[j]); j = j + 1 }`, whose body makes `a[j]`'s reference from `a`'s slot and `j`'s in the block that passes it. `o` in `h` has none of these, as RT1 says.

R93-70's probe, checked by hand against the third commit's text, before it was written, as refused: `fn mk() -> S { let t = S(a: 1, b: 2); return t }`, with `p0` the hidden result address's slot and `st` `t`'s.

```text
b0  store 1, 2 into st's fields
    r  = reference to slot st
    store p0 <- r                       refused: p0 is a parameter slot that holds a place reference
    h  = load p0
    return h
```

Its variant keeps `r` in a slot `sk` of its own instead (`store sk <- r`, allowed) and returns `load sk`: refused at the return, which takes only a value loaded from `p0`. The lowering the ABI asks for writes `t` through `load p0`, then returns `load p0`, and passes.

- The shared table, from its heading to the next heading, extracted with `/usr/bin/python3 -I` from this revision's RFC-0003 and from `git show 6eedd3c:docs/rfcs/target-independence.md`: 5,522 bytes each, sha256 `4dc28ed66ccd64adb4a08772b7c21d64c284068c64af50fac1a51e3dc314dcb8`, unchanged by this revision.
- `orchestration/checks.sh`, with `PATH=/usr/bin:$PATH`, is run once on the commit that holds this revision, after it is made, with its log in `/tmp/claude-1000/s/865087455363/scratchpad/checks-012/`, and reported to the coordinator with the commit's SHA, not quoted here, since that would take a further commit.

## Skipped tests and why
No code was written, so the task has no tests of its own. The lowerings above are checks of the text by hand, not tests. "Expectations written before the implementation" applies only as the checks named at the head of the section above.

## Correctness/security review notes
- Every statement about another language, runtime, platform or ABI is marked "from my knowledge, not checked here". This revision adds none.
- The memory-safety claim rests on M3 to M7, M12, the move rule and its two premises (S5; no `break` or `continue`), A7, G5's instantiation rule, the ABI's two address rules, a correct compiler and runtime, step 3's probes and step 4's RT1 to RT5, now with RT1's rules for descriptor references in every function and for place references across blocks, each kept only in its function's own slots. It is argued and to be tested (V1 to V7, RT5), not proved. RFC-0003's open question 2 is a hole in that argument until a record closes it, and RFC-0001 l.179 now says so.

## Known limitations and outstanding questions
- Nothing was measured: K, the code-size budget, P's workloads, RT4's bound.
- A7 and G5's instantiation rule refuse some well-typed programs; a later RFC may widen them.
- Open questions remain in each RFC: how an explicit discard is spelled, what a call with nothing to return gives, whether a form moves a whole variable into a `match`, the ABI of shared code's `T` (RFC-0002, 1, 6, 7 and 8), a place reference a runtime function receives (RFC-0003, 2), a descriptor built in a frame for generic types that contain each other (RFC-0003, step 6's row), whether `match` becomes an expression, equality by declaration, L9.
- The place-reference question left open at `06d2050` is answered in RT1, *Place references across blocks*. Not checked: whether a lowering of every v0.2 construct, rather than the four checked here, needs no other place reference kept; and whether the index checks a reference made again repeats are removed by any later pass.
- Not decided: whether step 1's specification text will make a label a matter of syntax, for instance by the capitalisation question L9; RFC-0002 l.199 now states its example under that condition.
- Not decided: which RFC is user generics' own (RFC-0003, open question 3).
- Not checked: the issues' texts; whether a descriptor needs code for comparison as well as for destroying and copying; whether a numbering exists that a loop finds within ADR-0009's bound on size (a sketch is above, not proved; RFC-0001 l.96 now says that it is not shown); pointer reversal's bookkeeping for arrays of inline values, which the walk above leaves to the step; the reviewer agent's probe file.

## Review findings and resolution
Of this step there are the guardian's reports on `51b3a5e`, `fe8d7b1` and `a4b3cd2` and a reviewer agent's reviews of `51b3a5e`, `a4b3cd2` and `4eb2fb1`, all answered under "What this step changed", as are the points carried from pull request #93. What follows is the record of the eighth revision.

The findings of the review of `6bb415c`, each verified against the text and `compiler/ir/` before it was changed:

| Finding | Verified | Where it is answered |
| --- | --- | --- |
| R93-60, a descriptor reference cannot reach a later block or the next pass of a loop on today's IR, and "Nothing needs more" was not true | True: `compiler/ir/mod.rs` l.29–34 and `verify.rs` l.8–14 allow a value only later in its own block, a slot being the only way between blocks, and RT1 at `124df8d` refused every store of one in a slot | RFC-0003, RT1's *Descriptors* (l.41, (e)) and *What the rule forbids, and why* (l.42); RT5 (l.46); RFC-0001, "Bounded stack" (l.96); the lowerings of `h` and of the walk above; changes of meaning 1 to 4 |
| R93-61, the gaps of the previous handoff written only there | True: RT3's list and RFC-0002's "VTX-012 states it" read as complete over them | RFC-0003, open question 2 (l.102) and RT3 (l.44); RFC-0002, open question 8 (l.219) and "ABI" (l.88); RFC-0003, Owner decision 15 (l.126) |
| R93-62, l.121 and l.105 dating the coordinator's reading of decision 12 differently | True | Answered in `06d2050` with comment 7856168415's wording; that wording was replaced in the fourth commit by the owner's choice (comment 7913373460), in l.2, l.107 and l.123 alike |
| R93-63, the pull request's description | The coordinator's | Not in these paths |
| The coordinator's question after `06d2050`: must a place reference reach a later block or the next pass of a loop? | Yes, one: the address of storage had at entry for a value larger than a slot holds, which `h` with `o` on the stack needs at each exit; every other checked case (RT5's examples, a `match` whose arm uses a payload part in a loop, an `inout` argument before `&&`, a loop over an array's elements in program code, which makes each element's reference in the pass that uses it) can be made again | RFC-0003, RT1 (l.39) and *Place references across blocks* (l.40); RT5 (l.46); the lowerings of `h`, `g` and `f(inout a[i], b && c)` above; changes of meaning 5 to 7 |

The findings of the review of `c24bd2d` (comment 7857872032), each verified against the text and the reviewer agent's probe file before it was changed:

| Finding | Verified | Where it is answered |
| --- | --- | --- |
| R93-70, the slot of the hidden result address could be stored to, so `mk` returned the address of its own dead slot | True: at `c24bd2d` l.40 let a place reference be kept in any slot of its own frame, "as its parameter slots hold the place references it is given", and no sentence said how a returned reference is known to be the one received | RFC-0003, *Place references across blocks* (l.40); RT5 (l.46), the probe and two variants as negatives; change of meaning 8 |
| R93-71, l.40's and l.41's sentences that nothing leaves or reaches a frame's slots hold only for program functions, and open question 2 named storing, not offsetting | True: RT1's "never … offset" binds program functions only | RFC-0003, l.40 and l.41 say so and point to open question 2 (l.102), which names offsetting |
| R93-72, the pull request's description | The coordinator's | Not in these paths |
| The observation that a descriptor reference does not say which type it describes | Recorded by the coordinator as V2's to catch; no text changes | Not in this revision |

The points of the specification guardian agent's report on `14399e2` (comment 7913393354) and the owner's answers the coordinator reports (comment 7913373460), each verified against the text and `main` at `576d2f4` before it was changed:

| Point | Verified | Where it is answered |
| --- | --- | --- |
| Decisions 4 and 11: the words shown on 2026-12-17 were summaries that left out a clause of each, and RFC-0003 l.106 said each question carried "this list's recommendation" | True, by comment 7913373460, which quotes both clauses and corrects comment 7808288048 | RFC-0003, l.2, l.106, item 4 (l.115) and item 11 (l.122), with the owner's "Yes, both"; RFC-0001 l.6 and RFC-0002 l.6 for 4; item 4's records narrowed by R93-90 below |
| Decision 12: the coordinator's reading of "Governance" and the recommendation's "when the RFCs come to be accepted" differ if #90 merges first | True, by comments 7856168415 and 7913373460; the owner has since chosen "Rule on main at acceptance" | RFC-0003, l.2, l.107 and item 12 (l.123); RFC-0001 l.6; this handoff's criteria table and "Owner approval"; no file in these paths holds the earlier reading now |
| "No valid v0.1 program holds `.`, `[`, `]` or `?`" holds only outside comments | True: section 2.2 lets any code point appear in a comment, and a comment is not a token | RFC-0002, l.78, l.194 and l.196 |
| Invalid sources whose first error changes leave out labelled arguments | True: `grammar.ebnf` l.30 makes each argument an expression, so `f(x: 1)` is a `syntax` error in v0.1; A1's constructors take labelled arguments, and v0.1 resolves names in the checking phase | RFC-0002, l.196 |
| Amendments: ADR-0008 N3, `compiler.md` l.6, l.8 and l.19, `compiler/ir/mod.rs` l.27 | True: N3 (ADR-0008 l.45) limits "a block or an expression" only; `compiler.md` l.6 has values of `i64` and `Bool` only and l.19 eight-byte slots; `ir/mod.rs` l.27 says "A value is 64 bits wide". I also found `ir/mod.rs` l.14–15, slots as a function's "only storage that outlives a block", which storage had at entry changes | RFC-0002, l.173, l.188, l.189 and the new row l.190 |
| Step 1 brings hidden result addresses, but only step 4's verifier "gains RT1" | True: RT1 l.39 already gave step 1 references to slots and fields, and the table did not | RFC-0003, step rows l.24, l.25, l.27 and l.28; RT1 l.39; l.98 |
| #92's signing-tool exit status | #92's implementer agent's | Not in these paths |

The findings of the review of `b0c0194` (comment 7913665287), each verified against the text and comments 7808288048 and 7913373460 before it was changed:

| Finding | Verified | Where it is answered |
| --- | --- | --- |
| R93-90, item 4 recorded wider than the reports: its reference to P8 was in neither question | True: comment 7808288048 quotes the question of 2026-12-17, "until a design (UI, data, actors) shows the need with evidence", and comment 7913373460 the question of 2026-12-18, "it comes later through an RFC that adds it as a new kind of type by amendment"; neither names P8. RFC-0002 l.6, "the clause it left out stands", was as wide, the clause as comment 7913373460 quotes it holding P8 | RFC-0003, l.2, l.106, item 4 (l.115) and the "Reported" bullet (l.108); RFC-0001 l.6; RFC-0002 l.6; this handoff's owner tables |
| R93-91, the paragraph proposed for `ROADMAP.md` put modules after step 5, the alternative the owner turned down | True: l.51 read "then user generics, strings and modules, each after its own RFC" | RFC-0003, l.51 and l.53 |
| R93-92, the pull request's description | The coordinator's | Not in these paths |

Earlier findings (R93-1 to R93-32, R93-40, R93-41, R93-50 to R93-52, R93-GPT-3 to R93-GPT-5, G9293c-1 to G9293c-7, G9293d-1, G9293d-2 and G9293d-3's part on RT1, R92-41's part on #93, the coordinator's three notes of 2026-12-17, and the reports on `55116ac` and `d49e9a8`) were answered in `8309ade`, `9eb3a32`, `a65e5e1`, `026fa81`, `b9c6736`, `1915808`, `d38f1a2` and `124df8d`; the reviewer of `6bb415c` found R93-50 to R93-52 answered, the reviewer of `c24bd2d` R93-60 to R93-62, the reviewer of `14399e2` (comment 7857966406) R93-70 and R93-71, with one finding, R93-80, on the pull request's description, which is the coordinator's, and the reviewer of `b0c0194` the guardian's points and the owner's answers as recorded in `b3c8487`, but for R93-90 and R93-91.

The owner's answers, as the coordinator reports them, and where each is recorded:

| Owner decision | Recorded in |
| --- | --- |
| 3 and 4 | RFC-0003's owner list (first bullet, l.106, and items 3, 4, l.114, l.115, 4 with its later answer as put, its reference to P8 not shown, l.108); RFC-0001's header (l.6); RFC-0002's header (l.6, 4) |
| 9, 10 and 11 | RFC-0003's status, Summary, "Proposed change to `ROADMAP.md`", step 8, "Conformance tests", the modules paragraph, the owner list (l.106, items 9 to 11, 11 with its clause answered later, l.122) and "Owed" |
| 12 | RFC-0003's status (l.2), the owner list's second bullet (l.107) and item 12 (l.123); RFC-0001's header (l.6) |

## Next ready tasks and blockers
**Before the merge:** the four things the status names, at the final head. No Owner decision of VTX-012 waits.

**What follows acceptance.** None is made by this change, and each is a reviewed change of its own (RFC-0003 l.111):
1. `ROADMAP.md` gains the paragraph of RFC-0003 l.51 under its table and changes no row (answers 9 to 11).
2. Board tasks for steps 1 to 5. Step 1 waits for VTX-011, VTX-027 and VTX-031's R0 and R1; step 4 for step 3 and R2 to R4. The task whose record first lets the runtime take a place reference, into its caller's frame or to an element, has the answer to open question 2 as an acceptance criterion, before its code; step 6's task has it whether or not it passes one, unless an earlier record answered. A proposal for the five tasks was given to the coordinator with this change; it is not part of it.
3. A board task for the modules RFC at any time, and one for the strings RFC after step 5 (answer 11).
4. The FFI task, from the shared table's row. RFC-0004, which it also waited for, is accepted. Its acceptance also names the C-layout part of amending ADR-0005 l.34 (RFC-0004 l.66; RFC-0002 l.184).
5. VTX-013's board entry gains what the shared table's last row lists, P8's gate among it.
6. RFC-0003's open question 3 is answered before step 6's record.
7. `README.md` l.90 and l.94, as the file is at `4362656`, call the three RFCs proposed and their acceptance open. Both lines are untrue once this merges; the coordinator changes them after it.
8. RFC-0002's open question 4 is answered in step 1's record, before its code.

## Owner approval if applicable
Sixteen matters, in one list: RFC-0003, "Owner decision". None waits for an answer. The answers accept no text, and each is as the coordinator reports the sessions (comments 7808288048, 7856168415 and 7913373460).

### What the coordinator reports to the owner at acceptance
The owner may overrule any of it. The guardian's report says exactly what changes for a user; this is the list of matters.
- **All of RFC-0002 is accepted now, G included, which is user generics,** and all of RFC-0001 and RFC-0003, not part by part as pull request #93 had it. Each step's specification text and records still need their own acceptance.
- **Three changes outside the sixteen items:** an index out of range is a trap with a message of its own and status 70 (item 7 says "traps unchanged", which means that a trap still ends the process); from step 3, exhausting the stack never writes outside it, though how it ends stays undefined; and the IR's rules: RFC-0001's V3, by which every owned value is moved, returned or destroyed exactly once on every path, and RT1 to RT5, for program and runtime functions. V3 also covers what a function is given: the IR's signature says for each such place whether the function may read it, change it, take it or has to fill it, and the compiler's verifier checks that. These rules are the compiler's own, and no program gets another meaning by them.
- **1, 2 and 16, the memory model:** values copy or move and are never shared; each heap value has one owner; the order in which a place is evaluated, so that `a[9][1 / 0]` traps for the division. A `match` on a variable whose type owns memory borrows it, and the arms cannot change it. On a variable of a plain type it works on a copy, and an arm may change the variable.
- **5:** running out of memory is a trap with a message of its own and status 70, guaranteed only as far as T1 guarantees any trap.
- **6, 7 and 8, the types:** structs, enums and `Array[T]`; errors as values, with no exceptions; generics checked where they are defined. 6 and 8 each refuse some well-typed programs.
- **Left open, for step 1's record:** whether two values of a struct or an enum can be compared with `==` at once, or only if the type declares it (RFC-0002, open question 4). The RFC proposes that it declares it. Nothing is decided by the acceptance.
- **13:** new reserved words make some valid v0.1 programs invalid.
- **Not every conformance test of v0.1 keeps its expected result** (RFC-0003 l.69). Three things change: some valid programs become invalid, by 13's words; some invalid programs become valid; and some invalid programs get another first error. Six fixtures of today's suite are known to be affected, and six more may be, depending on answers that are still open. The step that causes such a change names each test that it changes.
- **14:** ADR-0004's requirement of no data-flow analysis is amended for the move rule. The same requirement asks for rules checkable "in one pass over the syntax tree", and that is amended too, for recursive types and recursive instantiation (RFC-0002 l.179), which item 14 does not name.
- **15:** the calling convention for aggregates and `inout`. It leaves open how shared code passes a `T` (RFC-0002, open question 8).
- **4, its reference to P8,** which neither question to the owner showed. Quote it: "No claim for multicore or actor performance, and no decision for or against counted sharing, a collector or shared immutable storage, before these are measured under P1 to P7". It also asks for a prototype of any proposed reference type, and it binds VTX-013. That P8 is what "shows the need with evidence" makes measurable is the coordinator's reading, not something the owner approved. P8 binds decisions made after this RFC. That v0.2 has no reference counting and no tracing collector is this RFC's own choice, on item 3, and nothing was measured for it.
- **A question the RFCs leave open, on user generics:** RFC-0003's open question 3. The owner answered yes on 2026-12-17 to "generics, strings and modules each after its own RFC". Step 6 names RFC-0002's section G. RFC-0002 names strings, modules and interfaces as needing RFCs of their own, and not generics. The RFCs do not say whether G is that RFC or another is owed. G is accepted either way, and steps 1 to 5 do not depend on the answer.
- **A known gap, not an owner decision:** RFC-0003's open question 2. Until a record answers it, no rule limits what a runtime function does with a reference into its caller's frame or to an element, so no step may give it one. Step 6's record answers it at the latest.
- **A known gap, for generic types that contain each other:** RFC-0003, step 6's row. Code shared between instantiations builds the descriptor of a type it names from descriptors it already has. For two generic types that contain each other, each seems to need the other's first. Nobody has shown a way or shown that there is none. Step 6's record answers it, with a test. No step before 6 has user generics.
- **A known gap, in how a walk numbers types:** RFC-0001, "Bounded stack". Destroying, copying or comparing a deep value without deep recursion rests on giving each type a number that a loop can look up. That such numbers exist within ADR-0009's bound on size is not shown. The record of the step that implements the walk shows it.

3, 9, 10, 11 and 12 were answered, and 4 but for its reference to P8. VTX-031's Owner decision 11 (no 32-bit native target in v0.x until demand is shown), which these RFCs cite, was answered as recommended in two parts: on 2026-12-17, and on 2026-12-18 its clause that `i64` lengths and indices stay unchanged on such a target (RFC-0004 l.197).
