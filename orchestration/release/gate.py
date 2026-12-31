"""The release gate: may this commit be released?

    GH_TOKEN=... GITHUB_REPOSITORY=owner/name \\
        python3 -I orchestration/release/gate.py --commit SHA (--tag TAG | --rehearsal)

It asks GitHub, changes nothing, and passes when all of this holds:

- the tag is `v` and the version in the commit's Cargo.toml;
- the commit is on main;
- it is what one pull request was merged as, and the last head of that pull
  request is approved by the owner, or by a vendor's bot (GOVERNANCE.md) whose
  review names that head in its text. Whoever opened the pull request does not
  count, and for one that neither the owner nor a bot opened only the owner
  does. None of the three asks for changes. A reviewer's latest review counts;
- every run of CI for the push of that commit to main passed;
- the environment `release` waits for the owner, and for nobody else, and lets
  the owner approve a run that the owner's own tag started.

`--rehearsal` leaves out the tag's name and nothing else. One of the two has to
be given, so that a workflow that loses the tag gets no pass.

Exit status: 0 it passes; 1 refused, with every reason; 2 nothing can be said,
because an answer was missing, malformed or an error, or the call was wrong.
Only 0 is a pass.

What it cannot see:
- What a review covered. And the owner's review need not name the head: the
  owner confirms it outside GitHub (.claude/skills/vertex-merge/SKILL.md).
- Who wrote a change: it knows only who opened the pull request.
- That an approval came after the merge.
- What was merged before this commit: that was for the merge gate.
- Whether the owner's account was the owner.
- Whether the tag points to this commit: the caller says so.
- A changed gate: the workflow that runs is the tagged commit's own, with this
  file. Only the rules on who may push a tag protect against that.
- The environment's other settings: whether administrators may bypass its
  rules, and which tags may use it. The owner sets both.
"""

import argparse
import http.client
import json
import os
import pathlib
import re
import subprocess
import sys
import tomllib
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[2]
PASSED, REFUSED, UNKNOWN = 0, 1, 2
BOTS = {"vertex-claude-bot[bot]", "vertex-chatgpt-bot[bot]"}
ENVIRONMENT = "release"
# The next version, 2026-03-10, has no `merge_commit_sha`. GitHub answers this
# one until March 2028 and then with an error, which is never a pass.
API_VERSION = "2022-11-28"
SECONDS, PAGE, MOST_PAGES = 30, 100, 20


class Refused(Exception):
    """The answers are there, and they say no."""


class Unknown(Exception):
    """Nothing can be said."""


class NoRedirect(urllib.request.HTTPRedirectHandler):
    """A redirect is an error: the token goes to no other address."""

    def redirect_request(self, *_):
        return None


def at(value, *path):
    """The field at `path`, which has to be there."""
    for key in path:
        if not isinstance(value, dict) or key not in value:
            raise Unknown(f"an answer without the field {'.'.join(path)}")
        value = value[key]
    return value


def text_at(value, *path):
    found = at(value, *path)
    if not isinstance(found, str) or not found:
        raise Unknown(f"an answer whose field {'.'.join(path)} is no text")
    return found


def number_at(value, *path):
    found = at(value, *path)
    if type(found) is not int:  # True is an int to isinstance
        raise Unknown(f"an answer whose field {'.'.join(path)} is no number")
    return found


class GitHub:
    def __init__(self, api, repository, token):
        self.api, self.repository, self.token = api, repository, token
        self.owner = repository.partition("/")[0]
        self.opener = urllib.request.build_opener(NoRedirect)

    def get(self, url, name):
        """The JSON at `url`, and the address of the next page or None."""
        request = urllib.request.Request(url, headers={
            "Accept": "application/vnd.github+json",
            "Authorization": f"Bearer {self.token}",
            "X-GitHub-Api-Version": API_VERSION,
        })
        try:
            with self.opener.open(request, timeout=SECONDS) as answer:
                if answer.status != 200:
                    raise Unknown(f"{name}: status {answer.status}")
                value, link = json.loads(answer.read()), answer.headers.get("Link", "")
        except urllib.error.HTTPError as error:
            error.close()
            raise Unknown(f"{name}: status {error.code}") from None
        except (OSError, ValueError, http.client.HTTPException, RecursionError) as error:
            raise Unknown(f"{name}: {type(error).__name__}") from None
        following = re.search(r'<([^<>]*)>; rel="next"', link)
        return value, following and following[1]

    def one(self, path, query):
        return self.get(f"{self.api}/repos/{self.repository}/{path}?{query}", path)[0]

    def every(self, path, query="", key=None):
        """Every entry of a list, from all its pages: the answers are lists,
        or have the list under `key` beside its `total_count`."""
        first = f"{self.api}/repos/{self.repository}/{path}?{query}per_page={PAGE}"
        url, entries = first, []
        for number in range(1, MOST_PAGES + 1):
            value, url = self.get(url, path)
            page = at(value, key) if key else value
            if not isinstance(page, list):
                raise Unknown(f"{path}: an answer that is no list")
            entries += page
            if url is None and not key and len(page) >= PAGE:
                # Full, and it names no next page: nothing else would show that
                # the name was lost, as `total_count` does for the others.
                url = f"{first}&page={number + 1}"
            if url is None:
                break
            if not url.startswith(f"{self.api}/"):
                raise Unknown(f"{path}: its next page is on another server")
        else:
            raise Unknown(f"{path}: more than {MOST_PAGES} pages")
        if key and number_at(value, "total_count") != len(entries):
            raise Unknown(f"{path}: says {value['total_count']} and gives {len(entries)}")
        return entries


