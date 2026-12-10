# Skills for working on STL Rebuild

Skills for the people and coding assistants who change this repository: issues, pull requests, and seeing a pull request through to a maintainer's merge. Each folder is one skill in the [Agent Skills](https://agentskills.io) format. [AGENTS.md](../../AGENTS.md) routes to them, and Claude Code finds them here by itself.

They are not the plugin's own skill. An agent that uses the plugin to rebuild an STL reads [agent/skills/stl-rebuild/SKILL.md](../../agent/skills/stl-rebuild/SKILL.md) instead.

| Skill | Loads when the agent |
|---|---|
| [`stlr-contributing`](stlr-contributing/SKILL.md) | starts any change: how work flows from a large issue to small pull requests that only maintainers merge, and the rules for every issue and PR |
| [`stlr-file-issue`](stlr-file-issue/SKILL.md) | opens or updates an issue: the goal, the context and the plan in parts |
| [`stlr-file-pr`](stlr-file-pr/SKILL.md) | opens or updates a pull request: one part, its title, its detailed description, the size budget, stacked parts |
| [`stlr-babysit-pr`](stlr-babysit-pr/SKILL.md) | has pushed a pull request: the checks, review comments, conflicts, a stacked part after the part below merges |
| [`stlr-full-stop`](stlr-full-stop/SKILL.md) | takes an issue, or one part, all the way to ready pull requests with nobody watching; never merges |
| [`stlr-old-pr`](stlr-old-pr/SKILL.md) | continues someone else's pull request, or one that `master` has moved past: keep, rework or close |

The routine follows SolidCraft's contributor skills (`.agents/skills/` in [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft), MIT or Apache-2.0). `stlr-file-pr`, `stlr-babysit-pr`, `stlr-full-stop` and `stlr-old-pr` adapt SolidCraft's versions of tstack's skills by Theo Browne ([tstack](https://github.com/t3dotgg/tstack), MIT licence, [LICENSE-tstack](LICENSE-tstack)). `stlr-old-pr` joins tstack's takeover and modernize.

## What else enforces the routine

- `.github/pull_request_template.md` and `.github/ISSUE_TEMPLATE/`: the headings and lines the skills ask for.
- `.github/workflows/pr-checks.yml` runs `tools/pr_check.py` on each pull request that is not a draft: the issue line, the description's sections, the `Changes a default:` line, the size budget and the `Test change:` line. It is not a required check. Run it locally before you open a PR.
- `.claude/settings.json` denies `gh pr merge` and `git push origin master` to Claude Code in this repository.
- On GitHub, `master`'s branch rule refuses direct pushes, force pushes and deletion (CONTRIBUTING.md).

## Maintaining

- When a rule here changes, change it in the skill that owns it, then in CONTRIBUTING.md and AGENTS.md if they state it too.
- `python -I tools/tests/test_pr_check.py` tests the PR checks. Change the template, the skills and `tools/pr_check.py` together when a heading or a line changes.
