---
name: stlr-file-pr
description: "Use when opening or updating a pull request in the STL Rebuild plugin's repository: one small part of an issue, its title, its detailed description, the lines the PR checks read, the size budget, and parts stacked on parts that are not merged yet."
---

# Filing a pull request

Adapted from SolidCraft's `solidcraft-file-pr`, which adapts tstack's file-pr (https://github.com/t3dotgg/tstack, MIT; see [LICENSE-tstack](../LICENSE-tstack)). The routine around it: `.claude/skills/stlr-contributing/SKILL.md`.

A pull request here is one part of one issue. It is small, and its description is detailed.

## Before you open it

- Check the issue's plan: no PR is on the part's line, and no open PR names the part.
- Read the whole diff against its base (`git diff origin/master...HEAD`, or against the part below for a stacked part):
  - it does one thing;
  - no `target/`, `dist/`, `out/`, `golden/out/`, STLs, logs or scratch files;
  - no reformatting of lines it doesn't change (never run `cargo fmt`).
- Check the size. Aim for about 300 changed lines of code and tests. 500 is the limit. `Cargo.lock` doesn't count. `golden/reports/` is never in an ordinary PR: only a release PR commits it. Over 500, split the part and update the issue's plan. Only when it truly can't be split, say why on a `Large because:` line.
- `./build.sh` passed on this commit.
- `python -I tools/pr_check.py --body <body file> --title "<title>"` passes. It runs the same checks as GitHub, against `origin/master` (`--base <branch>` for a stacked part).

## Branches

- Name a branch `<issue>-p<part>-<words>`, such as `41-p2-axis-finder`.
- Start it from the latest `origin/master`, in its own worktree (`stlr-contributing`).
- A part that needs an unmerged part starts from that part's branch. Its PR's base is that branch, so GitHub shows only this part's diff. This is a stacked PR.
- Keep at most three parts waiting in one stack. Beyond that, work on a part that needs none of them, or stop and report.

## The title

The title becomes the commit on `master`. Write `Area: what the plugin now does, in plain words`.
- **Area:** what a reader recognises, not a crate or a file. For example: Recognition, Revolve, Holes, Patterns, Shell, Blends, Assembly, Builder, Check, Tester, Goldens, User board, Entries, Docs, Tooling, Repository.
- **Behaviour, not mechanism,** in the present tense. For a fix, say what now works.
- No issue number, no "part 2", no `feat:` or `fix:`, no emoji and no "WIP". Under about 90 characters, with the important words first.

Examples:
- Good: `Revolve: a turned body broken by ribs is read as one revolve of its whole outline`
- Good: `Tester: holes in a pattern are tested at every copy`
- Bad: `T3 part 2`. It says nothing on its own.
- Bad: `Fix assemble bug`. Which bug, and what works now?
- Bad: `Refactor evaluate.rs`. Better: `Tester: each feature kind's point test moves to its own module, with no change in results`

## The description

The description is detailed. A reviewer should understand the change before opening the diff, and the squash commit keeps the description on `master`. Write it in plain English (`stlr-contributing`). Fill in `.github/pull_request_template.md`:

- **The first line:** `Part of #N (part k of n: <the part's name in the issue>)`. On the issue's last part: `Fixes #N`. A change too small for an issue, such as a typo, says `No issue: <why>` instead.
- **What this is:** two or three sentences for a reader who has seen nothing else. Say what the plugin does differently after this PR, and who notices.
- **Change:** walk the reviewer through the diff in the order to read it. For each piece, say:
  - what it does;
  - why it is built this way;
  - the alternative you didn't take, and why.

  Name files and functions where that helps the reader find them. Don't list them for their own sake.
- **Validation:** what you ran on this head, and what came out:
  - `./build.sh` (the tests, clippy, the WASM build, `plugin check` and the plugin's tests);
  - the new tests, and for a bug, a test that failed before the fix;
  - for a change to what the plugin builds: the gates by tier, before → after, and each golden whose match changed, by name;
  - the offline score (`golden/offline_score.py`) when the tester or the assembly changed;
  - for a refactor: the evidence that nothing changed, such as identical golden results;
  - the user board when the part aims at the user's STLs, or ends a milestone, as summaries only;
  - what you didn't run, and why.
- **Decisions:** each new file in `decisions/`, by name with one line, or "None". Put first the choice the maintainer is most likely to overturn.
- **Next:** what the next part of the issue does, or "Last part".
- **`Changes a default: no`**, or `Changes a default: yes — <what>`. A default is a value an entry's user meets without choosing it: the tolerance, `legacy_routes`, the fuel or an option's value.
- **`Version: minor`**, `patch` or `none`: what the next release does with the plugin's version. The PR itself never changes `version` in `stl-rebuild/plugin.json`; only a release PR, titled `Release 0.N.M`, does. A changed result is not a changed default.
- **`Test change: <reason>`**, when the diff changes or deletes a line of an existing test, a plugin test case in `stl-rebuild/tests/`, a gate's target or `golden/holds.json`. Say why the old line was wrong, or which SolidCraft issue a new hold waits for. New tests need no line.
- **`Large because: <reason>`**, only when the PR is over the limit and can't be split.

## Pictures

Numbers are the main evidence. Add a picture when it shows the change better, such as a golden's tree or solid before and after (`solidcraft-cli snapshot`, or the MCP `screenshot` tool). Use only goldens or STLs you may share, never the user's. Attach pictures to the PR rather than commit them.

## Opening it

1. Push the branch: `git push -u origin <branch>`.
2. `gh pr create --base master --head <branch> --title "<title>" --body-file <file>`. For a stacked part, the base is the part below's branch.
3. Open it ready for review once the gate in `stlr-full-stop` passes. Open it as a draft only to claim a part you have started; mark it ready with `gh pr ready <N>` later.
4. Put the PR's link on the part's line in the issue.
5. Then follow `.claude/skills/stlr-babysit-pr/SKILL.md`.

## Updating it

- After each push, keep the description true for the new head. Update Validation when the numbers moved.
- Fixes for review comments go in new commits on the same branch. The merge squashes them.
- Name every issue and PR with a few words and its full link in reports and comments.
