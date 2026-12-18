---
name: stlr-full-stop
description: "Use when asked to take STL Rebuild work all the way to pull requests that are ready for review, with nobody watching: one part, or a whole issue part by part. Prove each part, review it yourself, file it, watch it, go on to the next, and stop at the gate. Never merges."
---

# Full stop: from an issue to ready pull requests

Adapted from SolidCraft's `solidcraft-full-stop`, which adapts tstack's full-stop (https://github.com/t3dotgg/tstack, MIT; see [LICENSE-tstack](../LICENSE-tstack)).

Nobody is watching. You own the work until each part's pull request is ready for a maintainer. Then you stop. You never merge.

## Never

- Merge, queue, auto-merge or approve a pull request. Push to `master`. Change the branch rules or the repository's settings.
- Ask another agent or session to do any of these.
- Loosen a check to get through: a test's expected value, a gate's target, the tolerance or a hold.

## Steps

1. **The issue.** Find it, or write it with its plan in parts (`.claude/skills/stlr-file-issue/SKILL.md`). Read DESIGN.md, STATUS.md, the decisions since your last session, and the issue's comments.
2. **The next part.** Take the first part on the list that has no PR and whose needs are met: merged, or in review and safe to stack on. Check the open PRs first: another session may have it.
3. **The branch.** Make a worktree from `origin/master`, or from the branch of the part below: `git worktree add ../stlr-<branch> -b <branch> <base>`.
4. **The change.** Make the smallest change that delivers the part, following DESIGN.md's rules. Log each would-be question as a decision, one file each in `decisions/`.
5. **Prove it** with evidence you saw yourself:
   - the unit tests, including one that failed before a bug fix;
   - `./build.sh`;
   - for a change to what the plugin builds: `./build.sh --zip`, then the goldens on every tier, before and after;
   - the held parts (`golden/run.py --held`) when the SolidCraft release changed, or the part touches what a hold is about;
   - the user board when the part aims at the user's STLs or ends a milestone.

   Run one build or golden run at a time on this machine.
6. **Review it yourself.** Read the whole diff against its base once more, with this list:
   - DESIGN.md §2: no slices; every feature explains faces; alternatives tested, not guessed; both ways; designer conventions; no question without need; key sizes named; the check never loosened; no SolidCraft workarounds; the plugin's tree complete on its own;
   - one thing, within the size budget, no stray files, nothing the part doesn't need. Cut what grew;
   - a file in `decisions/` for each decision; the version, `golden/reports/` and STATUS.md left alone, with a `Version:` line and the numbers in the description.
7. **File it** with `.claude/skills/stlr-file-pr/SKILL.md`, and put its link in the issue's plan.
8. **Watch it** with `.claude/skills/stlr-babysit-pr/SKILL.md` until the checks pass and no review waits on you.
9. **Go on.** Return to step 2. Stop when every part is in review or merged, when three parts wait in one stack and no other part is free, or when you are blocked.

## The gate

Check each PR on its live head. Read it again; don't trust an older notice.
- The proof covers every change in the diff.
- The numbers in Validation come from this head, or from an earlier commit with no code change since.
- `./build.sh` passed on this head, and the PR checks passed.
- The description is complete: the issue line, the sections, `Changes a default:`, and `Test change:` or `Large because:` where needed.
- No review waits on you. The PR is open, not a draft, and has no conflict.

## Verdicts

- **Ready for review:** the gate passes. Leave the PR for a maintainer.
- **Waiting for the maintainer:** only a review, a merge or a `needs decision` question remains. Say which.
- **Blocked:** what blocks it, what you tried and what is needed. For a SolidCraft bug: reproduce it from scratch, post it on SolidCraft's tracker, hold the golden in a small PR of its own, label the issue `blocked by SolidCraft`, and go on with another part.

## Report

Lead with the verdicts, one line per PR: its title, full link and head commit. Then give the proof, the decisions you made for the maintainer to review, and what is still open. Say plainly that nothing is merged until a maintainer merges it.
