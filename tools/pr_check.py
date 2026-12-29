#!/usr/bin/env python3
"""Check a pull request against the routine in CONTRIBUTING.md ("Sending a pull request").

Eight checks, on the pull request's title, description and diff:
  issue     a line "Part of #N", or "Fixes #N" on an issue's last part, or "No issue: <why>" for a
            change too small for an issue;
  sections  "What this is", "Change" and "Validation" are written, not left as the template's
            comments, and "Decisions" and "Next" are there;
  default   a "Changes a default: no" or "Changes a default: yes - <what>" line;
  size      at most 500 changed lines, generated files aside, or a "Large because: <reason>" line;
  tests     a "Test change: <reason>" line when the diff changes or deletes a line of an existing
            test, a plugin test case or golden/holds.json;
  release   only a release PR (its title starts with "Release") changes the plugin's version, and it
            must; only a release PR changes golden/reports/ or STATUS.md; every other PR says on a "Version: minor|patch|none" line what the next release does;
  decisions a new decision is a file decisions/<issue>-p<part>.<n>.md, never a numbered entry added
            to DECISIONS.md (decisions/README.md);
  code map  a source file that the diff adds is in DESIGN.md, "Code map", and one that it takes out isn't.

    python -I tools/pr_check.py --body pr-body.md                     # against origin/master
    python -I tools/pr_check.py --base 41-p1-score --body pr-body.md   # a stacked part
    python -I tools/pr_check.py --base <sha> --head <sha> --body-env PR_BODY --title-env PR_TITLE --summary <file>

Exit status: 0 when every check passes, 1 when one fails, 2 for bad arguments or a git error.
.github/workflows/pr-checks.yml runs it on each pull request that is not a draft, and
tools/tests/test_pr_check.py tests it.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

BUDGET = 500
# Files a tool writes. They don't count towards the size budget.
GENERATED = (re.compile(r"^golden/reports/"), re.compile(r"^Cargo\.lock$"), re.compile(r"^decisions/INDEX\.md$"))
# Files whose existing lines are test expectations: a changed or deleted line needs "Test change:".
TEST_FILES = (re.compile(r"^crates/[^/]+/tests/"), re.compile(r"^stl-rebuild/tests/"))
# Any change here takes a golden out of the gates, or puts one back.
HOLDS = "golden/holds.json"
# The plugin's manifest: its "version" moves only in a release PR.
MANIFEST = "stl-rebuild/plugin.json"
# Decisions 169-250 live in DECISIONS.md; later ones are one file each in decisions/.
OLD_DECISIONS = "DECISIONS.md"
DECISION_ENTRY = re.compile(r"^\+\d+\.[ \t]", re.M)
DECISION_FILE = re.compile(r"^decisions/(?:README\.md|INDEX\.md|\d+-p[0-9a-z]+\.\d+\.md)$")
# Files only a release PR changes: the golden run's reports and STATUS.md describe `master`.
RELEASE_ONLY = (re.compile(r"^golden/reports/"), re.compile(r"^STATUS\.md$"))
RELEASE_TITLE = re.compile(r"^[ \t]*release\b", re.I)
# The crates keep their unit tests in one module at the end of each source file, after #[cfg(test)].
RUST_SOURCE = re.compile(r"^crates/[^/]+/src/.+\.rs$")
# DESIGN.md's map of the code: a table for each crate, under its path, with each source file's name in backticks.
CODE_MAP = "DESIGN.md"
MAPPED_CRATE = re.compile(r"^### `(crates/[^/`]+/src)`.*$", re.M)
MAPPED_FILE = re.compile(r"^\| `([^`]+\.rs)` \|", re.M)
TEST_MODULE = re.compile(r"^\s*#\[cfg\(test\)\]")

# The description's sections, and how many words of its own text each needs.
SECTIONS = (("What this is", 10), ("Change", 30), ("Validation", 10), ("Decisions", 1), ("Next", 1))
REASON_WORDS = 4

# GitHub's closing keywords, or "Part of", at the start of a line (a list marker, quote or bold allowed).
ISSUE_LINE = re.compile(r"^[-*_> \t]*(?:part of|fix(?:e[sd])?|close[sd]?|resolve[sd]?)[ \t]+#(\d+)\b.*$",
                        re.I | re.M)
NO_ISSUE_LINE = re.compile(r"^[ \t]*no issue:[ \t]*(?P<reason>.*)$", re.I | re.M)
DEFAULT_LINE = re.compile(r"^[ \t]*changes a default:[ \t]*(?P<answer>.*)$", re.I | re.M)
TEST_LINE = re.compile(r"^[ \t]*test change:[ \t]*(?P<reason>.*)$", re.I | re.M)
VERSION_LINE = re.compile(r"^[ \t]*version:[ \t]*(?P<answer>\S.*)$", re.I | re.M)
LARGE_LINE = re.compile(r"^[ \t]*large because:[ \t]*(?P<reason>.*)$", re.I | re.M)
HEADING = re.compile(r"^ {0,3}#{2,3}[ \t]+(?P<title>.+?)[ \t#]*$", re.M)
COMMENT = re.compile(r"<!--.*?-->", re.S)
WORD = re.compile(r"[^\W_]+(?:['’-][^\W_]+)*")
HUNK = re.compile(r"^@@ -(\d+)(?:,(\d+))? \+\d+(?:,\d+)? @@", re.M)


class GitError(Exception):
    """A git command failed."""


@dataclass
class Result:
    name: str
    ok: bool
    message: str


@dataclass
class DiffFacts:
    size: int = 0
    generated: int = 0
    files: list[tuple[str, int]] = field(default_factory=list)
    binary: list[str] = field(default_factory=list)
    test_changes: list[str] = field(default_factory=list)
    # The manifest's version before and after, when the diff changes it.
    version_change: tuple[str, str] | None = None
    # Numbered entries added to DECISIONS.md, and added files in decisions/ whose names don't fit.
    old_log_entries: int = 0
    # Changed files only a release PR may change.
    release_only: list[str] = field(default_factory=list)
    misnamed_decisions: list[str] = field(default_factory=list)
    # Added source files that the code map lacks, and removed ones that it still has.
    unmapped: list[str] = field(default_factory=list)
    still_mapped: list[str] = field(default_factory=list)


def git(cwd: Path | None, *args: str) -> str:
    run = subprocess.run(["git", *args], cwd=cwd, capture_output=True, text=True, encoding="utf-8",
                         errors="replace", check=False)
    if run.returncode != 0:
        raise GitError(f"git {' '.join(args)}: {run.stderr.strip() or f'exit {run.returncode}'}")
    return run.stdout


def words(text: str) -> int:
    return len(WORD.findall(text))


def visible(body: str) -> str:
    """The description as GitHub shows it: no HTML comments, Unix line ends."""
    return COMMENT.sub("", body.replace("\r\n", "\n").replace("\r", "\n"))


def sections(text: str) -> dict[str, str]:
    """The text under each '##' or '###' heading, up to the next one, keyed by the heading in lower case.

    The issue line and the template's own lines are taken out first, so they don't count as a
    section's words."""
    for line in (ISSUE_LINE, NO_ISSUE_LINE, DEFAULT_LINE, TEST_LINE, LARGE_LINE, VERSION_LINE):
        text = line.sub("", text)
    marks = list(HEADING.finditer(text))
    found: dict[str, str] = {}
    for i, mark in enumerate(marks):
        end = marks[i + 1].start() if i + 1 < len(marks) else len(text)
        title = mark["title"].strip().rstrip(":").lower()
        found.setdefault(title, text[mark.end():end])
    if "change" not in found and "changes" in found:
        found["change"] = found["changes"]
    return found


