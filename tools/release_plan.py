#!/usr/bin/env python3
"""What the next release holds: python -I tools/release_plan.py [--base origin/master] [--since REV] [--markdown]

Lists the pull requests squash-merged into `--base` since the last release, each with the answer on
its "Version:" line, and the version the release PR sets in stl-rebuild/plugin.json: the largest
answer wins, minor over patch over none (CONTRIBUTING.md, "Releases").

The last release is the last commit on `--base` that changed the plugin's version (a release PR is
the only one that does, issue #54); `--since REV` starts after another commit. A squash commit's
message is its pull request's description, so the "Version:" line is read from `master`'s history and
nothing is asked of GitHub. A commit with no line, or an answer that isn't minor, patch or none, is
listed as unknown: the release author reads that PR and decides.

Exit status: 0 with a plan, 1 when nothing has merged since the last release.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from collections.abc import Iterable
from dataclasses import dataclass
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MANIFEST = "stl-rebuild/plugin.json"
# A squash merge's subject ends with its pull request's number.
PR_SUBJECT = re.compile(r"^(?P<title>.*?)\s*\(#(?P<number>\d+)\)\s*$")
# The same line tools/pr_check.py asks of every pull request.
VERSION_LINE = re.compile(r"^[ \t]*version:[ \t]*(?P<answer>\S.*)$", re.I | re.M)
RANK = {"none": 0, "patch": 1, "minor": 2}
SEPARATOR = "\x1e"


@dataclass
class Merged:
    commit: str
    number: int | None
    title: str
    answer: str  # minor, patch, none or unknown


def git(*args: str) -> str:
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout


def answer_of(message: str) -> str:
    """The "Version:" answer in a commit message: minor, patch, none, or unknown."""
    match = VERSION_LINE.search(message)
    if not match:
        return "unknown"
    word = match.group("answer").strip().split()[0].lower().strip(".,;:`*")
    return word if word in RANK else "unknown"


def parse_log(log: str) -> list[Merged]:
    """Commits from `git log --format=%H%n%B<SEPARATOR>`, oldest first."""
    merged = []
    for entry in log.split(SEPARATOR):
        entry = entry.strip("\n")
        if not entry:
            continue
        commit, _, message = entry.partition("\n")
        subject = message.split("\n", 1)[0]
        match = PR_SUBJECT.match(subject)
        number = int(match.group("number")) if match else None
        title = match.group("title") if match else subject
        merged.append(Merged(commit[:7], number, title, answer_of(message)))
    merged.reverse()
    return merged


def bump(version: str, merged: list[Merged]) -> tuple[str, str]:
    """The next version and the answer that decided it. Unknown answers don't count: the author decides them."""
    known = [m.answer for m in merged if m.answer in RANK]
    largest = max(known, key=RANK.__getitem__, default="none")
    major, minor, patch = (int(p) for p in version.split("."))
    if largest == "minor":
        return f"{major}.{minor + 1}.0", largest
    if largest == "patch":
        return f"{major}.{minor}.{patch + 1}", largest
    return version, largest


def plugin_version(manifest: str) -> str | None:
    """The plugin's own version in a manifest's text; the forms in it have a "version" of their own."""
    try:
        return json.loads(manifest).get("version")
    except json.JSONDecodeError:
        return None


def last_change(versions: Iterable[tuple[str, str | None]]) -> str:
    """The commit that brought in the newest version, of (commit, version) pairs, newest first."""
    newest = found = None
    for commit, version in versions:
        if found is not None and version != newest:
            break
        newest, found = version, commit
    return found or ""


def last_release(base: str) -> str:
    """The last commit on `base` that changed the plugin's version."""
    commits = git("log", "--format=%H", "-G", '"version"', base, "--", MANIFEST).split()
    return last_change((c, plugin_version(git("show", f"{c}:{MANIFEST}"))) for c in commits)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--base", default="origin/master")
    parser.add_argument("--since", help="start after this commit instead of the last version change")
    parser.add_argument("--markdown", action="store_true", help="print the list as the release PR's bullet list")
    args = parser.parse_args(argv)

    since = args.since or last_release(args.base)
    merged = parse_log(git("log", f"--format=%H%n%B{SEPARATOR}", f"{since}..{args.base}"))
    version = json.loads(git("show", f"{args.base}:{MANIFEST}"))["version"]
    if not merged:
        print(f"Nothing merged into {args.base} since {since[:7]}: no release to make.")
        return 1
    after, largest = bump(version, merged)
    if args.markdown:
        for m in merged:
            ref = f"#{m.number}" if m.number else m.commit
            print(f"- {ref} {m.title} (Version: {m.answer})")
    else:
        print(f"Merged into {args.base} since {since[:7]} (the last version change):")
        for m in merged:
            ref = f"#{m.number}" if m.number else m.commit
            print(f"  {m.answer:8} {ref:6} {m.title}")
    unknown = [m for m in merged if m.answer == "unknown"]
    print(f"\nVersion: {version} -> {after} (largest answer: {largest})" + ("" if after != version else ": no version change"))
    if unknown:
        print(f"{len(unknown)} with no Version: line: read each and decide before you bump.")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
