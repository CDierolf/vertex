"""Stops a shell command that breaks one of this repository's standing rules.

Claude Code runs this before every Bash command, in the main session and
inside agents (see .claude/settings.json), with the call as JSON on standard
input. Exit status 2 refuses the command and gives the reason on standard
error; status 0 lets it through.

It follows `cd` and `git -C` to know which checkout a git command works
in, filling in variables the command line itself assigns; where it cannot
read the directory it does not know the branch and lets the command
through.

It reads the command as text, so it is a guard against mistakes and not a
security boundary: the rules of record are GOVERNANCE.md and the rulesets
of the repository. It does not read programs in other languages (a Python
script that starts `cargo test` passes). Where it cannot tell, it lets the
command through, except a merge it recognises as one (`gh pr merge`, or a
write to the endpoint that merges a pull request), which it refuses unless
it can read the options or fields. A merge spelled so that it does not
recognise it passes (the merge skill lists some). If it fails
itself it exits with status 1: Claude Code then shows its message and runs
the command.

    python3 -I .claude/hooks/guard.py --self-test
"""

import json
import os
import re
import subprocess
import sys

FORCE = "Refused: a forced push. AGENTS.md: no force-pushing; add a commit instead."
MAIN_PUSH = (
    "Refused: a push to main. Work reaches main only through a reviewed pull "
    "request (GOVERNANCE.md)."
)
MAIN_COMMIT = (
    "Refused: this adds commits to main in a checkout. Make a branch or a "
    "worktree first (orchestration/PLAYBOOK.md). Updating main is "
    "`git merge --ff-only` or `git pull --ff-only`."
)
MERGE = (
    "Refused: `gh pr merge` needs, as options, --squash (or -s) with no other "
    "method and no --auto, and --match-head-commit given once with <the head "
    "SHA the review covers> written out in full (40 hexadecimal characters: a "
    "variable or a command cannot be checked); an option the guard does not "
    "know is refused. See .claude/skills/vertex-merge/SKILL.md."
)
ADMIN_MERGE = (
    "Refused: a merge with --admin. No merge bypasses the ruleset "
    "(GOVERNANCE.md, \"Review and merge\")."
)
REST_MERGE = (
    "Refused: a merge through the REST endpoint needs, as fields on the command "
    "line and each given once, `-f merge_method=squash` and `-f sha=<the head "
    "SHA the review covers>`, the SHA written out in full (40 hexadecimal "
    "characters: a variable or a command cannot be checked), and no `--input`. "
    "See .claude/skills/vertex-merge/SKILL.md."
)
RULESET = (
    "Refused: a change to the repository's rulesets or branch protection. "
    "That is the owner's alone."
)
UNCAPPED = (
    "Refused: this runs code the repository builds, without limits. Put "
    "`orchestration/capped` in front of that command (or use "
    "orchestration/checks.sh). An uncapped run has exhausted this machine's "
    "memory before."
)
AGENT = (
    "Refused: only the coordinator session pushes, opens or comments on pull "
    "requests and issues, and merges. Commit locally and report back."
)

HEAVY = {"test", "t", "bench", "run", "r", "nextest", "miri", "llvm-cov", "mutants", "fuzz"}
CARGO_OPTIONS_WITH_A_VALUE = {"--manifest-path", "--color", "--config", "-Z", "-C", "--target-dir"}
BUILT = re.compile(r"(target[^/\s]*|\$\{?CARGO_TARGET_DIR\}?)/(debug|release)/\S")
CAPPED = re.compile(r"orchestration/(capped|checks\.sh|mutate\.py)(?=\s|$)")
WRAPPERS = {"env", "nice", "time", "timeout", "command", "exec", "nohup", "stdbuf", "setsid"}
SHELLS = {"sh", "bash", "zsh", "dash"}
KEYWORDS = {"if", "then", "elif", "else", "do", "while", "until"}
# Programs that run the command given to them as arguments.
RUNNERS = {
    "perf", "valgrind", "strace", "ltrace", "hyperfine", "xargs", "ionice", "taskset",
    "gdb", "watch", "parallel", "chrt", "numactl", "heaptrack",
}
# Programs whose quoted argument is a command line of its own.
RUN_THEIR_TEXT = {"hyperfine", "watch"}
SEPARATOR = r"&&|\|\||[;|\n]"
LIMITS_MEMORY = re.compile(r"ulimit\s+(\S+\s+)*?-\w*v(\s|$)")
WRITE_METHOD = re.compile(
    r"(-X|--method)[ =]*(POST|PUT|PATCH|DELETE)(?=\s|$)|\s(-f|-F|--field|--raw-field|--input)(?=\s|=|$)",
    re.IGNORECASE,
)
OUTWARD_GH = re.compile(
    r"^gh\s+(pr\s+(merge|create|comment|close|reopen|edit|review|ready)|"
    r"issue\s+(create|comment|close|reopen|edit|delete)|release\s|repo\s+(edit|delete|rename|create))"
)
# The REST endpoint that merges a pull request when it is written to; read
# (GET), it only says whether the pull request has merged.
MERGE_ENDPOINT = re.compile(r"pulls/[^/\s]+/merge(?![\w/-])")
# The options of `gh api` that take a value, from `gh api --help` (gh 2.46).
# Of the rest, -f, -F, --field and --raw-field take a field, --input a file,
# and -i, --include, --paginate, --silent and --verbose nothing.
SHORT_WITH_A_VALUE = set("XHqtp")
LONG_WITH_A_VALUE = {"--method", "--header", "--jq", "--template", "--preview", "--hostname", "--cache"}
FULL_SHA = re.compile(r"[0-9a-fA-F]{40}")
WRITTEN_SHA = re.compile(r"sha=" + FULL_SHA.pattern)
# The options of `gh pr merge`, from `gh help pr merge` (gh 2.46), by long
# name, and the long name of each short one.
PR_MERGE_WITH_A_VALUE = {"--author-email", "--body", "--body-file", "--match-head-commit", "--subject", "--repo"}
PR_MERGE_WITHOUT = {"--admin", "--auto", "--delete-branch", "--disable-auto", "--merge", "--rebase", "--squash"}
PR_MERGE_SHORT = {
    "A": "--author-email", "b": "--body", "F": "--body-file", "t": "--subject", "R": "--repo",
    "d": "--delete-branch", "m": "--merge", "r": "--rebase", "s": "--squash",
}
ADMIN = re.compile(r"(^|\s)--admin(?=\s|=|$)")
HEREDOC = re.compile(r"<<-?\s*(['\"]?)([A-Za-z_]\w*)\1([^\n]*)\n(.*?)^\s*\2\s*$", re.DOTALL | re.MULTILINE)
QUOTED = re.compile(r"'([^']*)'|\"((?:[^\"\\]|\\.)*)\"")


