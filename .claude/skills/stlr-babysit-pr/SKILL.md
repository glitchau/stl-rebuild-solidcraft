---
name: stlr-babysit-pr
description: "Use after pushing a pull request in the STL Rebuild plugin's repository: the PR checks, review comments, conflicts, moving a stacked part onto master after the part below merges, and what to do once a maintainer merges it. Never merges."
---

# Watching a pull request until a maintainer merges it

Adapted from SolidCraft's `solidcraft-babysit-pr`, which adapts tstack's babysit-pr (https://github.com/t3dotgg/tstack, MIT; see [LICENSE-tstack](../LICENSE-tstack)).

## Before each push

- `./build.sh` passes on the commit you push. A change to what the plugin builds also has fresh golden numbers in Validation.
- Batch your fixes. Don't push for each small change, and don't push only to catch up with `master`.

## Waiting

- The PR checks (`.github/workflows/pr-checks.yml`) run within a minute of each push or description edit. A failure says which line of the description to fix, or that the PR is too big and needs splitting.
- The build (`.github/workflows/build.yml`) runs `./build.sh --no-cli` on GitHub's merge of the PR into `master`: the unit tests, clippy and the WASM component. When it fails and your own build passed, the PR and a newer `master` don't fit together: merge `origin/master` in and fix it on your branch.
- A maintainer reviews when they can, often hours or days later. Don't wait for the review in a loop.
  - In the Claude desktop app, bind the PR to the session, so the app wakes you on comments, check failures and conflicts.
  - Elsewhere, `gh pr checks <N> --watch` waits for the checks. Read the review when you next resume.
- While a part waits, work on the next part (stacked) or on another issue's part.

## Reading the review

- Read every unresolved comment against the current code: `gh pr view <N> --comments`, and the review threads in the Files tab. A push doesn't answer a comment.
- A maintainer's request comes first. Fix it, or show why not with a file and line, a test or a number. When a request is unclear, ask rather than guess.
- Reply in the thread in one or two lines, and name the commit that fixes it. Resolve the thread once the fix is pushed. The maintainer reopens it if the fix isn't enough.
- Keep the PR at its size. A request that would grow it past its part becomes a new part in the issue's plan. Say so in your reply.
- No status comments such as "still waiting" or "rebased". Comment only when you have something new to say.

## Conflicts

- On a conflict with `master`, merge `origin/master` in and resolve it. Or rebase your own branch and push with `--force-with-lease`. Never force-push a branch someone else works on.
- `golden/reports/` and `STATUS.md` change only in a release PR. If your branch still changes them from before that rule, take `master`'s files. Run the goldens again on the merged branch only when `master` brought a change that moves your numbers, and update the Validation section.
- Decisions never conflict: each is a file named by its part. A decision your branch still appends to DECISIONS.md from before that rule moves into its own file under `decisions/`.
- The plugin's version never conflicts: only a release PR changes it. If your branch still changes it from before that rule, take `master`'s version.
- After resolving, run `./build.sh` again before you push.

## When the part below merges

A stacked PR's base is the branch of the part below. When that part merges:
1. GitHub moves this PR's base to `master` once the lower branch is deleted. If it hasn't, run `gh pr edit <N> --base master`.
2. The lower part reached `master` as one squashed commit, so replay only this part's own commits: `git rebase --onto origin/master <the lower branch's last commit> <branch>`. `gh pr view <the lower PR> --json headRefOid` gives that commit after its branch is gone.
3. Run `./build.sh`, and push with `--force-with-lease`.
4. Check that the PR now shows only this part's diff.

## When it merges

- Tick the part in the issue's plan. The PR of the last part closes the issue by itself.
- Delete your merged branch: `git push origin --delete <branch>`, then its worktree (`git worktree remove`) and the local branch.
- Move the parts stacked on it onto `master` (above).
- Update the maintainer's status doc, if you keep one: it shows `master`.

## Never

- Merge, queue, auto-merge or approve a pull request (`gh pr merge` in any form). The maintainer merges.
- Push to `master`.
- Close someone else's PR, or a PR the maintainer has commented on, unless the maintainer asks.

## Done

The checks pass, every review comment is answered, the PR has no conflict, and it waits only for the maintainer. Say plainly that it is open and not merged.
