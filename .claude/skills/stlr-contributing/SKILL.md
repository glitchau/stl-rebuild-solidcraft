---
name: stlr-contributing
description: "Use before any change to the STL Rebuild plugin's repository (glitchau/stl-rebuild-solidcraft): how work flows from a large issue to small pull requests that only maintainers merge, the rules every issue and pull request follows, and which skill to read next."
---

# Contributing to STL Rebuild

Read [AGENTS.md](../../../AGENTS.md) and [DESIGN.md](../../../DESIGN.md) first. DESIGN.md holds the rules for the code. This skill holds the routine for issues and pull requests. It is adapted from SolidCraft's contributor skills ([README](../README.md)).

## How work flows

1. **An issue holds the work.** Every change starts from an issue: a milestone, a feature, a bug or a clean-up. Only a change too small to plan, such as a typo or a broken link, goes without one. An issue can be large. It carries the goal, the context and the plan, so the pull requests can stay small. Writing one: `.claude/skills/stlr-file-issue/SKILL.md`.
2. **The plan is a list of parts.** Each part is one pull request that does one thing. The issue lists the parts in the order they land, and links each part's PR.
3. **Each part is a small pull request with a detailed description.** Writing one: `.claude/skills/stlr-file-pr/SKILL.md`.
4. **A maintainer reviews and merges it.** Agents never merge. Between the push and the merge: `.claude/skills/stlr-babysit-pr/SKILL.md`.
5. **The last part closes the issue.** Its PR says `Fixes #N`. Every earlier part says `Part of #N`.

A whole issue taken part by part with nobody watching: `.claude/skills/stlr-full-stop/SKILL.md`. Someone else's PR, or one that `master` has moved past: `.claude/skills/stlr-old-pr/SKILL.md`.

## Who merges

- `master` is the main branch. It changes only through pull requests that a maintainer merges.
- The maintainers are the repository's owner and the people the owner gives write access.
- Agents never merge, queue, auto-merge or approve a pull request. They never push to `master`. This holds when the agent runs on a maintainer's GitHub account too: the maintainer merges in GitHub themselves.
- Agents never change the branch rules or the repository's settings.
- The maintainer squash-merges. The PR's title becomes the commit on `master`, and its description becomes the commit message. Both have to read well a year from now.
- `.claude/settings.json` denies `gh pr merge` and `git push origin master` to Claude Code in this repository. `master`'s branch rule refuses direct pushes and force pushes.

## What an agent does without asking

- Opens, edits and comments on issues and pull requests in this repository.
- Pushes its own branches, never `master`. After a rebase of its own branch it pushes with `--force-with-lease`.
- Replies to review comments and pushes the fixes.
- Decides as DESIGN.md §12 says: it works autonomously and logs each would-be question as a decision.

## Rules for every issue and pull request

- **Look at what is open first.** Run `gh issue list --state open` and `gh pr list --state open`, drafts included. Another session may already have the part: an open PR on a part is its claim. Never open a second PR for the same part.
- **One idea per pull request.** A PR delivers one part of one issue. About 300 changed lines of code and tests is the aim and 500 the limit, generated files aside. Split anything larger (`stlr-file-pr`).
- **Write for a reader who has seen nothing else.** Not your chat, not the issue, not the code. Use plain, literal English:
  - one idea per sentence, about 20 words at most;
  - active voice: "The builder picks the face", not "The face is picked";
  - one word for one thing, with no synonym partway through;
  - the noun again when "it" or "this" could be unclear;
  - no stacked nouns: "the check of the hole's depth", not "hole depth check".