def check_tag(commit, tag):
    done = subprocess.run(["git", "-C", str(ROOT), "show", f"{commit}:Cargo.toml"], capture_output=True)
    if done.returncode != 0:
        raise Unknown("the commit's Cargo.toml cannot be read")
    try:
        version = text_at(tomllib.loads(done.stdout.decode()), "workspace", "package", "version")
    except (ValueError, Unknown):
        raise Unknown("the commit's Cargo.toml names no version") from None
    if tag != f"v{version}":
        raise Refused(f"the tag is {tag!r}, and the commit's version asks for v{version}")
    return f"{tag} is the version in Cargo.toml"


def check_main(github, commit):
    compared = github.one(f"compare/{commit}...main", "per_page=1")
    if text_at(compared, "merge_base_commit", "sha") != commit:
        raise Refused("the commit is not on main")
    return "the commit is on main"


def merged_pull(github, commit):
    """The one pull request that was merged into main as `commit`."""
    merged = [
        pull for pull in github.every(f"commits/{commit}/pulls")
        if at(pull, "merged_at") is not None and text_at(pull, "merged_at")
        and at(pull, "merge_commit_sha") == commit
        and at(pull, "base", "ref") == "main"
        and at(pull, "base", "repo", "full_name") == github.repository
    ]
    if not merged:
        raise Refused("no pull request was merged into main as this commit")
    if len(merged) > 1:
        raise Refused(f"{len(merged)} pull requests were merged as this commit")
    return merged[0]


def check_review(github, commit):
    pull = merged_pull(github, commit)
    number, head, author = number_at(pull, "number"), text_at(pull, "head", "sha"), text_at(pull, "user", "login")
    latest = {}
    for review in github.every(f"pulls/{number}/reviews"):  # oldest first
        if at(review, "user") is None:  # the account was deleted
            continue
        login, state = text_at(review, "user", "login"), text_at(review, "state")
        if state != "COMMENTED":
            latest[login] = (state, at(review, "commit_id"), at(review, "body"))
    owner = github.owner
    counted = {login: latest[login] for login in sorted(BOTS | {owner}) if login in latest and login != author}
    for login, (state, _, _) in counted.items():
        if state == "CHANGES_REQUESTED":
            raise Refused(f"#{number} is not approved: {login} asks for changes")
    approved = [
        login for login, (state, commit_id, body) in counted.items()
        if (state, commit_id) == ("APPROVED", head) and (login == owner or names(body, head))
    ]
    if author not in BOTS | {owner} and owner not in approved:
        raise Refused(f"#{number} was opened by {author}, and the owner has not approved its last head {head}")
    if not approved:
        raise Refused(f"#{number} has no approval of its last head {head} by the owner, or by a bot that names it "
                      "in its text, other than whoever opened it")
    return f"#{number} by {author}, last head {head}, approved by {' and '.join(approved)}"


def names(body, head):
    """GitHub moves a review's `commit_id` to a later head when only main was
    merged in: the head that the reviewer read is the one in the text."""
    return isinstance(body, str) and head in body


def check_ci(github, commit):
    runs = github.every("actions/workflows/ci.yml/runs", f"head_sha={commit}&event=push&branch=main&", "workflow_runs")
    wanted = {
        "path": ".github/workflows/ci.yml", "event": "push", "head_branch": "main",
        "head_sha": commit, "status": "completed", "conclusion": "success",
    }
    if not runs:
        raise Refused("CI has not run for the push of this commit to main")
    for run in runs:
        for name, value in wanted.items():
            if at(run, name) != value:
                raise Refused(f"a run of CI has the {name} {at(run, name)}, not {value}")
    return f"CI passed on main, runs: {len(runs)}"