def check_issue(text: str) -> Result:
    match = ISSUE_LINE.search(text)
    if match:
        return Result("issue", True, match.group(0).strip())
    if reason_given(NO_ISSUE_LINE, text):
        return Result("issue", True, NO_ISSUE_LINE.search(text).group(0).strip())
    return Result("issue", False, 'no issue line: write "Part of #N" with the issue\'s number, '
                                  '"Fixes #N" on the issue\'s last part, or "No issue: <why>" for a typo-sized change')


def check_sections(text: str) -> Result:
    found = sections(text)
    missing = [title for title, _ in SECTIONS if title.lower() not in found]
    thin = [f"{title} has {words(found[title.lower()])} of {need} words"
            for title, need in SECTIONS
            if title.lower() in found and words(found[title.lower()]) < need]
    if not missing and not thin:
        return Result("sections", True, ", ".join(title for title, _ in SECTIONS))
    problems = []
    if missing:
        problems.append("missing: " + ", ".join(f'"## {title}"' for title in missing))
    if thin:
        problems.append("not written yet: " + "; ".join(thin))
    return Result("sections", False, "; ".join(problems) + " (the template's comments don't count)")


def check_default(text: str) -> Result:
    match = DEFAULT_LINE.search(text)
    if not match:
        return Result("default", False, 'no "Changes a default:" line: write "Changes a default: no", '
                                        'or "Changes a default: yes — <what>"')
    answer = match["answer"].strip()
    if re.match(r"no\b", answer, re.I):
        return Result("default", True, match.group(0).strip())
    said = re.fullmatch(r"yes[ \t]*[—–:-]+[ \t]*(?P<what>.+)", answer, re.I)
    if said and words(said["what"]) >= 2:
        return Result("default", True, match.group(0).strip())
    return Result("default", False, '"Changes a default:" says neither "no" nor "yes — <what>": '
                                    'name the default that changes')