def simple_command_before(text):
    """The words of the simple command that a position in a command line
    is inside of, from its program on."""
    return command_words(re.split(SEPARATOR + r"|\$\(|`|\(", text)[-1])


def without_text(command):
    """The command without the text it only carries: the bodies of here
    documents, and quoted strings of several words. Kept as commands are a
    here document fed to a shell, a quoted string that a shell or another
    program is told to run (`sh -c '...'`, `eval '...'`, `hyperfine '...'`,
    `git rebase -x '...'`), and one that holds a command substitution."""
    original = command

    def here_document(found):
        program = simple_command_before(original[: found.start()])
        feeds_a_shell = bool(program) and os.path.basename(program[0]) in SHELLS
        return found.group(3) + ("\n" + found.group(4) if feeds_a_shell else "")

    command = HEREDOC.sub(here_document, original)

    def quoted(found):
        inner = found.group(1) if found.group(1) is not None else found.group(2)
        before = command[: found.start()].rstrip()
        whole = re.split(SEPARATOR + r"|\$\(|`|\(", before)[-1]
        program = command_words(whole)
        name = os.path.basename(program[0]) if program else ""
        last = before.split()[-1] if before.split() else ""
        runs = (
            re.search(r"(^|[\s;&|(])(\S*/)?(sh|bash|zsh|dash)(\s+-\w+)*\s+-\w*c$", before) is not None
            or last == "eval"
            or name in RUN_THEIR_TEXT
            or (name == "git" and last in ("-x", "--exec"))
        )
        if runs and CAPPED.search(whole):
            # Everything the quoted text runs is under the same limits.
            return " " + re.sub("(" + SEPARATOR + ")", r"\1 orchestration/capped ", inner) + " "
        substitutes = found.group(2) is not None and re.search(r"\$\(|`", inner) is not None
        if runs or substitutes:
            return " " + inner + " "
        return inner if not re.search(r"\s", inner) else "TEXT"

    return QUOTED.sub(quoted, command)


def segments(command):
    """The simple commands of a command line, split where the shell would."""
    parts = re.split(SEPARATOR + r"|\$\(|`", command)
    return [part.strip(" \t(){}!") for part in parts if part.strip(" \t(){}!")]


def command_words(segment):
    """The words of a simple command from the program on: variable
    assignments, the shell's own words (`do`, `then`) and the commands that
    only run another are left off."""
    words = segment.split()
    while words:
        word = words[0]
        if re.fullmatch(r"[A-Za-z_]\w*=\S*", word) or word in KEYWORDS or CAPPED.search(word):
            words = words[1:]
        elif os.path.basename(word) in SHELLS and len(words) > 1 and re.fullmatch(r"-\w*c", words[1]):
            words = words[2:]
        elif os.path.basename(word) in WRAPPERS:
            words = words[1:]
            while words and (words[0].startswith("-") or re.fullmatch(r"[\d.]+[smhd]?", words[0])
                             or re.fullmatch(r"[A-Za-z_]\w*=\S*", words[0])):
                words = words[1:]
        else:
            break
    return words


ASSIGNMENT = re.compile(r"([A-Za-z_]\w*)=(\S*)")
VARIABLE = re.compile(r"\$(\w+)|\$\{(\w+)\}")