def check_environment(github):
    found = [
        environment for environment in github.every("environments", key="environments")
        if text_at(environment, "name").lower() == ENVIRONMENT  # GitHub ignores the case
    ]
    if len(found) != 1:
        raise Refused(f"there is no environment {ENVIRONMENT}, or more than one")
    rules = at(found[0], "protection_rules")
    if not isinstance(rules, list):
        raise Unknown("an answer whose field protection_rules is no list")
    reviewers = []
    for rule in rules:
        if text_at(rule, "type") == "required_reviewers":
            listed, prevented = at(rule, "reviewers"), at(rule, "prevent_self_review")
            if not isinstance(listed, list):
                raise Unknown("an answer whose field reviewers is no list")
            if not isinstance(prevented, bool):
                raise Unknown("an answer whose field prevent_self_review is neither true nor false")
            if prevented:
                raise Refused(f"the environment {ENVIRONMENT} prevents self-review: the owner could not approve the owner's tag")
            for entry in listed:
                kind = text_at(entry, "type")
                reviewers.append(text_at(entry, "reviewer", "login") if kind == "User" else f"a {kind}")
    if not reviewers:
        raise Refused(f"the environment {ENVIRONMENT} has no required reviewer")
    if reviewers != [github.owner]:
        raise Refused(f"the environment {ENVIRONMENT} waits for somebody else than {github.owner} alone")
    return f"the environment {ENVIRONMENT} waits for {github.owner}"


def settings(arguments, variables):
    """What the caller gave, or Unknown before anything is asked."""
    if not re.fullmatch(r"[0-9a-f]{40}", arguments.commit):
        raise Unknown(f"the commit is not a full SHA: {arguments.commit!r}")
    if not re.fullmatch(r"[!-~]+", variables.get("GH_TOKEN", "")):
        raise Unknown("GH_TOKEN is not set, or no token")
    repository = variables.get("GITHUB_REPOSITORY", "")
    if not re.fullmatch(r"[\w.-]+/[\w.-]+", repository, re.ASCII):
        raise Unknown(f"GITHUB_REPOSITORY is not owner/name: {repository!r}")
    return GitHub(variables.get("GITHUB_API_URL", "https://api.github.com"), repository, variables["GH_TOKEN"])


def outcome(check):
    """The status of one check, and what to say of it."""
    try:
        return PASSED, f"ok: {check()}"
    except Refused as refused:
        return REFUSED, f"refused: {refused}"
    except Unknown as unknown:
        return UNKNOWN, f"unknown: {unknown}"
    except Exception as error:  # Python's own status for these is 1, and its words may hold the token
        return UNKNOWN, f"unknown: an unexpected {type(error).__name__}"


def say(words):
    """One line, in ASCII, whatever is in GitHub's answers: nobody's text can
    look like a line of the gate."""
    print(words.encode("unicode_escape").decode())


def main(arguments, variables):
    parser = argparse.ArgumentParser(description="May this commit be released?")
    parser.add_argument("--commit", required=True, help="the full SHA")
    kind = parser.add_mutually_exclusive_group(required=True)
    kind.add_argument("--tag", help="the tag of the release")
    kind.add_argument("--rehearsal", action="store_true", help="there is no tag, and nothing will be released")
    given = parser.parse_args(arguments)
    commit, tag = given.commit, given.tag
    try:
        github = settings(given, variables)
    except Unknown as unknown:
        say(f"unknown: {unknown}")
        say("gate: NOTHING CAN BE SAID")
        return UNKNOWN
    checks = [
        lambda: check_main(github, commit),
        lambda: check_review(github, commit),
        lambda: check_ci(github, commit),
        lambda: check_environment(github),
    ]
    if not given.rehearsal:
        checks.insert(0, lambda: check_tag(commit, tag))
    found = [outcome(check) for check in checks]
    for _, words in found:
        say(words)
    statuses = {status for status, _ in found}
    status = REFUSED if REFUSED in statuses else UNKNOWN if UNKNOWN in statuses else PASSED
    what = f"a rehearsal, no tag, at {commit}" if given.rehearsal else f"{tag} at {commit}"
    say({PASSED: f"gate: PASSED for {what}", REFUSED: "gate: REFUSED", UNKNOWN: "gate: NOTHING CAN BE SAID"}[status])
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:], os.environ))