def reason_given(line: re.Pattern[str], text: str) -> bool:
    return any(words(match["reason"]) >= REASON_WORDS for match in line.finditer(text))


def check_size(text: str, facts: DiffFacts) -> Result:
    aside = f"generated files aside ({facts.generated} lines)" if facts.generated else "generated files aside"
    if facts.size <= BUDGET:
        return Result("size", True, f"{facts.size} changed lines, {aside}; the limit is {BUDGET}")
    if reason_given(LARGE_LINE, text):
        return Result("size", True, f"{facts.size} changed lines, over the limit of {BUDGET}, "
                                    'with a "Large because:" line')
    biggest = ", ".join(f"{path} ({lines})" for path, lines in sorted(facts.files, key=lambda f: -f[1])[:3])
    return Result("size", False, f"{facts.size} changed lines, {aside}: over the limit of {BUDGET}. "
                                 "Split the part, or say why it can't be split on a "
                                 f'"Large because: <reason>" line. Largest: {biggest}')


def check_tests(text: str, facts: DiffFacts) -> Result:
    if not facts.test_changes:
        return Result("tests", True, "no existing test, plugin test case or hold changed")
    changed = ", ".join(facts.test_changes)
    if reason_given(TEST_LINE, text):
        return Result("tests", True, f'existing test lines changed in {changed}, with a "Test change:" line')
    return Result("tests", False, f"existing test lines changed in {changed}: say why the old lines were "
                                  'wrong on a "Test change: <reason>" line')


def check_release(title: str, text: str, facts: DiffFacts) -> Result:
    change = facts.version_change
    if RELEASE_TITLE.match(title):
        if change:
            return Result("release", True, f"a release PR: the version goes from {change[0]} to {change[1]}")
        return Result("release", False, f'the title says "Release", but {MANIFEST}\'s version doesn\'t change: '
                                        "a release PR bumps it")
    if facts.release_only:
        return Result("release", False, ", ".join(facts.release_only) + " change, but only a release PR commits the "
                                        "golden reports and STATUS.md: put them back (git checkout origin/master -- "
                                        "golden/reports STATUS.md) and give the numbers in the Validation section")
    if change:
        return Result("release", False, f"{MANIFEST}'s version goes from {change[0]} to {change[1]}: only a release PR "
                                        '(title "Release 0.N.M") moves it. Put back the version and say what the '
                                        'release should do on a "Version: minor|patch|none" line')
    match = VERSION_LINE.search(text)
    if match and re.fullmatch(r"(minor|patch|none)\b.*", match["answer"].strip(), re.I):
        return Result("release", True, f"the version stays; {match.group(0).strip()}")
    return Result("release", False, 'no "Version: minor|patch|none" line: minor when the PR adds an ability, patch when '
                                    "it fixes what the plugin builds or replies, none for tooling and documents")


