# Engineering handoff

Task ID: VTX-060
Primary: Claude (Claude Code; the infrastructure session)
Reviewer: a Claude reviewer agent, a same-vendor agent review, approved `f26a92bbdbfd170e45791dcdfe4356bcad0bdd56` with five suggestions (R060-1 to R060-5), and the coordinator asked for one more round on them. It requested changes at `dad6748db14f28b86f023957262a444860d710a4` for one finding, R060-6, with three smaller ones (R060-7 to R060-9), and approved `049600b09f6946457a6b18cbc4abd15ce9e1eabc` with three suggestions (R060-10 to R060-12). It approved `f1f8ac744a801cb083afc0a5c5bffa3bfdf17bf5` with two (R060-13, R060-14), and `bafe245e5724b37f3e400e0ec65bcc5e919d3e47` with one (R060-15). ChatGPT requested changes at that head for one finding, R148-GPT-1. The reviewer agent approved the fix, at `b256979df2244876f30c89bc83370ff0707c030a`, with one suggestion (R060-16). Asked by the coordinator about what Git never names, ChatGPT wanted it refused. The reviewer agent approved that, at `fbec8f44ce82d8b1b6cd80ce95aeb95a95ade4bb`, with one suggestion (R060-17), and `0d135d2e8e398228e641f1cbf1b876b5adc7c5e4` with one (R060-18). A Claude agent that stood in for ChatGPT, a same-vendor agent review as well and not ChatGPT's, approved that head with three (S148-1 to S148-3).
Branch: `fix/VTX-060-clean-means-clean`
Base SHA: `63341a780f8e47df16ed7ac88a6fec2f352561f8`, the head of pull request #143 (VTX-056). `main` at `8f05549`, which is #143 squashed and has the same tree, is merged in
Head SHA: the coordinator is told it; a file cannot name the commit that holds it.
Commits:
- `f664350`: the tests, failing; `7548c09`: a correction of their stand-in for Git, whose note of one question took the place of another's;
- `c0cb1a5`: the two scripts;
- `1cec361`: the tests ask each script in a checkout of its own, and of a file in conflict: two planted defects in `checks.sh` had survived;
- `8eb11b4`, `2693020`: the user's own ignore list and `core.fileMode`, which the coordinator found on reading `1cec361`, the rows first;
- `8d0b066`: the merge of `main`; `f26a92b`: this file and the board entry, as first reviewed;
- `e59ab06`, `0dfd81e`: R060-1, R060-2, R060-3 and R060-5, the tests first; `afe20cf`, `8c36a05`: three more rows; `dad6748`: this file and the board entry, as reviewed the second time;
- `2d629a6`, `348a5f7`, `e6e0ae1`: R060-6, R060-8 and R060-9, the tests first; `592d40e`: this file;
- `bdb9551`, `6e37413`, `317b9f0`: a case of its own for a Git before 2.41; `049600b`: this file and the board entry, as reviewed the third time;
- `eceef24`, `3ef31e4`: that case is gone again, the tests first, since such a Git can tell the changes too (R060-10 to R060-12);
- `9c5b478`, `857edff`, `bafe245`: the coordinator's: `main` at `4362656` and at `3daf7f0`, and the two names that the list of all checks needed;
- `705bdae`: `main` at `9e071a0` (#149, records only); `848d2c9`, `846c6b3`: R148-GPT-1, the tests first; `0cc467a`: this file and the board entry;
- `b256979`: the coordinator's: `main` at `6790537`, records only; `d7a61ef`: the test of R060-13;
- `f82fdd1`, `d0087bc`: what Git never names is refused, the tests first; `fbec8f4`: this file and the board entry;
- `0d135d2`: this file alone, for R060-17;
- `2653daa`, `b853634`: S148-1 and S148-3, the tests first;
- then this file and the board entry.
Status: approved at `0d135d2e8e398228e641f1cbf1b876b5adc7c5e4` by both agents. Since then both scripts ask twice, with tests. So the head needs the reviewer's look at the difference, and ChatGPT's formal review. `main` at `679053746cca86ec805de6898cc6213540895e55` is merged in.

## Scope and acceptance criteria
VTX-060's entry in `orchestration/tasks/board.json`: R056-9 and R056-10 from the review of pull request #143.

| Part | Shown by |
| --- | --- |
| 1. R056-9, a change that Git is told not to show, and R060-1 to R060-3 | `tools/cli/tests/recipe/clean.rs`, with the real Git; rows of `release_recipe.rs` and `recipe/identity.rs` for a Git that fails and for a stop |
| 2. R056-10, the four defects | `checks_goes_on_after_any_other_check_has_failed` in `recipe/identity.rs`; the stand-in for Git in `recipe/mod.rs` |

## Specification and ADR references
ADR-0015, condition 2: the official command is what the recipe says it is. ADR-0011, X3, for `checks.sh`: see the review notes.

## Implementation and files changed
- **`release-build.sh`, `changes()`**: asks `git status` in a repository made for the question, in a temporary directory: a `HEAD` with this commit, the objects of this checkout, and an index made of the names that this checkout tracks (`git ls-files -s`), without the times and marks it keeps of them. So Git reads every file. That repository has no settings, no attributes and no replaced commits, and Git is given no `HOME` and told to leave out the machine's settings and attributes. The `.gitattributes` files in the checkout are left out in two ways (R060-6): the `info/attributes` of that repository undoes each attribute by which Git converts a file, and `GIT_ATTR_SOURCE` names the tree without files in their place.
- **An empty answer counts only where Git has looked everywhere** (R148-GPT-1). Git passes over a directory that it may not read, with a warning on standard error and status 0. Now one word on standard error from any call of Git in `changes()` means that Git cannot tell. Its own words are shown, then the recipe's reason, and the status is 1. The same holds where the checkout tracks a repository within it: Git then asks that one, by its own index and settings, and says nothing of it.
- **What Git never names is refused as well**: anything named `.git` below the top, a pipe, a socket, a device. No revision can hold one, and Git passes over it without a word. `find` looks for them by name and type. It opens no file and follows no link. Git is asked of each directory and of each such thing whether the checkout ignores it (`git check-ignore`), in the same repository made for the question and with the same list, so there are no ignore rules of ours. What is ignored is not entered. What is found is named in the reason, with control characters made visible. A directory without files is let pass: it adds no file.
- **Of the checkout's own** the question takes over one list, `.git/info/exclude`.
- **`release-build.sh --revision`** is new: it prints the line of the revision, and builds nothing.
- **Git is asked twice** (S148-1), before the files are read and after: by the recipe around Cargo, and by `checks.sh` after the check before Cargo and at its end. The revision is named alone only where both answers are that, and of the same commit. Where only the first saw changes, its line is printed, in the words there are. Where both did, the second's. Another commit than before is a failure that names both. Where the first look fails, nothing is removed, built or checked. The rule is in one place: `--revision` takes the line of an earlier look.
- **`checks.sh`** asks the recipe for that line, and no longer asks Git itself. Its function `git`, its look at the top level and its own count are gone. Where the recipe cannot tell, `checks.sh` prints `FAIL  revision` with the recipe's reason and gives status 1, as before, with Git's words above it. Git may still warn where it names the commit, as it does in a checkout with a branch named `HEAD`; that stands above the revision (R060-8).
- **What they print**: `<revision>` alone, or `<revision> with 2 uncommitted or untracked file(s): NOT the revision alone`, the words that were there before this task. Every file of an added directory is counted (R060-5).
- **Temporary directories**: where none can be made, both scripts refuse and say so. Both remove theirs when they are stopped by HUP, INT or TERM; `checks.sh` left its log there in `dash`.
- **Tests**: `recipe/clean.rs` is new (599 lines). `recipe/mod.rs` has 415 lines, `recipe/identity.rs` 456, `recipe/scripts.rs` 258, `release_recipe.rs` 500. They are one test binary as before. `TMPDIR` is now a directory of the case, and every run of a script has to leave it empty.

Against `main` the two scripts together have 72 lines more. In `common/mod.rs` the notice that a test skips itself for root is now seen also where the test passes.

## Decisions (accepted vs proposed)
Mine, for the review to accept or not:
- **A repository of its own, and not the settings closed one by one.** The coordinator proposed a fresh index in this checkout's repository. That holds for times and marks, but every setting that can hide a change would still have to be named, and `.git/info/attributes` cannot be turned off at all. In a repository of its own none of them is there, those not thought of included.
- **Two ways to leave the attributes out**, and neither is enough alone. `info/attributes` goes before every `.gitattributes` in each version of Git, but it has to name the attributes: `text`, `crlf`, `eol`, `ident`, `filter` and `working-tree-encoding`. `GIT_ATTR_SOURCE` covers also one that a later Git adds, but a Git before 2.41 passes over it. Such a Git has no attribute beyond the six. So for the attributes the script has no case for an older Git, and does not ask for its version. It does not ask anywhere. For what Git never names the version does matter, before 2.26: R060-17, in the limitations.
- **The files are compared byte for byte**, also where the revision itself has attributes. The two `.gitattributes` of today only turn conversion off, so nothing changes for them. If one with `eol=crlf` or a filter is ever committed, a checkout in which Git has converted a file will be called changed, since what is built is then not what the commit holds. Whoever commits such a file has to change this with it.
- **The names come from this checkout's index, and not from the commit.** With the commit's names, a file that is staged although an ignore rule covers it would no longer be told of, which a plain `git status` does.
- **One place.** `checks.sh` asks the recipe, so there is one way to ask and one to test. By itself the recipe's `--revision` starts nothing but Git.
- **No list of harmless warnings**, as the coordinator decided. It costs two cases that are not ordinary, in the limitations below.
- **A tracked repository within the checkout is refused, changed or not.** Its marks, its settings and its own ignore list can each hide a change, as they could here, and where its `.git` is gone Git does not look at all. To ask each of them in the same way would be a second recipe. This repository has none.
- **`find` and `git check-ignore`, and not `git ls-files` or a list of our own.** No command of Git names a pipe. `check-ignore` is asked once for each directory that is not ignored, about a hundred here, and not once for a list of them all: that would mean walking through `target/` first, and through worktrees under an ignored path.
- **An ignored directory that may not be read stays the revision alone.** It is not entered, so nobody is refused for it. What it holds is under the one exception, readable or not.
- **`checks.sh` asks twice as well.** Its last line names the revision that the checks ran on, and the first of them read the files minutes before. So a change put back in between passes there more easily than in the recipe.
- **Another commit than before is refused, and not told.** There are no words for it, and neither of the two can be named: part of what was built or checked may be the one's and part the other's.
- **Say it, and do not refuse**, where Git can tell. The recipe builds with uncommitted files today and says so. A refusal would also shut out a sparse checkout.
- **A marked file counts where it is changed**, and not for its mark. Git now reads it, so nothing has to be guessed. `candidate.py` still refuses it for the mark alone.
- **A file that a sparse checkout leaves out is counted**, as one deleted by hand is. It is missing from what is built, and a build can succeed without it: Cargo finds build scripts, tests and binaries by their names.
- **The user's own ignore list does not count, the checkout's do.** The user's is for every repository, and may hold a name that Cargo finds here, such as `build.rs`.
- **A changed mode is a change.** On a file system without the executable bit every build will be called not the revision alone, and `candidate.py` will refuse it. Tried with every file made executable and `core.fileMode=false`, which is what Git makes of such a place; not on such a file system. It errs to the safe side, and a release is not made there.

**What can hide a change from a plain `git status`**, each tried with Git 2.53.0 and a real change, and told of now:
- settings: `status.showUntrackedFiles`, `core.excludesFile` and `~/.config/git/ignore`, `core.fileMode`, `core.trustctime`, `core.checkStat`, `core.ignoreCase`, `core.fsmonitor`; `diff.ignoreSubmodules` and `submodule.<name>.ignore`, in the settings and in `.gitmodules`, which are refused since R148-GPT-1, as every repository within is;
- what Git makes of a file: `core.autocrlf` as `input` and as `true`, and `* text=auto` or a filter in the attributes of the user or in `.git/info/attributes`; `text=auto`, `ident`, `working-tree-encoding` and a filter in a `.gitattributes`, at the top or below, that the checkout ignores, and `text=auto` in one that the revision has;
- a commit replaced by `git replace`; both marks, alone and together; a file of the same length with its old time.

## Exact test commands and observed results
Run through `orchestration/capped` with two jobs and two test threads.

**Before the fix**, at `f664350`, `cargo test -p vertex-cli --test release_recipe`: 20 passed, 7 failed. In `clean.rs` all eleven hidden changes gave the revision without a word after it, in both scripts. Each of those cases first requires that a plain `git status --porcelain` prints nothing, so that none passes where Git hides nothing. The other five failures are the stand-in for Git, which now wants to be asked for every change and for the marks.

**With it**, at `c0cb1a5` and at `2693020`: 27 of 27.

**R060-1 to R060-3**, the cases of `e59ab06` asked by `--revision` over the way of asking of `f26a92b`:
- line ends by `core.autocrlf` as `input` and as `true`, by `* text=auto` in three places, a filter, and a replaced commit: the revision alone, in all seven;
- a staged, a deleted and a doubly marked file: told of already. Only the tests were missing, as the review says;
- all that `f26a92b` had closed stayed closed.

At `0dfd81e` all 32 tests pass.

**R060-6 to R060-9**, at `2d629a6`, before the fix: 31 passed, 3 failed.
- An ignored `.gitattributes`, then sixteen cases: four attributes, at the top and in a directory, before and after `git add`. Twelve gave the revision alone. Only the filter was told of, since the repository made for the question knows none.
- Attributes that the revision itself has (`e6e0ae1`, tried with the script of `dad6748`): the revision alone as well, which goes a little further than the finding.
- `checks.sh` dropped the warning.
- HUP, INT and TERM in both scripts passed at once: only the tests were missing.

At `e6e0ae1` all 34 pass. By hand on a clone of this repository, with its two `.gitattributes` and its eight files with carriage returns, in the four shells: clean is the revision alone; a source with CRLF under an ignored `* text=auto` is one file, staged or not; clean again afterwards.

**R060-10 to R060-12, an older Git.** The tests of `eceef24`, run over the script of `049600b` with Git 2.39.5 in the place of this machine's: all seven in `clean.rs` fail, since it told such a Git's user nothing. At `3ef31e4` all 34 pass, with 2.53.0 and with three others in its place: 2.34.1, 2.39.5 and 2.43.0, the packages of Ubuntu 22.04, Debian 12 and Ubuntu 24.04, compared with the SHA-256 in the package lists and unpacked beside the repository. Each case with attributes runs twice, the second time with a Git that is not told of `GIT_ATTR_SOURCE`, so that each of the two ways is seen to hold where it has to.

By hand, with each of the four on a clone of this repository, the same as above: the two `.gitattributes` of ours, unchanged, are the revision alone, and a source with CRLF under an ignored `* text=auto` is one file, staged or not. And each of the six attributes, a name for several of them, and one for a single file: told of, and quiet where nothing is changed. The whole recipe with 2.34.1 gives the official executable, the same SHA-256. With 2.34.1, 2.39.5 and 2.53.0 a damaged index, and a commit whose tree is gone, are refused with status 1, the two rows of R060-10 in which a failure had become a pass.

**By hand**, on a clone of this repository, in `dash`, `bash`, `bash --posix` and `busybox sh`, with the same words in all four: unchanged, changed and added files, the caller's own `GIT_DIR` and the like, a temporary directory with a space, a quote and a dollar in its name, and none at all. The checkout's own index keeps its bytes. HUP, INT and TERM to the whole process group while Git looked, in both scripts: 24 of 24 ended with a failure, named no revision and left nothing behind. Ten times `--revision` took 0.53 s. Also right, unchanged and changed, by the script itself: a linked worktree, a submodule, a Git directory elsewhere, a split index, `feature.manyFiles`, a clone that borrows its objects, a shallow partial clone, and a checkout of another user that is named in `safe.directory` (by Git's own switch for its tests; not named there, it is refused). With a sparse index Git prints a hint on standard error besides, and every file left out was counted; since R148-GPT-1 it is refused.

**R148-GPT-1**, at `848d2c9`, before the fix: 34 passed, 3 failed, each with the revision alone and status 0 where a refusal is asked for.
- With the real Git, for a build, `--revision` and `checks.sh`: a directory with an added file that may not be read; the same, entered but not read, and read but not entered; a directory of the revision, and the checkout's top; `.git/info/exclude` unreadable. The same directory open: one file with the added one in it, the revision alone with none. An ignored directory that nobody may read stays the revision alone.
- With the real Git, a repository within this one, seven cases: unchanged, no repository any more, and a change hidden in five ways.
- With the stand-in: a word at each question of `changes()`, with an empty list and with one that is not empty.

At `846c6b3` all 37 pass: with Git 2.53.0, and with 2.34.1, 2.39.5 and 2.43.0, fetched and compared as before. As root the test with the closed directories skips itself and says so, seen in a namespace. The tests that failed left no directory behind: the scratch directory gets its modes back also when a test panics.

**R060-13**, at `d7a61ef`: 38 of 38. With `*.rs` for `*` in the line of `info/attributes`, the new test alone fails, with the revision alone for a changed `Cargo.toml`. Planted in a process space of its own. Since R148-GPT-1 another test fails there too, by accident: Git misses a mark in a file that the line no longer covers, and says so.

**What Git never names**, at `f82fdd1`, before the fix: 36 passed, 4 failed. At `d0087bc` 40 of 40, and the same with 2.34.1, 2.39.5 and 2.43.0, fetched and compared as before.
- With the real Git, for a build, `--revision` and `checks.sh`, refused and named: a directory and a file `.git` below the top, a pipe in `tools/cli/tests/`, a socket, a name with a blank and a control character, one with a line break, and a pipe that only the user's own list ignores.
- The revision alone: each of them in an ignored directory, also beside a file of the revision there; each ignored by its own name; links of the revision to a pipe and to a directory with one; directories without files.
- A `find` that fails without a word is refused. With the stand-in, so is a word from `check-ignore`.

By hand, with each of the four, on a clone: a device and a link named `.git` are refused; a linked worktree of the same repository is refused where it lies in the open, and not in `target/`; names such as `.GIT` or `.git2` are files of no revision for Git, and counted. In `dash`, `bash`, `bash --posix` and `busybox sh` the same. Ten runs of `--revision` on a clone took 1.7 s, and 0.56 s at `b256979`; 6000 entries in `target/` make no difference to either.

**S148-1**, with the real build, at `0d135d2`: a word of the usage changed in `tools/cli/src/report.rs`, and put back a second after Cargo had begun with the command. Status 0, the revision alone, and an executable that prints the changed word. At `b853634` the same gives `with 1 uncommitted or untracked file(s): NOT the revision alone`.

At `2653daa`, before the fix: 39 passed, 6 failed. At `b853634` 45 of 45. With stand-ins, for a build and for `checks.sh`: each way in which Git cannot tell, at the first look alone and at the second alone; changes at either look alone, and at both; another commit at the second. With the real Git, a changed file that Cargo's stand-in puts back, and one that a check's does. Not run again with the older Gits: what is new asks Git nothing new.

**S148-3**, the device: refused at `2653daa` already, so only the test was missing.

*Ordinary checkouts say no word*, by hand with each of the four: a clone, shallow, partial, detached by one commit as in CI, a linked worktree, a submodule's own checkout, a Git directory elsewhere, borrowed objects, a split index, `feature.manyFiles`, packed with a commit graph, `core.autocrlf` set afterwards, an ignored `target/`, and this worktree. A directory that is gone when Git opens it, made so by `strace`: refused. The unreadable directory in `dash`, `bash`, `bash --posix` and `busybox sh`: the same words and status 1.

**What `candidate.py` makes of the line**, tried at `c0cb1a5` with more words than there are now: `recipe.py` reads the line, and `_taken()` takes the revision alone and refuses everything else. Its own tests use the words that are printed now.

**Planted defects**, `orchestration/mutate.py --tests "-p vertex-cli --test release_recipe"` at `afe20cf`, all of them scripts that parse, in a process space of their own:
- 44 in the lines of this round: Git asked with the settings or variables of the user, the caller or the machine; asked in this checkout's repository, with and without a new index; each argument of `git status` taken out; the names of the commit in place of the checkout's; each failure let through; changes counted wrongly or left out by kind; the temporary directory left behind; `--revision` that builds, or takes more words; and the last lines of `checks.sh`;
- the 120 older ones whose lines are still there.

163 of the 164 were caught, and no run hit a limit. The one that survived let a Git pass that fails where it says where its objects are. It fails at the next question too in the test, which was seen in its place. `8c36a05` lets each of the two fail alone: that defect, and the same for the other question, were planted again there, and both were caught.

The lines that came after `dad6748`, at `3ef31e4`, in the same way:
- 14 for the attributes: no `info/attributes`, or in another place; each of the six not undone; all undone at the top only, or set and not undone; a failure to write them let pass; `GIT_ATTR_SOURCE` left out, or naming the commit, or a tree that is not there;
- 34 others: each of the three signals not trapped, in each script; the warning dropped, not set in, or after the revision; and the older ones in the lines around them.

47 of the 48 were caught, and no run hit a limit. The one that survived does not undo `filter`. It makes no difference: the repository made for the question has no settings, so it knows no filter, and Git leaves a file as it is when its filter is unknown. The word stays, so that the line is the whole list.

After R148-GPT-1, at `846c6b3`, in the same way: 76, all of them scripts that parse.
- 28 for the new rule: the rule taken out; the warning swallowed, for all the questions and for each alone; only some words counted; the status of Git no longer a reason; the words or the reason not shown, or shown as the answer; a stop said where nobody reads it; a repository within let pass, or seen everywhere; `revision()` alone going on, and `checks.sh` alone, in four ways;
- the 48 above, on the lines as they are now.

74 were caught, and no run hit a limit. Of the two that survived one is `filter` again. The other looks for a repository within without `grep`'s `-z`. It makes no difference with GNU grep, which ends a line at a NUL in such a file by itself. The option stays, because the busybox one does not.

For what Git never names, at `d0087bc`, in the same way: 30 defects, all of them scripts that parse: the two conditions of `find` and each part of them, its status, its surroundings, what Git is asked and with which list, and what is said of a find. 27 were caught, and no run hit a limit. The three that survived make no difference to what a test here asks: `check-ignore` with `--no-index`, since all that an ignored directory holds is ignored with it; a `.git` that is told of and entered as well, which only names more; and devices let pass, which were tried by hand.

For the two looks and the device, at `b853634`, in the same way: 33 defects, all of them scripts that parse: each look left out, put elsewhere, or not told of the other; its failure passed over; what the first or the second saw dropped; another commit let pass; the reason not shown; and devices let pass, which now a test holds. All 33 were caught, and no run hit a limit.

Before `f26a92b`, 180 of 180 were caught at `8d0b066`. 60 of them changed lines that are gone.

**`orchestration/checks.sh`** is run in full once, in a fresh worktree of the commit that holds this file. So its result cannot stand here: the coordinator is told it, for the pull request.

## Why there is no second computation
`GOVERNANCE.md` asks for one where the output can be computed another way, or for the reason. This output could be: a program could compare each file with the commit's. It was left out because every case in `recipe/clean.rs` makes its change itself, in a repository of a few files, and so has the right answer before the script is asked. What a second program would add is another way to read a checkout. Twice the reading itself was wrong (R060-1, R060-6: Git converted a file before it compared it), and each time what was missing was a way of hiding a change that nobody had thought of. Against that, three reviews by an agent that did not write the change looked for such ways, and found R060-1, R060-2 and R060-6. R148-GPT-1 is of another kind: Git said that it had not looked. That was seen here and written down as a limitation, and it was wrong to leave it there. The reviewer ran a second computation of their own at `b256979`, over 1100 checkouts changed at random and with three versions of Git: no changed one was called the revision alone.

## Skipped tests and why
- **A listing that fails with an input or output error** has no test, since it takes `strace`: see the limitations.
- **The test with a device** skips itself, and says so, where the user cannot make one. It makes the one that no driver has.
- **`checks.sh` as root, and as a whole with an older Git**: not run.
- **CI**: not run by this session.
- **Another Git than the four named above**: not tried by this session. The reviewer ran the recipe's tests with 2.30.2 and 2.55.0 as well, and tried 2.17.1 and 2.25.1 by hand, which showed R060-17. The tests hold no case of it: with a newer Git they could not fail.

## Correctness/security review notes
- **ADR-0011's X3**: no check is taken out of `checks.sh` and no step moves, and what failed still fails. Its last lines ask the recipe and no longer Git, and the recipe refuses in every case in which they refused. More changes are told of than before. One thing is told of less than at `f26a92b`, and was never on `main`: a marked file that is not changed. So by my reading it is no weakening and needs no amendment, and the reviewer's verdict on `dad6748` says the same. What came after it only tells of more, or refuses. `checks.sh` now asks for the revision at its start too, after the check before Cargo, and stops where there is none to tell. It would have failed at its end.
- **No defence against somebody who wants to hide a change**: that was not asked for, and the next section says how it could still be done.

## Known limitations and outstanding questions
- **What the checkout's own rules ignore is not counted**: the repository's `.gitignore`, `.git/info/exclude`, and an added `.gitignore` that names itself. Tools keep their state in a checkout under such rules, and counting it would call every checkout changed in which one has run. It leaves a gap: with a rule for it there, an added `build.rs` steers the recipe and is not named. A user's `init.templateDir` can put such a rule into every clone. In `checks.sh` the test of the sources has a rule against build scripts, and `check_before_cargo.sh` looks for Cargo configurations and toolchain files on the disk, not in Git.
- **R060-7, a `TMPDIR` inside the checkout that no rule ignores**: the recipe then counts its own temporary files, six, and calls a clean checkout changed. It stays: it errs to the safe side, and in `target/` all is well.
- **What no revision can hold, under a path that the checkout ignores**, is under the one exception like any file there. What it could do, tried while it was let pass everywhere:
  - *`.git` below the top*, such as `compiler/.git/build.rs`, and the same in `src/bin/` and `examples/` of the command: Cargo finds no target in it, since it passes over names that begin with a dot. The conformance runner reads such a directory, and refuses the run by its count, as the reviewer found;
  - *a pipe*: Cargo takes none for a build script, nor one named `src/bin/vertex.rs` or `src/bin/vertex/main.rs` for the command, and with one beside a module's own file rustc refuses the build. But it takes one in `tools/cli/tests/` for a test, as the reviewer found: with a writer at its other end `checks.sh` ran a test of no revision, and without one it waited until the limit. The recipe builds the command alone.

  The whole recipe, on a clone with a `compiler/.git/build.rs`, a file `tools/cli/.git`, a socket, an empty directory, and pipes for a build script, for a test and at `src/bin/vertex.rs`, gave the official executable, the same SHA-256. So none of them reached it. Now such a clone is refused, after the build as everywhere, with all six named.
- **R060-17, a Git before 2.26 and a negated ignore rule.** Such a Git ends `git check-ignore -q` with 0, "ignored", also where the rule that matched is a negated one. So what Git never names is let pass there, and the revision is named alone. The reviewer saw it with 2.17.1 and 2.25.1; 2.30.2 and later refuse, and by Git's source the change came with 2.26.0, of 2020. In this repository it concerns one name, `.env.example`, by the one negated rule `!.env.example`; a checkout's own `.git/info/exclude` can hold others. Files of that name are counted rightly with every Git. It does not reach the official executable: nothing that builds it reads that name, and Cargo passes over it, tried with pipes in directories of that name, in `src/bin/`, `tests/` and `examples/` of the command and in `compiler/`, which changed none of its targets. The conformance runner would read a directory of that name among its fixtures, as the reviewer found: it reports a pipe there, or waits on it, and passes nothing wrongly. CI and the machine that makes the release have a newer Git. So the coordinator decided that the script gets no more code for it.
- **A change that is made after the first look and put back before the second** is seen by neither, and the revision is named alone. In the recipe there are seconds between the two, in `checks.sh` minutes.
- **R060-19, issue #153, added on 2027-01-01**: `checks.sh` and `--test` can pass on an older build of the tests, where a file was put back with its old time. It is on `main` as well, and the recipe's own build is free of it. VTX-063 puts it right.
- **S148-2, a pipe named `.gitignore`, or one in the place of `.git/info/exclude`**, is not refused. Git opens it to read the rules and waits, and so does the recipe, until somebody stops it. No revision is named. To look for pipes first does not help: `git check-ignore`, which says whether one is ignored, opens it too (tried).
- **A directory without files** is not told of. There is nothing in it to read.
- **A listing that the system breaks off with an error**: Git takes it for the end of the directory and says nothing. `find` reads the same directory and does say so, and no revision is named (made by `strace`). What is left is an error that only Git's own reading meets.
- **Two checkouts that are refused for a harmless word**: with a sparse index, by Git's hint that it is slow (2.53.0; the three older ones give none), and with `core.fsmonitor=true` by Git 2.34.1, which has no such monitor here. Neither is an ordinary checkout. A sparse checkout without a sparse index is told of as before, each file left out counted. By the rule, and not tried, a user whose own settings make Git warn at every call is refused as well. Settings that may not be read give no word.
- **R060-4, a refusal that comes late and names no file**: no change here. Part 2 of VTX-036 refuses such a file by its name before the build, as the coordinator reports.
- **`candidate.py`, `_commit()`**, still asks Git in this checkout, with its settings and replaced commits. What it misses there the recipe's line tells it, after the build.
- **A recipe killed by SIGKILL** leaves the temporary directory behind: two lists of the tracked names, and no source.

## Review findings and resolution
| Finding | Resolution |
| --- | --- |
| R056-9 (P3): the revision is named alone although Git hides a change | Fixed in `c0cb1a5`; `recipe/clean.rs` |
| The coordinator's two on `1cec361`: the user's own ignore list, and `core.fileMode` | Fixed in `2693020`; four rows in `recipe/clean.rs` |
| R056-10 (P4): four defects that no test notices | `f664350`. One failure amid passes, the whole list of the checks in order, and the arguments of `git status` in the stand-in. The four were among the planted defects of that round |
| R060-1 (P3): line ends and attributes hide a changed file | Fixed in `0dfd81e`; `a_change_is_told_whatever_git_makes_of_the_file` |
| R060-2 (P3): a replaced commit is named alone | Fixed in `0dfd81e`; the last case of the same test |
| R060-3 (P4): no test for a staged, a deleted and a doubly marked file | `e59ab06`, and the clean checkout with a space in a name |
| R060-4 (P4): `candidate.py` refuses late, without the file's name | Part 2 of VTX-036 |
| R060-5 (P4): an added directory counts as one file | Fixed in `0dfd81e`; `a_change_that_git_shows_is_told` |
| R060-6 (P2): a `.gitattributes` in the checkout hides a changed file | Fixed in `348a5f7`, and in another way in `3ef31e4`; `a_change_is_told_whatever_attributes_lie_in_the_checkout`, and one more case in `e6e0ae1` |
| R060-7 (P4): a clean checkout is called changed when `TMPDIR` lies in it | Not changed; see the limitations |
| R060-8 (P4): `checks.sh` drops what Git warns of | Fixed in `348a5f7`; now `checks_shows_what_git_warns_of_where_it_names_the_commit`. That the file itself was not told of is R148-GPT-1. The reviewer's word on it, at `b256979`: to rate it P4, and to approve later heads with it in place, was wrong, because the acceptance allows one exception and a directory that Git may not read is not it |
| R060-9 (P4): the tests stop the scripts with TERM only | `2d629a6`; `a_stop_leaves_nothing_behind_and_names_no_revision` |
| R060-10 (P3): with a Git before 2.41 both scripts tell less than on `main` | Fixed in `3ef31e4`: it is asked like any other, and its failure is refused like any other's |
| R060-11 (P4): with such a Git the tests in `clean.rs` test nothing, and do not say so | Gone with it: they ask the same of every Git |
| R060-12 (P4): no test for such a Git that names another top level | Gone with it: there is one way through `revision()`, and the tests of the top level hold it |
| R060-13 (P4): every case of an attribute in the tests changes the same Rust file, so a line in `info/attributes` that covered only `*.rs` would pass them | Fixed in `d7a61ef`: `a_change_that_attributes_hide_is_told_in_a_file_of_any_kind`, by a Git that is not told of `GIT_ATTR_SOURCE` |
| R060-14 (P4): "what went wrong here was never the reading" was not true of R060-1 and R060-6 | Corrected above, by the coordinator, with the merge of `main` |
| R060-15 (P4): this file gave `recipe/identity.rs` two lines too few | Counted again |
| R148-GPT-1 (P2): where Git may not read a directory its answer is empty, and the revision is named alone | Fixed in `846c6b3`; `a_directory_that_git_may_not_look_into_is_not_taken_for_unchanged`, `a_repository_within_this_one_is_not_taken_for_unchanged`, `a_word_of_git_beside_what_is_changed_is_no_answer` |
| R060-16 (P3): the list of what Git passes over in silence lacks the name `.git` below the top, and a pipe where Cargo looks for a test | Fixed in `d0087bc`, as ChatGPT decided: both are refused; `what_git_never_names_is_not_taken_for_nothing`, `a_look_for_what_git_never_names_that_fails_is_no_answer`, five cases of the clean checkout. What was tried before is in the limitations |
| R060-17 (P3): with a Git before 2.26, what Git never names is let pass where a negated ignore rule matches it, here a pipe named `.env.example` | Not changed, as the coordinator decided; see the limitations. What this file said of an older Git is corrected |
| R060-18 (P4): "nothing in the repository reads that name" is too wide, since the conformance runner reads a directory `.env.example` among its fixtures | Corrected in the limitations |
| S148-1 (P3): a file changed while Cargo reads it, and put back before the build ends, gets the revision alone | Fixed in `b853634`, in `checks.sh` as well: `a_change_that_is_put_back_while_the_sources_are_read_is_told`, `a_change_is_told_that_was_there_before_or_after`, `no_commit_is_named_where_it_is_another_than_before`, `git_is_asked_before_the_sources_are_read_and_again_after`. What stays open is in the limitations |
| S148-2 (P4): a pipe named `.gitignore` makes the recipe wait | Not changed; see the limitations |
| S148-3 (P4): nothing in the tests holds devices | `2653daa`; `a_device_is_not_taken_for_nothing` |

R056-11 is VTX-055's.

## Next ready tasks and blockers
The board has VTX-056 as done since #145, and this entry went from blocked to in progress with the merge of `main`. VTX-055 (#146) changes `orchestration/checks.sh` as well. It merged first and is in here since: its two checks stand beside this task's change, and the two touch no line in common. The test that has the names of all checks in order (`recipe/identity.rs`, `IN_ORDER`) failed on that merge in CI, run 53216994037, as it should, and has the two names now.

## Owner approval if applicable
None needed: no change of the language, of an accepted decision or of governance.
