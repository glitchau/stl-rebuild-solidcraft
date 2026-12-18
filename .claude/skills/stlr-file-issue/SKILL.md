---
name: stlr-file-issue
description: "Use when opening or updating an issue in the STL Rebuild plugin's repository: one large issue per milestone, feature or bug, with its plan broken into parts that are each one small pull request. Also when a plan changes partway, or a bug turns out to be SolidCraft's."
---

# Filing an issue

An issue can be large. It holds what a reader needs to understand the work: the goal, the context, how success is measured, and the plan. The pull requests that deliver it stay small because the issue carries the context. The routine around it: `.claude/skills/stlr-contributing/SKILL.md`.

## Before you open one

- Search open and closed issues and PRs first: `gh issue list --state all --search "<words>"` and `gh pr list --state all --search "<words>"`. Comment on an existing issue rather than open a second one.
- One issue per goal: a milestone in DESIGN.md §8, a feature, a bug or a clean-up. Don't bundle two goals because they touch the same code.
- A bug in SolidCraft itself goes on SolidCraft's tracker, with generic wording that never names this plugin (DESIGN.md §2, rule 9). Here, open the issue that tracks what it holds back, such as goldens on hold, and label it `blocked by SolidCraft`.

## The title

`Area: the outcome in plain words`, as for a pull request (`stlr-file-pr`). A milestone keeps its name from DESIGN.md §8:
- `T4: search, verification and clean-up`
- `Revolve: turned bodies broken by ribs or ports keep one revolve`
- `Goldens: the end cap's counterbore is read as a plain hole` (a bug)

## The body of a work item

Use these headings, the same as `.github/ISSUE_TEMPLATE/work.yml`:

```markdown
### Goal
What the plugin does once this is done, in two or three sentences for a reader new to the project.

### Background
Why now: what fails today, with numbers (the goldens by tier, the user board as summaries), and the decisions and DESIGN.md sections it rests on.

### Done when
Checks a reviewer can run: gates and their targets, named goldens, `./build.sh`, the user board.

### Parts
- [ ] **Part 1: <what it delivers>.** <The change, and how it is checked.>
- [ ] **Part 2: <what it delivers>.** <…> Needs part 1.

### Out of scope
### Risks and open questions
```

## Breaking the work into parts

The plan is where a large issue becomes small pull requests. Each part:
- does one thing a reviewer can hold in their head: one recogniser, one assembly rule, one runner change, one refactor;
- fits the budget of a pull request: about 300 changed lines of code and tests, and 500 at most, generated files aside;
- leaves `master` working: `./build.sh` passes, and no golden moves that the part does not mean to move;
- says which parts it needs.

Ways to cut work in this codebase:
- **A refactor goes first, on its own.** Moving or renaming code changes no output, and identical golden results prove it.
- **The analysis comes before the wiring.** A recogniser or tester change in `stlr-core`, with its unit tests and offline score, is one part. Using it in `assemble` or the plugin is the next part.
- **Tooling stays apart.** A change to the golden runner, its reports or a script doesn't ride with a recognition change.
- **One feature kind at a time.** Holes, then patterns, then shells: three parts, not one.
- **A SolidCraft bug gets its own part.** Posting it upstream and putting its goldens on hold is a small PR of its own (`golden/holds.json` and a `Test change:` line).
- **The last part ends the issue.** It runs the goldens on every tier, the held parts and the user board, and gives the numbers in its description. The next release PR carries them into STATUS.md.
- **A finding partway through becomes a new part.** Add it to the list and say why in one comment. It doesn't grow the PR you are on.

**An example from this repository's history.** "T3, part 1" (commit dd2acd9) landed as one commit with about 260 changed lines and four ideas. As parts it would have been four pull requests:
1. `Tester: a Program's solid is measured against the STL both ways, offline` (`evaluate::score` and the `tree` example's fit, with unit tests).
2. `Goldens: offline_score.py reports each golden's offline fit` (tooling).
3. `Tester: the STL's volume points are classified a column at a time` (the same scores, 7 times faster on arch-rack).
4. `Assembly: the best of the first four starting bases is kept` (the output changes: the goldens before and after, plugin 0.15.0, decision 224). Needs parts 1 and 3.

## Keeping the issue current

- When a part's PR opens, put its link on the part's line. Tick the line when the PR merges.
- When a part splits or a new part appears, edit the list and say why in one comment.
- Comment only with news: a merged part that moved a number, a blocker, or a question for the maintainer. No "still working" comments.
- Labels:
  - `in progress` while any part has an open PR;
  - `needs decision` when only the maintainer can choose. DESIGN.md §2, rule 6 keeps these rare. Ask in one comment, with the options and your recommendation, and go on with a part the answer doesn't change.
  - `blocked by SolidCraft` while it waits for a SolidCraft release.
- The issue closes when the PR of its last part merges, through `Fixes #N`. Close it by hand only when the work is dropped, and say why.

## Bugs

Use the headings of `.github/ISSUE_TEMPLATE/bug.yml`:
- **What happened:** what you expected and what the plugin did instead, with the reply's numbers (deviation both ways, features made, gaps).
- **The part:** a golden's name, or an STL you made and may share. Never attach the user's STLs: describe the part instead ("one of the user's turned parts, a 60 mm bayonet tube").
- **How it was run:** the entry or command, the tolerance and the options.
- **Versions:** the plugin's and SolidCraft's, and the operating system.

Then say whose bug it is. Bad input or a wrong reading is the plugin's bug: fix it here. A valid, documented command that SolidCraft refuses or builds wrongly is SolidCraft's bug: reproduce it from scratch, post it on SolidCraft's tracker, and hold the golden here.

## Posting

1. Write the body to a file in your scratch folder, not inline in the command.
2. Read it once more as a reader who knows only this issue: are the goal and the first part clear?
3. Name SolidCraft issues as plain text (`SolidCraft #28744`), never as links.
4. `gh issue create --title "<title>" --body-file <file> --label enhancement` (or `bug`, or `documentation`).
5. Give the issue's title and full link in your report.