def expanded(word, variables):
    """A word with its variables filled in, from what the command line
    itself assigned and, for a name it never assigned, from the
    environment. None when one is not known or the word holds something
    else for the shell to work out. A name the command line assigned a
    value that could not be read stays unknown."""
    def value(found):
        name = found.group(1) or found.group(2)
        known = variables[name] if name in variables else os.environ.get(name)
        return known if known is not None else found.group(0)
    word = VARIABLE.sub(value, word)
    return None if "$" in word or "`" in word else word


def assigned(segment, variables):
    """Records what a command that is only assignments (`S=/tmp/x`) sets."""
    found = [ASSIGNMENT.fullmatch(word) for word in segment.split()]
    if found and all(found):
        for one in found:
            # Nothing after the `=` is what is left of `S=$(...)`: not known.
            variables[one.group(1)] = expanded(one.group(2), variables) or None


def joined(directory, path):
    """A path taken from a directory. None, for "not known", when the path
    is not known, or is relative to a directory that is not."""
    if path is None:
        return None
    path = os.path.expanduser(path)
    if os.path.isabs(path):
        return os.path.normpath(path)
    return None if directory is None else os.path.normpath(os.path.join(directory, path))


def directory_after(words, directory, variables):
    """Where the shell is after a command: somewhere else after a `cd`, and
    not known (None) when the `cd` cannot be read off the text."""
    if not words or words[0] != "cd":
        return directory
    if len(words) == 1:
        # What is left of `cd "$(git rev-parse --show-toplevel)"`, which
        # stays in the same checkout. (A bare `cd` goes home: rare.)
        return directory
    if len(words) != 2 or words[1] == "-":
        return None
    return joined(directory, expanded(words[1], variables))


