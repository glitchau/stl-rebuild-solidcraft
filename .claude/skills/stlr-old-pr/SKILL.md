---
name: stlr-old-pr
description: "Use when continuing a pull request or branch in the STL Rebuild plugin's repository that someone else started (another session or another contributor), or when bringing an old one up to date with master: read all of it, keep the credit, and decide whether to keep it, rework it or close it."
---

# Continuing or updating an old pull request

Adapted from SolidCraft's `solidcraft-takeover` and `solidcraft-modernize`, which adapt tstack's skills of the same names (https://github.com/t3dotgg/tstack, MIT; see [LICENSE-tstack](../LICENSE-tstack)).

You take on the goal, not the code. Don't defend an implementation because someone already wrote it.

## May you take it?

- **A PR from another session on the same account:** yes, once that session has stopped working on it. Check the branch's last push, the PR's last comment, and `git worktree list` for a worktree that has the branch checked out. If a session may still be working on it, ask the maintainer.
- **Another contributor's PR:** comment on it first, and wait a day for an answer. If they want to finish it, let them.
- **A PR on hold:** a maintainer's comment or a `needs decision` label keeps it as it is.

## Read all of it

Read the description, every comment and review thread, the issue and its plan, the commits and the full diff. Find the live head with `gh pr view <N> --json headRefOid`. A summary of the work is a lead, not proof: check it against the code.

## What changed on master

Read what landed on `master` since the branch started, and the decisions logged since.
- Is the part already done on `master`, or made pointless by a later decision?
- Did the code it changes move, or go?
- Would it bring back something DESIGN.md retired: slices, an extended legacy route, a SolidCraft workaround?

## Choose before you push

- **KEEP:** it is still useful and the right shape. Merge `origin/master` in, or rebase. Resolve each conflict by the PR's intent and `master`'s newer rules. Run `./build.sh` and the PR checks again, update Validation, and push.
- **REWORK:** the goal is right but the shape is wrong now. Describe the smallest rewrite as a new part in the issue's plan. Do it only if you were asked to, or the part is yours.
- **CLOSE:** it is superseded, obsolete or wrong. Name the evidence: the commit or PR on `master`, or the decision. Close only your own account's PRs. Leave other people's to a maintainer.

## Keep the credit

- **Your own account's branch:** continue on it. After a rebase, push with `--force-with-lease=<branch>:<the head you saw>`.
- **Someone else's branch:** never force-push it.
  - Start a new branch from `origin/master` and cherry-pick their commits, so they stay the author.
  - Put your own changes in separate commits, each with `Co-authored-by: <Name> <id+login@users.noreply.github.com>`. Take the id from `gh api users/<login> --jq .id`, never a guessed address.
  - Open the new PR with `.claude/skills/stlr-file-pr/SKILL.md`, and write "This continues @login's work in <full link>." in its description.
  - Comment on the old PR with the new PR's link: "Thanks for starting this. I continued it in <link>, with your commits kept."

## Report

Lead with KEEP, REWORK or CLOSE, and why. Then say what changed on `master`, the conflicts you found or none, the checks and their results, and both PRs' titles and full links. Keep the facts apart from your judgement.