def check_decisions(facts: DiffFacts) -> Result:
    problems = []
    if facts.old_log_entries:
        problems.append(f"{facts.old_log_entries} numbered entries added to {OLD_DECISIONS}, which takes no new ones: "
                        "write each decision to decisions/<issue>-p<part>.<n>.md instead")
    if facts.misnamed_decisions:
        problems.append(", ".join(facts.misnamed_decisions) + " don't fit decisions/<issue>-p<part>.<n>.md "
                        "(such as decisions/9-p3a.1.md)")
    if problems:
        return Result("decisions", False, "; ".join(problems))
    return Result("decisions", True, "no numbered entry added to DECISIONS.md; decision files well named")


def check_code_map(facts: DiffFacts) -> Result:
    problems = []
    if facts.unmapped:
        problems.append(f"{', '.join(facts.unmapped)}: no line in {CODE_MAP}, \"Code map\". Add one that says what the file does")
    if facts.still_mapped:
        problems.append(f"{', '.join(facts.still_mapped)}: gone, but still in {CODE_MAP}, \"Code map\"")
    if problems:
        return Result("code map", False, "; ".join(problems))
    return Result("code map", True, "it names each source file that was added, and none that went")


def mapped_files(cwd: Path | None, commit: str) -> tuple[set[str], set[str]]:
    """The crates' source folders that the code map has a table for at `commit`, and the files it names."""
    try:
        text = git(cwd, "show", f"{commit}:{CODE_MAP}")
    except GitError:
        return set(), set()
    marks = list(MAPPED_CRATE.finditer(text))
    files = set()
    for mark in marks:
        end = re.search(r"^#{2,3} ", text[mark.end():], re.M)
        table = text[mark.end():mark.end() + end.start()] if end else text[mark.end():]
        files.update(f"{mark[1]}/{name}" for name in MAPPED_FILE.findall(table))
    return {mark[1] for mark in marks}, files


def manifest_version(cwd: Path | None, commit: str) -> str | None:
    """The plugin's version in the manifest at `commit`, or None when there's no manifest or no version."""
    try:
        text = git(cwd, "show", f"{commit}:{MANIFEST}")
    except GitError:
        return None
    try:
        version = json.loads(text).get("version")
    except (ValueError, AttributeError):
        return None
    return str(version) if version is not None else None


def numstat(cwd: Path | None, *args: str) -> list[tuple[str, str, str, str]]:
    """(added, deleted, old path, new path) for each file of `git diff --numstat -z <args>`."""
    parts = git(cwd, "diff", "--numstat", "-z", *args).split("\0")
    entries = []
    i = 0
    while i < len(parts):
        if not parts[i]:
            i += 1
            continue
        added, deleted, path = parts[i].split("\t", 2)
        if path:
            entries.append((added, deleted, path, path))
            i += 1
        else:  # a rename: its old and new paths follow
            entries.append((added, deleted, parts[i + 1], parts[i + 2]))
            i += 3
    return entries


def test_module_start(cwd: Path | None, commit: str, path: str) -> int | None:
    """The 1-based line of the first #[cfg(test)] in the file as it was at `commit`."""
    for number, line in enumerate(git(cwd, "show", f"{commit}:{path}").splitlines(), start=1):
        if TEST_MODULE.match(line):
            return number
    return None


def removes_from(cwd: Path | None, old: str, new: str, path: str, start: int) -> bool:
    """Whether the diff changes or deletes a line of the old file at or after line `start`."""
    for hunk in HUNK.finditer(git(cwd, "diff", "-U0", "--no-renames", old, new, "--", path)):
        first, count = int(hunk[1]), int(hunk[2]) if hunk[2] is not None else 1
        if count > 0 and first + count - 1 >= start:
            return True
    return False