def branch_of(directory):
    """The branch checked out in a directory, or None when there is none."""
    try:
        found = subprocess.run(
            ["git", "-C", directory, "rev-parse", "--abbrev-ref", "HEAD"],
            capture_output=True, text=True, timeout=5, check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    return found.stdout.strip() or None if found.returncode == 0 else None


def git_parts(words, directory, variables=None):
    """For a git command: the directory it works in (None when that is not
    known), its subcommand and the words after it. None for another
    command."""
    if not words or os.path.basename(words[0]) != "git":
        return None
    rest = words[1:]
    while rest and rest[0].startswith("-"):
        if rest[0] == "-C" and len(rest) > 1:
            directory = joined(directory, expanded(rest[1], variables or {}))
        takes_value = rest[0] in ("-C", "-c", "--git-dir", "--work-tree", "--namespace")
        rest = rest[2:] if takes_value else rest[1:]
    if not rest:
        return None
    return directory, rest[0], rest[1:]


def push_refusal(arguments, on_main):
    flags = [word for word in arguments if word.startswith("-")]
    names = [word for word in arguments if not word.startswith("-")]
    if any(re.fullmatch(r"--force\S*|-[a-zA-Z]*f[a-zA-Z]*", flag) for flag in flags):
        return FORCE
    refs = names[1:]
    if any(ref.startswith("+") for ref in refs):
        return FORCE
    if any(re.search(r"(^|:)(refs/heads/)?main$", ref) for ref in refs):
        return MAIN_PUSH
    current = [ref for ref in refs if re.fullmatch(r"HEAD|@", ref) or "$" in ref]
    only_tags = not refs and any(flag in ("--tags", "--delete", "-d") for flag in flags)
    if on_main() and (current or (not refs and not only_tags)):
        return MAIN_PUSH
    return None


def git_refusal(words, directory, branch_at, in_agent, variables):
    parts = git_parts(words, directory, variables)
    if parts is None:
        return None
    directory, subcommand, arguments = parts

    def on_main():
        # Where the directory is not known, neither is its branch.
        return directory is not None and branch_at(directory) == "main"

    if subcommand == "push":
        return AGENT if in_agent else push_refusal(arguments, on_main)
    adds_commits = subcommand in ("commit", "cherry-pick", "revert", "am", "rebase") or (
        subcommand in ("merge", "pull") and "--ff-only" not in arguments
    )
    if adds_commits and on_main():
        return MAIN_COMMIT
    return None


def gh_refusal(segment, in_agent):
    if in_agent and OUTWARD_GH.search(segment):
        return AGENT
    if re.match(r"gh\s+pr\s+merge(?=\s|$)", segment):
        if ADMIN.search(segment):
            return ADMIN_MERGE
        if not squash_of_the_head(merge_options(segment.split()[3:])):
            return MERGE
    if re.match(r"gh\s+api(?=\s|$)", segment) and WRITE_METHOD.search(segment):
        if re.search(r"rulesets|/protection", segment):
            return RULESET
        if in_agent:
            return AGENT
        if MERGE_ENDPOINT.search(segment) and not squash_of_a_written_sha(request_fields(segment.split()[2:])):
            return REST_MERGE
    return None


def merge_options(words):
    """The options of a `gh pr merge` call, as (long name, value or None),
    read from its words after `merge` as gh reads them; None when it gives
    an option this does not know, or a value to one that takes none."""
    options = []
    at = 0
    while at < len(words):
        word, at = words[at], at + 1
        following = words[at] if at < len(words) else ""
        if word == "--":
            break  # what follows is arguments, not options
        if word.startswith("--"):
            name, equals, value = word.partition("=")
            if name in PR_MERGE_WITH_A_VALUE:
                options.append((name, value if equals else following))
                if not equals:
                    at += 1
            elif name in PR_MERGE_WITHOUT and not equals:
                options.append((name, None))
            else:
                return None
        elif word.startswith("-") and len(word) > 1:
            letters = word[1:]
            while letters:  # `-sd` is -s, then -d; `-bx` is -b with the value x
                name, letters = PR_MERGE_SHORT.get(letters[0]), letters[1:]
                if name is None:
                    return None
                if name in PR_MERGE_WITHOUT:
                    options.append((name, None))
                    continue
                # The value is the rest of the word (`-R=o/r`: gh drops the
                # `=`, kept here: no short option's value is read) or the next.
                options.append((name, letters or following))
                if not letters:
                    at += 1
                break
    return options


def squash_of_the_head(options):
    """Whether the options ask for a squash merge, by no other method and
    not automatically, of a head commit written out in full: --squash, no
    --merge, --rebase, --auto or --admin, and --match-head-commit once, with
    40 hexadecimal characters."""
    if options is None:
        return False
    names = [name for name, _ in options]
    heads = [value for name, value in options if name == "--match-head-commit"]
    return (
        "--squash" in names
        and not {"--merge", "--rebase", "--auto", "--admin"} & set(names)
        and len(heads) == 1
        and FULL_SHA.fullmatch(heads[0]) is not None
    )


def request_fields(words):
    """The fields (`key=value`) a `gh api` call sends, read from its words
    after `api` as gh reads its options; None when it sends a body this does
    not read: `--input`, or an option it does not know."""
    fields = []
    at = 0
    while at < len(words):
        word, at = words[at], at + 1
        following = words[at] if at < len(words) else ""
        if word == "--":
            break  # what follows is arguments, not options
        if word.startswith("--"):
            name, equals, value = word.partition("=")
            if name == "--input":
                return None
            if name in ("--field", "--raw-field"):
                fields.append(value if equals else following)
            if not equals and (name in ("--field", "--raw-field") or name in LONG_WITH_A_VALUE):
                at += 1
        elif word.startswith("-") and len(word) > 1:
            letters = word[1:].lstrip("i")  # -i takes no value: `-if` is -i, then -f
            if not letters:
                continue
            letter, attached = letters[0], letters[1:]
            if letter not in "fF" and letter not in SHORT_WITH_A_VALUE:
                return None
            if len(attached) > 1 and attached[0] == "=":
                attached = attached[1:]  # -f=key=value
            if letter in "fF":
                fields.append(attached or following)
            if not attached:
                at += 1
    return fields


def squash_of_a_written_sha(fields):
    """Whether the fields ask for a squash merge of a commit written out in
    full: exactly one `merge_method`, `squash`, and exactly one `sha`, 40
    hexadecimal characters. A field counts for the name before its first
    `[`, `]` or `=`, as gh nests `sha[]=x` under `sha`."""
    if fields is None:
        return False
    named = {}
    for field in fields:
        named.setdefault(re.split(r"[\[\]=]", field, maxsplit=1)[0], []).append(field)
    shas = named.get("sha", [])
    return (
        named.get("merge_method") == ["merge_method=squash"]
        and len(shas) == 1
        and WRITTEN_SHA.fullmatch(shas[0]) is not None
    )


def runs_built_code(words):
    """Whether a simple command runs code this repository builds."""
    if not words:
        return False
    if BUILT.search(words[0]):
        return True
    program = os.path.basename(words[0])
    if program == "cargo":
        rest = words[1:]
        while rest and (rest[0].startswith("-") or rest[0].startswith("+")):
            rest = rest[2:] if rest[0] in CARGO_OPTIONS_WITH_A_VALUE else rest[1:]
        return bool(rest) and rest[0] in HEAVY
    if program in RUNNERS:
        return runs_it_somewhere(words[1:])
    if program == "find":
        starts = [at for at, word in enumerate(words) if word in ("-exec", "-execdir", "-ok", "-okdir")]
        return bool(starts) and runs_it_somewhere(words[starts[0] + 1:])
    parts = git_parts(words, ".")
    if parts is not None and parts[1] in ("bisect", "rebase"):
        return runs_it_somewhere(parts[2])
    return False


def runs_it_somewhere(words):
    """Whether the arguments of a program that runs its arguments hold a
    command that runs built code."""
    return any(
        BUILT.search(word) or (os.path.basename(word) == "cargo" and runs_built_code(words[at:]))
        for at, word in enumerate(words)
    )


def refusal(command, directory=".", branch_at=branch_of, in_agent=False):
    """Why a command is refused, or None when it may run."""
    command = without_text(command)
    limited_before = False
    variables = {}
    for segment in segments(command):
        # The environment's PWD and OLDPWD are the session's, not the
        # shell's at this point of the command line.
        variables["PWD"], variables["OLDPWD"] = directory, None
        assigned(segment, variables)
        words = command_words(segment)
        reason = git_refusal(words, directory, branch_at, in_agent, variables) or gh_refusal(
            " ".join(words), in_agent
        )
        if reason:
            return reason
        directory = directory_after(words, directory, variables)
        capped = bool(CAPPED.search(segment)) or (
            limited_before and re.search(r"(^|\s)timeout\s", segment) is not None
        )
        if not capped and runs_built_code(words):
            return UNCAPPED
        limited_before = limited_before or LIMITS_MEMORY.match(segment) is not None
    return None


# A full commit SHA for the cases of a merge through the REST endpoint.
A_SHA = "0123456789abcdef0123456789abcdef01234567"

CASES = [
    # (command, branch of the directory, refused?, inside an agent?)
    ("git push -u origin feat/VTX-018-lowering", "feat/VTX-018-lowering", False),
    ("git push -q", "feat/VTX-018-lowering", False),
    ("git -c user.name='Claude Opcode' push --follow-tags origin fix/x", "fix/x", False),
    ("git push origin feat/main-loop", "feat/main-loop", False),
    ("git push 2>&1 | grep -v main", "fix/x", False),
    ("git push -q -u origin chore/x 2>&1 | grep -v '^remote' | tail -2", "chore/x", False),
    ("git push --force origin feat/x", "feat/x", True),
    ("git push --force-with-lease", "feat/x", True),
    ("git push -uf origin feat/x", "feat/x", True),
    ("git push origin +feat/x", "feat/x", True),
    ("git push origin main", "feat/x", True),
    ("git push origin \"main\"", "feat/x", True),
    ("git push origin HEAD:main", "feat/x", True),
    ("git push origin feat/x:refs/heads/main", "feat/x", True),
    ("git push", "main", True),
    ("git push origin HEAD", "main", True),
    ("git push -u origin @", "main", True),
    ("git push origin $(git branch --show-current)", "main", True),
    ("git push origin HEAD", "feat/x", False),
    ("git push origin --tags", "main", False),
    ("cd /main-checkout && git push -q", "main", True),
    ("(cd /main-checkout && git push)", "main", True),
    ("cd /scratch/wt && git commit -m 'fix: x'", "main", False),
    ("cd /scratch/wt && cd sub && git commit -m 'fix: x'", "main", False),
    ("S=/scratch; cd $S/wt && git -c user.name='Claude Opcode' commit -q -m 'fix: x'", "main", False),
    ("S=/scratch && cd ${S}/wt && git merge --no-edit origin/main", "main", False),
    ("S=/main-checkout; cd $S && git commit -m 'fix: x'", "main", True),
    ("cd $NO_SUCH_VARIABLE_OF_THE_GUARD/wt && git commit -m 'fix: x'", "main", False),
    ("cd $NO_SUCH_VARIABLE_OF_THE_GUARD && cd sub && git commit -m 'fix: x'", "main", False),
    ("cd $NO_SUCH_VARIABLE_OF_THE_GUARD && cd /main-checkout && git commit -m 'fix: x'", "main", True),
    ("cd $NO_SUCH_VARIABLE_OF_THE_GUARD && git push --force", "main", True),
    ("cd $NO_SUCH_VARIABLE_OF_THE_GUARD && cargo test", "main", True),
    ("cd - && git commit -m 'fix: x'", "main", False),
    ("cd \"$(git rev-parse --show-toplevel)\" && git commit -m 'fix: x'", "main", True),
    ("S=/main-checkout; S=/scratch; cd $S/wt && git commit -m 'fix: x'", "main", False),
    ("S=/scratch; S=/main-checkout; cd $S && git commit -m 'fix: x'", "main", True),
    ("S=$(mktemp -d); cd $S/compiler && git commit -m 'fix: x'", "main", False),
    ("cd /scratch/wt && cd \"$PWD\" && git commit -m 'fix: x'", "main", False),
    ("cd /scratch/wt && cd $OLDPWD && git commit -m 'fix: x'", "main", False),
    ("git -C /scratch/wt commit -m 'fix: x'", "main", False),
    ("git -C /main-checkout commit -m 'fix: x'", "feat/x", False),
    ("git -C $NO_SUCH_VARIABLE_OF_THE_GUARD/wt merge feat/x", "main", False),
    ("S=/scratch; git -C $S/wt commit -m 'fix: x'", "main", False),
    ("git commit -m 'fix: x'", "main", True),
    ("git -c user.name='Claude Opcode' commit -q -m 'docs: x'", "main", True),
    ("git -c user.name=\"Claude Opcode\" commit -q -m \"docs: x\"", "main", True),
    ("git cherry-pick abc123", "main", True),
    ("git merge feat/x", "main", True),
    ("git merge --ff-only origin/main", "main", False),
    ("git pull --ff-only", "main", False),
    ("git pull", "main", True),
    ("git commit -m 'fix: the main loop'", "fix/x", False),
    ("git commit -m 'test: x\n\nRan cargo test --workspace and git push --force never'", "fix/x", False),
    ("git commit -F - <<EOF\nfix: x\n\nRan cargo test --workspace\nEOF", "fix/x", False),
    ("git log --oneline main", "main", False),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA}", "x", False),
    (f"gh pr merge 9 --repo o/r --squash --match-head-commit {A_SHA} 2>&1 | tail -2", "x", False),
    (f"gh pr merge 9 -s --match-head-commit={A_SHA}", "x", False),
    (f"gh pr merge 9 -sd --match-head-commit \"{A_SHA}\"", "x", False),
    (f"gh pr merge 9 -Ro/r -R=o/r -s --match-head-commit {A_SHA.upper()}", "x", False),
    (f"gh pr merge 9 --squash --subject 'chore: x (#9)' --body-file - --match-head-commit {A_SHA} --disable-auto", "x", False),
    (f"gh pr merge 9 --squash --body --merge -b --rebase -b-m --match-head-commit {A_SHA}", "x", False),
    (f"gh pr merge 9 -s --body-file --auto -F -r --subject --merge -t -m --match-head-commit {A_SHA}", "x", False),
    (f"gh pr merge 9 -s --author-email --rebase -A -m --repo --merge -R -r --match-head-commit {A_SHA}", "x", False),
    (f"cd /scratch/wt && gh pr merge 9 --squash --match-head-commit {A_SHA} && gh pr view 9 --json state", "x", False),
    (f"gh pr merge --squash --match-head-commit {A_SHA} -- 9", "x", False),
    ("gh pr merge 9 --squash --match-head-commit abc123", "x", True),
    ("gh pr merge 9 --repo o/r --squash --match-head-commit abc123 2>&1 | tail -2", "x", True),
    ("gh pr merge 9 --merge --body=--squash --match-head-commit abc", "x", True),
    (f"gh pr merge 9 --merge --body=--squash --match-head-commit {A_SHA}", "x", True),
    ("gh pr merge 9 --squash --subject=--match-head-commit", "x", True),
    (f"gh pr merge 9 --squash --subject=--match-head-commit={A_SHA}", "x", True),
    ("gh pr merge 9 --squash --match-head-commit \"$HEAD\"", "x", True),
    ("gh pr merge 9 --squash --match-head-commit=${HEAD}", "x", True),
    ("gh pr merge 9 --squash --match-head-commit \"$(git rev-parse HEAD)\"", "x", True),
    ("gh pr merge 9 --squash --match-head-commit", "x", True),
    ("gh pr merge 9 --squash --match-head-commit=", "x", True),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA}0", "x", True),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA[:-1]}g", "x", True),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA} --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA} --match-head-commit=abc123", "x", True),
    (f"gh pr merge 9 --squash --match-head-commit --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --body --squash --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -b --squash --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -b-s --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --body-file --squash --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -F -s --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --subject --squash --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -t -s --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --author-email --squash --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -A -s --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --repo --squash --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -R -s --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --squash -t --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA} --merge", "x", True),
    (f"gh pr merge 9 --squash --rebase --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -s -m --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -sr --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --squash --auto --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --squash=true --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 -s=true --match-head-commit {A_SHA}", "x", True),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA} --no-such-option", "x", True),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA} -x", "x", True),
    (f"gh pr merge 9 -- --squash --match-head-commit {A_SHA}", "x", True),
    (f"git fetch && gh pr merge 9 --merge --body=--squash --match-head-commit {A_SHA} | tail -2", "x", True),
    ("S=/scratch; gh pr merge 9 --squash --match-head-commit $HEAD; echo done", "x", True),
    ("gh pr merge 9 --squash --admin --match-head-commit abc123", "x", True),
    ("gh pr merge 9 --repo o/r --squash --admin --match-head-commit abc123 2>&1 | tail -2", "x", True),
    ("gh pr merge 9 --admin --squash --match-head-commit=abc123", "x", True),
    ("gh pr merge 9 --squash --admin", "x", True),
    ("gh pr merge 9 --merge --match-head-commit abc123", "x", True),
    (f"gh pr merge 9 --merge --match-head-commit {A_SHA}", "x", True),
    ("gh pr view 9 --json state", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA}", "x", False),
    (f"gh api --method PUT /repos/o/r/pulls/9/merge -f sha={A_SHA} -f merge_method=squash 2>&1 | tail -3", "x", False),
    (f"gh api -X PUT \"repos/o/r/pulls/9/merge\" -f merge_method=\"squash\" -f sha=\"{A_SHA}\"", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f 'sha={A_SHA}'", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA.upper()}", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA} -f commit_title='chore: x (#9)'", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f commit_title=x -f merge_method=squash -f commit_message='a b' -f sha={A_SHA}", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge --field merge_method=squash --field sha={A_SHA}", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge --raw-field merge_method=squash --raw-field sha={A_SHA}", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -F merge_method=squash -F sha={A_SHA}", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge --field=merge_method=squash --raw-field=sha={A_SHA}", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -fmerge_method=squash -F=sha={A_SHA}", "x", False),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -if merge_method=squash -i -f sha={A_SHA} --silent", "x", False),
    (f"gh api -X PUT -H 'Accept: x' -q .sha repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA}", "x", False),
    (f"cd /scratch/wt && gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA} && gh pr view 9", "x", False),
    ("gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha=abc123", "x", True),
    ("gh api --method PUT /repos/o/r/pulls/9/merge -f sha=abc123 -f merge_method=squash 2>&1 | tail -3", "x", True),
    ("gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha=abc123 -f commit_title='chore: x (#9)'", "x", True),
    ("gh api -X PUT \"repos/o/r/pulls/9/merge\" -f merge_method=\"squash\" -f sha=\"$HEAD\"", "x", True),
    ("gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha=${HEAD}", "x", True),
    ("gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha=\"$(git rev-parse HEAD)\"", "x", True),
    ("gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha=", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA}0", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA[:-1]}g", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f commit_title=sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f sha={A_SHA} -f commit_message=merge_method=squash", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA} -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA} -f sha[]={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f merge_method=squash -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=SQUASH -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -F sha=@head.txt", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -H -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash --header -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash --raw-field -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -- -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA} -h", "x", True),
    (f"gh api -X PUT 'repos/o/r/pulls/9/merge?merge_method=squash&sha={A_SHA}'", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA} --input merge.json", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA} --input=-", "x", True),
    (f"git fetch && gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f commit_title=sha={A_SHA} | tail -3", "x", True),
    (f"S=/scratch; gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha=$HEAD; echo done", "x", True),
    ("gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f", "x", True),
    ("gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f sha={A_SHA}", "x", True),
    ("gh api -X PUT repos/o/r/pulls/9/merge -f sha=abc123", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=merge -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=rebase -f merge_method=squash -f sha={A_SHA}", "x", True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f head_sha={A_SHA}", "x", True),
    ("gh api -X PUT repos/o/r/pulls/9/merge", "x", True),
    ("gh api -XPUT https://api.github.com/repos/o/r/pulls/9/merge --input merge.json", "x", True),
    (f"gh api repos/o/r/pulls/9/merge -f sha={A_SHA}", "x", True),
    ("gh api repos/o/r/pulls/9/merge", "x", False),
    ("gh api -X PUT repos/o/r/pulls/9/update-branch", "x", False),
    ("gh api repos/o/r/pulls/9/reviews", "x", False),
    ("gh pr comment 9 --body \"$(cat <<EOF\nI ran cargo test\nEOF\n)\"", "x", False),
    ("gh api repos/o/r/rulesets", "x", False),
    ("gh api -X DELETE repos/o/r/rulesets/7", "x", True),
    ("gh api repos/o/r/rulesets --input rules.json", "x", True),
    ("gh api --method PUT repos/o/r/branches/main/protection", "x", True),
    ("cargo test --workspace --locked", "x", True),
    ("cargo -q test", "x", True),
    ("cargo --locked test -p vertex-compiler", "x", True),
    ("cargo t", "x", True),
    ("cargo r -- examples/factorial.vtx", "x", True),
    ("cargo llvm-cov --workspace", "x", True),
    ("env X=1 cargo test", "x", True),
    ("sh -c 'cargo test --workspace'", "x", True),
    ("cd compiler && cargo +nightly bench", "x", True),
    ("cargo run -p vertex-cli -- examples/factorial.vtx", "x", True),
    ("./target/release/vertex big.vtx", "x", True),
    ("/tmp/s/vtx018-target/debug/deps/vertex_compiler-0a1b2c3d --test-threads=4", "x", True),
    ("$CARGO_TARGET_DIR/release/vertex big.vtx", "x", True),
    ("orchestration/capped cargo build --release && ./target/release/vertex big.vtx", "x", True),
    ("orchestration/capped cargo test -p a; cargo test -p b", "x", True),
    ("orchestration/capped cargo test --workspace --locked", "x", False),
    ("CARGO_TARGET_DIR=/tmp/t /abs/path/orchestration/capped cargo test -p vertex-compiler --lib codegen", "x", False),
    ("orchestration/capped ./target/release/vertex big.vtx", "x", False),
    ("(ulimit -v 8000000; timeout 300 cargo test -j 4 -- --test-threads=4)", "x", False),
    ("cd /p && cargo fmt --all && (ulimit -v 8000000; timeout 300 cargo clippy -- -D warnings 2>&1 | grep -c x; timeout 300 cargo test -j 4 2>&1 | grep result)", "x", False),
    ("(ulimit -v 8000000; cargo test)", "x", True),
    ("orchestration/checks.sh", "x", False),
    ("python3 -I orchestration/mutate.py --list m.json --filter ir::lower", "x", False),
    ("cargo fmt --all --check && cargo clippy --workspace -- -D warnings", "x", False),
    ("cargo build --release", "x", False),
    ("grep -rn 'cargo test' docs/", "x", False),
    ("grep -rn cargo test docs/", "x", False),
    ("python3 - <<'EOF'\nprint('cargo test')\nEOF", "x", False),
    ("cat > notes.md <<EOF\nNever git push --force\nEOF", "x", False),
    ("ls target/debug/", "x", False),
    ("sha256sum target/release/vertex", "x", False),
    ("readelf -h /tmp/x-target/debug/out", "x", False),
    ("for n in 5000 20000 80000; do ./target/release/vertex gen$n.vtx; done", "x", True),
    ("while true; do cargo test; done", "x", True),
    ("if cargo test -p vertex-compiler; then echo ok; fi", "x", True),
    ("for n in 1 2; do orchestration/capped ./target/release/vertex gen$n.vtx; done", "x", False),
    ("git -c 'user.name=Claude Opcode' push --force origin feat/x", "feat/x", True),
    ("git -c \"user.name=Claude Opcode\" commit -q -m \"fix: x\"", "main", True),
    ("git -c 'user.name=Claude Opcode' commit -q -m 'fix: x'", "fix/x", False),
    ("orchestration/capped git push --force origin feat/x", "feat/x", True),
    ("perf stat ./target/release/vertex big.vtx", "x", True),
    ("valgrind ./target/debug/vertex x.vtx", "x", True),
    ("strace -f cargo test", "x", True),
    ("taskset -c 0 cargo bench", "x", True),
    ("hyperfine './target/release/vertex big.vtx'", "x", True),
    ("hyperfine -w 3 './target/release/vertex big.vtx'", "x", True),
    ("ls *.vtx | xargs ./target/release/vertex", "x", True),
    ("find . -name '*.vtx' -exec ./target/release/vertex {} +", "x", True),
    ("find target/release -name '*.d'", "x", False),
    ("git rebase -x 'cargo test' feat/base", "feat/x", True),
    ("git bisect run cargo test", "feat/x", True),
    ("bash <<'EOF'\ncargo test --workspace\nEOF", "x", True),
    ("bash <<'EOF'\norchestration/capped cargo test --workspace\nEOF", "x", False),
    ("orchestration/capped sh -c 'cargo build && ./target/release/vertex x'", "x", False),
    ("orchestration/capped sh -c 'cargo build && git push --force'", "x", True),
    ("orchestration/capped perf stat ./target/release/vertex big.vtx", "x", False),
    ("ulimit -s unlimited -v 8000000; timeout 300 cargo test -j 4", "x", False),
    ("git commit -m 'feat: x'", "feat/x", False, True),
    ("git push -u origin feat/x", "feat/x", True, True),
    ("gh pr merge 9 --squash --admin --match-head-commit abc123", "x", True, True),
    ("gh pr comment 9 --body-file review.md", "x", True, True),
    ("gh pr create --base main --head feat/x --title t --body-file b.md", "x", True, True),
    ("gh api -X POST repos/o/r/issues/1/comments -f body=x", "x", True, True),
    (f"gh pr merge 9 --squash --match-head-commit {A_SHA}", "x", True, True),
    (f"gh pr merge 9 -s --match-head-commit={A_SHA}", "x", True, True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge -f merge_method=squash -f sha={A_SHA}", "x", True, True),
    (f"gh api -X PUT repos/o/r/pulls/9/merge --field merge_method=squash --field sha={A_SHA}", "x", True, True),
    ("gh api repos/o/r/pulls/9/merge", "x", False, True),
    ("gh pr view 9 --json headRefOid", "x", False, True),
    ("gh pr checks 9", "x", False, True),
    ("gh pr diff 9", "x", False, True),
]


