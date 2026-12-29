# STL Rebuild: instructions for agents

STL Rebuild is a SolidCraft plugin. It rebuilds an STL exported from CAD as the feature tree a person would have drawn. Read [DESIGN.md](DESIGN.md) first: its rules hold in every change. People start at [CONTRIBUTING.md](CONTRIBUTING.md).

## How work flows

- Every change starts from an issue. An issue can be large: a milestone, a feature or a bug, with its plan broken into parts.
- Each part is one small pull request with a detailed description: one thing, about 300 changed lines of code and tests, 500 at most.
- Only maintainers merge into `master`. Agents push their own branches and open issues and PRs. They never merge, never push to `master`, and never change the branch rules or the repository's settings.

## Hard rules (and what enforces each)

- No slices, slabs, outline trims or side additions in the designer tree: DESIGN.md §2, rule 1; golden gate G1.
- The check is never loosened: no tolerance raised, no expected value changed, no hold added to get a pass. A `Test change:` line says why an existing test changed: `tools/pr_check.py`.
- SolidCraft's bugs are fixed in SolidCraft, never worked around. The golden waits in `golden/holds.json`: DESIGN.md §2, rule 9.
- The user's STLs are never committed, uploaded or attached. Their results appear only as summaries.
- SolidCraft's tracker never names this plugin. Here, name SolidCraft issues as plain text (`SolidCraft #28744`), never as links.
- The golden originals never change. `golden/freeze.py` only adds parts.
- One build or golden run at a time on one machine. Never run `cargo fmt`: the code uses wide hand formatting.
- Clean room: no GPL code and no code from other CAD tools.
- Commits use the repository's noreply author email.

## Skills: read the one for your task

| Skill | When |
|---|---|
| `.claude/skills/stlr-contributing/SKILL.md` | any change: the routine and the rules for every issue and PR |
| `.claude/skills/stlr-file-issue/SKILL.md` | opening an issue, or changing its plan |
| `.claude/skills/stlr-file-pr/SKILL.md` | opening or updating a PR |
| `.claude/skills/stlr-babysit-pr/SKILL.md` | after a push, until the merge |
| `.claude/skills/stlr-full-stop/SKILL.md` | work taken to ready PRs with nobody watching |
| `.claude/skills/stlr-old-pr/SKILL.md` | someone else's PR, or an old one |
| `.claude/skills/stlr-release/SKILL.md` | a release: the version, the golden reports, STATUS.md, the user guide and the README |
| `agent/skills/stl-rebuild/SKILL.md` | using the plugin to rebuild an STL |
