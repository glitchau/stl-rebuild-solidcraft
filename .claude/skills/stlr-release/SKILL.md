---
name: stlr-release
description: "Use when the maintainer asks for a release of the STL Rebuild plugin, or to make the version, golden reports and STATUS.md current: the release issue, the version bump from the merged PRs' Version: lines, the full run on master's head, STATUS.md, the user guide and README brought up to date, and the Release 0.N.M pull request. Never merges."
---

# Making a release

A release gathers the pull requests merged into `master` since the last one. It is the only pull request that changes `version` in `stl-rebuild/plugin.json`, `golden/reports/` and `STATUS.md` (issue #54), so the other open pull requests never conflict on them. It changes no code. People read the short form in CONTRIBUTING.md, "Releases"; this is the whole procedure.

The maintainer asks for a release when they want `master`'s numbers current: after a run of merges, at the end of a milestone, or before sharing the plugin. Don't start one unasked.

## 1. Before you start

- **Is there anything to release?** `python -I tools/release_plan.py` lists the pull requests merged since the last version change, each with its `Version:` answer, and prints the next version. It exits 1 when nothing has merged.
- **Read every `unknown`.** A PR with no `Version:` line (from before #54, or merged with an edited message): read its description and decide minor (a new ability), patch (a fix to what the plugin builds or replies) or none (tooling, documents, refactors). Say what you decided in the release PR.
- **The newest SolidCraft.** `gh release list --repo tangency-labs/solidcraft`. If a release is newer than the CLI `build.sh` uses, switching is its own issue and PR first (decision 214); a release measures what `master` uses, it doesn't switch. The PR that switches the CLI also moves `min_host_version` in `stl-rebuild/plugin.json` and `min_app_version` in `solidcraft-workshop.json`: the floor is the version the goldens ran on (decision 445-p1.1).
- **Nothing else heavy runs.** The release run takes the machine for about 40 minutes, and longer by one more run of every tier for each of the four kinds in step 3 of the run. Wrap it in the shared lock if the machine has one (one build or golden run at a time, AGENTS.md).

## 2. The release issue

Open an issue titled `Release 0.N.M` (the version `release_plan.py` printed):
- **Goal:** the version, the golden reports and STATUS.md describe `master`'s head.
- **Background:** the pull requests since the last release, from `python -I tools/release_plan.py --markdown`, and the SolidCraft CLI in use.
- **Done when:** the version is 0.N.M; `golden/reports/` and STATUS.md come from a run of every tier, the goldens as they arrive, the held parts, the offline score, the tester check and the user board on `master`'s head.
- **Parts:** the release PR. A problem the run finds becomes a part before it (see 5).

Label it `in progress` once its PR is open.

## 3. The branch and the bump

```sh
git fetch origin
git worktree add ../stlr-<issue>-release -b <issue>-p1-release-0-N-M origin/master   # or reuse a merged worktree
cd ../stlr-<issue>-release && git submodule update --init
```

Change `"version"` in `stl-rebuild/plugin.json`, and the same number in `solidcraft-workshop.json`: its `version` and the zip's name. In `WORKSHOP.md`, "How well it works" gets the new version's numbers. Nothing else is edited by hand except the documents of step 6.

## 4. The run, on this head

Each step one at a time, `--jobs 14` on a 16-core machine (fewer elsewhere). In order:

1. `./build.sh --zip`: the tests, clippy, the WASM build, `plugin check`, the plugin's test cases, and `dist/stl-rebuild-0.N.M.zip`, which the runners install.
2. `cargo build --release -p stlr-core --example compare` (every golden fails without it), then `python -I golden/run.py --jobs 14`: every tier. It writes `golden/reports/REPORT.md` and `results.json`, and compares with `origin/master`'s committed results.
3. The goldens as they arrive (#432 to #434, #446): `for k in moved turned rounded missing; do python -I golden/run.py --arrives $k --jobs 14; done`, then `python -I golden/run.py --report`, which adds the section "As they arrive" to REPORT.md. It counts only results of the zip that step 2 ran, so don't build again in between. Then `python -I golden/faults.py --jobs 14`, which exits 1 when a fault isn't mended or refused.
4. `python -I golden/run.py --held --jobs 5`: the parts in `golden/holds.json`. A held part that now passes comes off hold in a PR of its own, never in the release.
5. `cargo build --release -p stlr-core --example tree --example tester`, then `python -I golden/offline_score.py --jobs 14`: `golden/reports/offline.json`. With the same example, `python -I golden/copies.py --jobs 14`: how many designs stay the same in five positions and at 0.01 mm.
6. `python -I golden/tester_check.py --jobs 14`: `golden/reports/tester.json`.
7. The user board: `python -I tools/user_runs.py <the maintainer's STLs> --csv ../stlr-user-runs/runs-release-0NM.csv --label "release 0.N.M" --jobs 14`. The STLs and the CSV stay outside the repository; only summaries go into STATUS.md and the PR.

Compare each with the last release's numbers (STATUS.md on `master`, and the previous board CSV).

## 5. When the run finds a problem

The release PR never fixes anything: it changes no code.

- **`master` doesn't build** (two PRs that each built alone meet badly): open a small fix PR as part of the release issue, stack the release branch on it, and say so on both.
- **A golden or board result got worse:** find the PR that moved it (its Validation section, or a run of the commit before it). Report it in the release PR's Validation with the PR's number, and open an issue for the fix unless one is open. Go on with the release: it records `master` as it is.
- **A golden is lost as it arrives,** and wasn't in the last release's "As they arrive": that is a regression, as a golden that got worse is. One that the last release lost too is listed, and stays with its issue (#432 to #434).
- **A SolidCraft bug:** reproduce it from scratch, post it on SolidCraft's tracker with generic wording, and hold the golden in a PR of its own (DESIGN.md §2, rule 9).

## 6. The documents

### STATUS.md

Update it from the run, and nothing else:
- the summary's first lines: the version, the date, the SolidCraft CLI;
- the milestone table, where a merged PR finished or started one;
- the gates table: a column for 0.N.M (all tiers, the part count) beside the last release's;
- the tier table, from REPORT.md;
- a table "As they arrive", from REPORT.md's section: for each change (moved, turned, rounded to 0.01 mm, one triangle missing), the parts run, the shape matches and the parts that pass every gate, plain → changed, beside the last release's. Under it, the parts lost by name, and one line from `copies.py`: how many designs stay the same, for each kind of copy;
- the user board: each STL's kept tree, how far off, and its change since the last release, as summaries;
- holds and the upstream SolidCraft issues still open.

If the maintainer keeps a status document elsewhere, update it from STATUS.md once the release merges.

### The index of decisions

`python -I tools/decision_index.py --write` lists the decisions merged since the last release in `decisions/INDEX.md` too. Look through the new lines: one under a wrong subject needs better words in the script, in a pull request of its own.

### The user guide and the README

**Every release brings `docs/guide.md` and `README.md` up to date.** People who install the release read them, so both describe the plugin as it is in 0.N.M.

1. **List what a user meets differently.** Go through the merged pull requests of step 1 for changed commands, form fields, defaults, messages, limits and install questions, and for a new SolidCraft version.
2. **Follow the guide from start to end** in SolidCraft, with this release's zip on a clean profile. Correct each step, table row and message that no longer matches.
3. **Take a picture again when it no longer matches** what SolidCraft shows. The pictures are in `docs/guide/`. Show goldens or the repository's test parts only, never the maintainer's STLs, and no user name in a path.
4. **Bring the version notes up to date.** What the guide calls new after 0.A.B is in 0.N.M now. Drop a note about a version too old to matter.
5. **Check the README** for the same changes: "Using it", its table of commands, "Why it asks for a folder" and "Known limits".
6. **Say in the release PR what changed in each,** or "checked, nothing to change". A release without that line isn't ready.

## 7. The comparison with the release before

Every release that goes on the Workshop has one: people who have the plugin decide by it whether to update. Write it once, as a section `## Compared with 0.A.B`. 0.A.B is the release the Workshop lists now, which may not be the last version bump on `master`. It goes into:
- the release pull request's description, under Validation;
- the notes of the GitHub release, after "New in 0.N.M". The Workshop lists the plugin from that release.

| | 0.A.B | 0.N.M |
| --- | --- | --- |
| Goldens that match, of how many | | |
| Named sizes recovered (G5), over all and in the lowest tier | | |
| Sizes that hold when changed (G7) | | |
| The maintainer's STLs: complete, of how many | | |
| The maintainer's STLs: time together | | |
| Commands and limits it asks the user to approve | | |
| SolidCraft it needs | | |

Under the table, in plain words: what it can do now that it couldn't, **what got worse or slower**, and whether SolidCraft asks people to approve it again.

- **Measure both alike.** The same parts, the same SolidCraft CLI and the same machine under the same load. Where the CLI, the goldens or a gate changed since 0.A.B, run 0.A.B's zip (from its GitHub release) again beside the new one: `STLR_ZIP=<zip> python -I tools/user_runs.py …` for the STLs. A number that can't be measured alike is left out, with the reason.
- **Every number comes from a run of that zip.** Check which zip a run used before you copy its numbers.
- **The maintainer's STLs stay private:** counts and shares only, no names or pictures in the notes.
- **No comparison, no release.** Show it to the maintainer when you ask whether to create the GitHub release.

## 8. The pull request

Title `Release 0.N.M`. `tools/pr_check.py` accepts a version change only under that title. The description:

```markdown
Fixes #<release issue>

## What this is
The release of the pull requests merged since <last release or commit>: <count>.
<release_plan.py --markdown list, and any unknown you decided, with why>

## Change
- `stl-rebuild/plugin.json`: 0.A.B → 0.N.M (the largest answer: minor | patch).
- `golden/reports/`: the run on this head (<SolidCraft CLI>).
- STATUS.md: from that run.
- `docs/guide.md`, its pictures and `README.md`: <what changed in each, or "checked, nothing to change">.

## Validation
- `./build.sh --zip`: … plugin test cases pass.
- Goldens, by tier, last release → 0.N.M: the gates, and each golden whose match or route changed, with the PR that changed it.
- Goldens as they arrive: the report's table, last release → 0.N.M, and each part newly lost.
- Held parts: which still fail, on which SolidCraft issue.
- Offline score and tester check: the means, before → after.
- User guide: followed from start to end in SolidCraft <version> with this release's zip.
- User board: each STL's kept tree and off share, before → after, as summaries.
- `### Compared with 0.A.B`: the table and the text of step 7.
- Regressions found, with their PR and issue (step 5).

## Decisions
None (a release decides nothing; an unknown `Version:` answer is said under "What this is").

## Next
<what the run showed is worth doing next, as issues>

Changes a default: no
```

Then `python -I tools/pr_check.py --body <file> --title "Release 0.N.M"` (with `--base <branch>` if stacked on a fix), push, open the PR, put its link on the issue's part line, and babysit it (`stlr-babysit-pr`). Never merge.

## 9. After the merge

- The maintainer merges with a squash, which closes the release issue.
- Pull requests opened before the release need nothing: they never touched the version, the reports or STATUS.md.
- Tagging `v0.N.M` and attaching `dist/stl-rebuild-0.N.M.zip` to a GitHub release is the maintainer's choice; don't do it unasked. Its notes hold the comparison of step 7. SolidCraft's Workshop lists the plugin from that release and from `solidcraft-workshop.json` at the tag.