def branch_in_a_case(directory, branch):
    """The branch of a directory in the cases: those under `/scratch` are on
    a branch of their own, every other on the branch the case names. So a
    directory worked out wrongly does not pass for one that may be
    committed in. The guard never asks for the branch of a directory it
    does not know."""
    assert directory is not None, "the branch of an unknown directory was asked for"
    return "feat/elsewhere" if directory.startswith("/scratch") else branch


def self_test():
    failures = []
    for case in CASES:
        command, branch, expected = case[:3]
        in_agent = len(case) > 3 and case[3]
        found = refusal(command, ".", lambda directory, branch=branch: branch_in_a_case(directory, branch), in_agent)
        if (found is not None) != expected:
            failures.append((command, branch, expected, in_agent))
    for command, branch, expected, in_agent in failures:
        print(f"wrong on {command!r} (branch {branch}, agent {in_agent}): expected refused={expected}")
    print(f"guard: {len(CASES) - len(failures)} of {len(CASES)} cases right")
    return 1 if failures else 0


def main():
    if "--self-test" in sys.argv[1:]:
        return self_test()
    try:
        call = json.load(sys.stdin)
        if not isinstance(call, dict) or call.get("tool_name") != "Bash":
            return 0
        command = str((call.get("tool_input") or {}).get("command") or "")
        reason = refusal(command, call.get("cwd") or ".", in_agent=bool(call.get("agent_id")))
    except Exception as error:  # a broken guard must not stop every command
        print(f"guard.py failed and let the command through: {error!r}", file=sys.stderr)
        return 1  # not 2: Claude Code shows the message and runs the command
    if reason is None:
        return 0
    print(reason, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main())