- **DESIGN.md §2 holds in every PR.** No slices; every feature explains faces; alternatives are tested, not guessed; solids are compared both ways; designer conventions settle ties; the person is asked only when it is absolutely required; key sizes are named; the check is never loosened; SolidCraft's bugs are fixed in SolidCraft; the plugin's own tree is complete without an AI.
- **Never game a check.** Don't change a test's expected value, a gate's target, the tolerance, `golden/holds.json` or a PR description only so a check passes. Fix what the check found. If you can't, say what blocks you in the PR and wait.
- **Decisions go in the PR that makes them, one file each.** Write each one to `decisions/<issue>-p<part>.<n>.md` (`decisions/README.md`), cite it as "decision 9-p3a.1", and list it in the PR's Decisions section. The name is the part's own, so it never needs reserving or renumbering. DECISIONS.md keeps decisions 169 to 250 and takes no new entries.
- **The version moves only in a release PR.** Never change `version` in `stl-rebuild/plugin.json` in an ordinary PR: every open PR would conflict on it. Say what the next release does on a `Version:` line in the description: `minor` for a new ability, `patch` for a fix to what the plugin builds or replies, `none` for refactors, tooling and documents. A release PR, titled `Release 0.N.M`, bumps the version by the largest `Version:` line merged since the last release (`tools/release_plan.py` works it out; the procedure is `stlr-release`); `tools/pr_check.py` lets only a release PR change it.
- **STATUS.md and the golden reports describe `master`, and only a release PR changes them.** An ordinary PR runs the goldens it needs and gives the numbers in its Validation section (the gates by tier before → after, and each golden whose match changed), but never commits `golden/reports/` or `STATUS.md`: every open PR would conflict on them. The release PR (`CONTRIBUTING.md`, "Releases") runs everything on `master`'s head and commits both. The maintainer's status doc, if you keep one, follows the same rule: an open PR shows there as in review, with its link.
- **The user's STLs stay private.** Never commit, upload or attach them. Summaries of their results are fine, as in STATUS.md. Keep home folders and user names out of paths you quote.
- **SolidCraft's issues are named, not linked.** Write `SolidCraft #28744` as plain text. A link, or the form `tangency-labs/solidcraft#28744`, posts a "mentioned this" line on SolidCraft's issue, and SolidCraft's tracker never names this plugin. A bug in SolidCraft itself is reproduced and posted on SolidCraft's tracker with generic wording (DESIGN.md §2, rule 9).
- **Don't push only to catch up with `master`.** Bring the branch up to date when it conflicts, or when you push a real change anyway: merge `origin/master` in, or rebase your own branch.
- **Keep the tree clean.** Never commit `target/`, `dist/`, `out/`, `golden/out/`, STLs, logs or scratch files. Read `git status` and the whole diff before each commit.
- **Work in your own worktree.** Another session may be working in the main checkout. Make one with `git worktree add ../stlr-<branch> -b <branch> origin/master`. Never switch branches, stash or reset in a checkout someone else uses.
- **One build or golden run at a time on one machine** (DESIGN.md §12). Look for a running `cargo`, `solidcraft-cli` or `golden/run.py` before you start one.

## Labels

| Label | Means |
|---|---|
| `bug`, `enhancement`, `documentation` | The kind of issue |
| `in progress` | Someone works on it. Its open PRs are the claim. |
| `needs decision` | It waits for a maintainer's choice. The last comment asks the question, with the options and a recommendation. |
| `blocked by SolidCraft` | It waits for a SolidCraft release that fixes a bug. The issue names the SolidCraft issue in plain text. |

## Skills

| Skill | Read it when |
|---|---|
| `.claude/skills/stlr-file-issue/SKILL.md` | starting work that has no issue, or changing an issue's plan |
| `.claude/skills/stlr-file-pr/SKILL.md` | opening or updating a pull request |
| `.claude/skills/stlr-babysit-pr/SKILL.md` | after each push, until a maintainer merges the PR |
| `.claude/skills/stlr-full-stop/SKILL.md` | taking an issue, or one part, all the way to ready PRs with nobody watching |
| `.claude/skills/stlr-old-pr/SKILL.md` | continuing someone else's PR, or one that `master` has moved past |
| `agent/skills/stl-rebuild/SKILL.md` | using the plugin to rebuild an STL, not changing its code |
