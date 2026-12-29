# Contributing to STL Rebuild

STL Rebuild is a SolidCraft plugin that rebuilds an STL exported from CAD as the feature tree a person would have drawn. [DESIGN.md](DESIGN.md) says what it does and the rules every change follows. This page says how a change gets in. Coding agents start at [AGENTS.md](AGENTS.md), which routes to the skills in [.claude/skills/](.claude/skills/README.md).

## How work is organised

- **Issues can be large.** An issue holds a whole piece of work: a milestone, a feature, a bug or a clean-up. It carries the goal, the context, how success is measured, and the plan.
- **The plan is a list of parts.** Each part is one pull request. The issue lists the parts in the order they land, and links each part's pull request.
- **Pull requests are small.** A pull request does one thing: about 300 changed lines of code and tests, and 500 at most. `Cargo.lock` doesn't count, and `golden/reports/` is committed only by a release. Its description is detailed, so a reviewer understands the change before reading the diff.
- **Only maintainers merge into `master`.** The maintainers are the repository's owner and the people the owner gives write access. Contributors and coding agents never merge, even on a maintainer's account.

## Opening an issue

Search the open and closed issues first. Then pick a template:
- **Work item:** the goal, the background, what "done" means, the parts, what is out of scope, and the risks.
- **Bug:** what happened, the part, how it was run, and the versions. Never attach a private STL: name a golden part, or attach an STL you made and may share.

A bug in SolidCraft itself goes to [SolidCraft's tracker](https://github.com/tangency-labs/solidcraft/issues). Open an issue here only to track what it holds back, such as goldens on hold.

## Sending a pull request

1. Take a part from an issue's plan that has no pull request yet.
2. Branch from the latest `master`. Name the branch `<issue>-p<part>-<words>`, such as `41-p2-axis-finder`. A part that needs an unmerged part branches from that part's branch, and its pull request targets that branch.
3. Make the change, following DESIGN.md §2.
4. Run `./build.sh`. When the change alters what the plugin builds, run the goldens on every tier too (`golden/README.md`), before and after. GitHub runs `./build.sh` too, on every pull request, drafts included, merged into the current `master`.
5. Fill in the template's description:
   - the issue line: `Part of #N (part k of n: <name>)`, or `Fixes #N` on the last part. Only a change too small for an issue, such as a typo, says `No issue: <why>`;
   - **What this is**, **Change**, **Validation**, **Decisions** and **Next**;
   - `Changes a default: no`, or `yes — <what>`;
   - `Version: minor`, `patch` or `none`: what the next release does with the plugin's version. Never change `version` in `stl-rebuild/plugin.json` yourself;
   - `Test change: <reason>` when an existing test, plugin test case, gate target or `golden/holds.json` changes;
   - `Large because: <reason>`, only when a pull request over 500 lines can't be split.
6. Check it with `python -I tools/pr_check.py --body <file> --title "<title>"`. Among other things it checks that a new source file has its line in the code map (DESIGN.md §9). GitHub runs the same checks on every pull request that is not a draft.

Write the title as `Area: what the plugin now does, in plain words`, such as `Tester: holes in a pattern are tested at every copy`. It becomes the commit on `master`. Write the description in plain English: one idea per sentence, active voice, and one word for one thing.

## Adding a part the plugin has never met

The goldens are the parts that the plugin was developed on, so that they pass says little about a new one. A part that is drawn first and tried second says much more. To add one:

1. **Draw it in SolidCraft,** as a person would, and different from every golden (`golden/README.md` lists the tiers). Write it as commands in a file under `golden/definitions/`, with its design dimensions. Don't take it from a download site or from someone's private files: a golden needs its original design, and a licence that allows it.
2. **Run it before you read the code** that would recognise it, and before you change anything: `python -I golden/check_parts.py <name>`, `python -I golden/freeze.py <name>`, then `python -I golden/run.py <name>`. Once you know what the code expects, you draw parts that suit it.
3. **Write down the first result** in the issue or the pull request: what was built, what is missing, how far off it is, and the plugin's version. It stays there after the fault is mended.
4. **Then sort it:**
   - it passes every gate: it is in tier H;
   - the plugin is wrong: open an issue, or find the open one, and list the part in `golden/not_yet.json` with its number (tier U). Mending it is a pull request of its own;
   - SolidCraft is wrong: reproduce that without the plugin, and list the part in `golden/holds.json`.
5. **Keep the part as it is.** Don't redraw it to make it pass. A frozen part never changes.

`golden/README.md`, "Adding parts", has the commands in detail. The originals are a repository of their own, so its pull request merges first.

## Review and merging

- A maintainer reviews each pull request: its description, its numbers and its diff.
- Each review comment gets a fix or a reason. The author replies in the thread.
- **A release** is a pull request of its own (see "Releases" below). It is the only pull request that changes the version, the golden reports or STATUS.md, so open pull requests never conflict on them.
- The maintainer merges with **Squash and merge**. The title becomes the commit on `master`, and the description becomes its message.
- Don't push only to catch up with `master`. Merge `master` in, or rebase your own branch, when the pull request conflicts.

## Releases

A release gathers the pull requests merged since the last one. The maintainer asks for one when they want `master`'s numbers current, such as after a run of merges or at the end of a milestone. `python -I tools/release_plan.py` lists those pull requests with their `Version:` lines and prints the next version. The whole procedure, for agents and people alike, is `.claude/skills/stlr-release/SKILL.md`.

A release starts from an issue titled `Release 0.N.M`. Its pull request:
1. is titled `Release 0.N.M`, says `Fixes #<the release issue>`, and lists the pull requests it releases;
2. bumps `version` in `stl-rebuild/plugin.json` by the largest `Version:` line among them: `minor` over `patch` over `none`;
3. runs `./build.sh`, every tier of goldens, the goldens as they arrive (moved, turned, rounded, damaged), the held parts and the user board on `master`'s head, and commits `golden/reports/`;
4. updates STATUS.md from those numbers;
5. brings the user guide (`docs/guide.md`, with its pictures) and the README up to date with what the release does, and says what changed in each;
6. compares it with the release that the Workshop lists now: what is new, what got better and what got worse, both measured alike. The same comparison goes into the notes of the GitHub release, and there is no release without it.

It changes no code: if `master` doesn't build or a run shows a regression, the fix is a pull request of its own. `tools/pr_check.py` lets only a pull request titled `Release` change the version, `golden/reports/` or STATUS.md.

## How `master` is protected

A branch rule on `master`:
- requires a pull request for every change, so nobody pushes to `master` directly;
- requires every review conversation to be resolved before the merge;
- allows squash merges only;
- refuses force pushes and deletion.

GitHub can't tell a coding agent from the account it runs on, so the agent's side is enforced too. The skills forbid merging, and `.claude/settings.json` denies `gh pr merge` and `git push origin master` to Claude Code in this repository.

## Labels

| Label | Means |
|---|---|
| `bug`, `enhancement`, `documentation` | The kind of issue |
| `in progress` | Someone works on it. Its open pull requests are the claim. |
| `needs decision` | It waits for a maintainer's choice. The last comment asks the question. |
| `blocked by SolidCraft` | It waits for a SolidCraft release that fixes a bug. |

## Licence

Contributions are licensed under the repository's terms: either the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT licence](LICENSE-MIT), at your option.