def diff_facts(base: str, head: str, cwd: Path | None = None) -> DiffFacts:
    fork = git(cwd, "merge-base", base, head).strip()
    facts = DiffFacts()
    # Size, with renames found, so a moved file counts only its edits.
    for added, deleted, old, new in numstat(cwd, "-M", fork, head):
        if added == "-":
            facts.binary.append(new)
            continue
        lines = int(added) + int(deleted)
        if any(rule.match(new) or rule.match(old) for rule in RELEASE_ONLY):
            facts.release_only.append(new)
        if any(rule.match(new) or rule.match(old) for rule in GENERATED):
            facts.generated += lines
        elif lines:
            facts.size += lines
            facts.files.append((new, lines))
    # Changed tests, file by file as the old commit had them.
    for added, deleted, path, _ in numstat(cwd, "--no-renames", fork, head):
        if added == "-":
            continue
        if path == HOLDS:
            changed = int(added) + int(deleted) > 0
        elif any(rule.match(path) for rule in TEST_FILES):
            changed = int(deleted) > 0
        elif RUST_SOURCE.match(path) and int(deleted) > 0:
            start = test_module_start(cwd, fork, path)
            changed = start is not None and removes_from(cwd, fork, head, path, start)
        else:
            changed = False
        if changed:
            facts.test_changes.append(path)
    # Decisions: numbered entries added to the old log, and the names of new files.
    log = git(cwd, "diff", "-U0", "--no-renames", fork, head, "--", OLD_DECISIONS)
    facts.old_log_entries = len(DECISION_ENTRY.findall(log))
    added = git(cwd, "diff", "--name-only", "--diff-filter=AR", "-M", fork, head, "--", "decisions/").split()
    facts.misnamed_decisions = [path for path in added if not DECISION_FILE.match(path)]
    crates, mapped = mapped_files(cwd, head)
    in_map = lambda path: path.endswith(".rs") and any(path.startswith(f"{crate}/") for crate in crates)
    for change, found in (("A", facts.unmapped), ("D", facts.still_mapped)):
        paths = git(cwd, "diff", "--name-only", "--no-renames", f"--diff-filter={change}", fork, head, "--", "crates/").split()
        found += [path for path in paths if in_map(path) and (path in mapped) == (change == "D")]
    old, new = manifest_version(cwd, fork), manifest_version(cwd, head)
    if old != new:
        facts.version_change = (old or "none", new or "none")
    return facts


def run_checks(body: str, base: str, head: str, cwd: Path | None = None, title: str = "") -> list[Result]:
    text = visible(body)
    facts = diff_facts(base, head, cwd)
    return [check_issue(text), check_sections(text), check_default(text),
            check_size(text, facts), check_tests(text, facts), check_release(title, text, facts),
            check_decisions(facts), check_code_map(facts)]


def summary_table(results: list[Result]) -> str:
    rows = ["| Check | Result | Detail |", "| --- | --- | --- |"]
    for result in results:
        detail = result.message.replace("|", "\\|")
        rows.append(f"| {result.name} | {'passed' if result.ok else '**failed**'} | {detail} |")
    return "\n".join(rows) + "\n"


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(errors="replace")
    parser = argparse.ArgumentParser(description="Check a pull request's description and diff (CONTRIBUTING.md).")
    parser.add_argument("--base", default="origin/master", help="the branch or commit the PR goes into (default origin/master)")
    parser.add_argument("--head", default="HEAD", help="the PR's head commit (default HEAD)")
    source = parser.add_mutually_exclusive_group(required=True)
    source.add_argument("--body", type=Path, help="a file holding the PR's description")
    source.add_argument("--body-env", metavar="NAME", help="an environment variable holding the PR's description")
    title = parser.add_mutually_exclusive_group()
    title.add_argument("--title", default="", help="the PR's title (a release PR's starts with \"Release\")")
    title.add_argument("--title-env", metavar="NAME", help="an environment variable holding the PR's title")
    parser.add_argument("--summary", type=Path, help="append a Markdown table of the results to this file")
    args = parser.parse_args()

    try:
        body = args.body.read_text(encoding="utf-8", errors="replace") if args.body else os.environ.get(args.body_env, "")
    except OSError as error:
        print(f"pr_check: can't read the description: {error}", file=sys.stderr)
        return 2
    try:
        title_text = os.environ.get(args.title_env, "") if args.title_env else args.title
        results = run_checks(body, args.base, args.head, title=title_text)
    except GitError as error:
        print(f"pr_check: {error}", file=sys.stderr)
        return 2

    failed = [result for result in results if not result.ok]
    print(f"PR checks: {len(results) - len(failed)} of {len(results)} passed")
    for result in results:
        print(f"  {'ok  ' if result.ok else 'FAIL'}  {result.name:<8}  {result.message}")
        if not result.ok and os.environ.get("GITHUB_ACTIONS") == "true":
            print(f"::error title=PR check: {result.name}::{result.message}")
    if args.summary:
        with args.summary.open("a", encoding="utf-8") as out:
            out.write(summary_table(results))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
