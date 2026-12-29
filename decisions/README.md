# Decisions, one file each

Every design decision made from issue #54 on has a file of its own here. Decisions 169 to 250 are in [DECISIONS.md](../DECISIONS.md); decisions 1 to 168 belonged to the retired design (git tag `legacy-slice-design`).

## The name

`decisions/<issue>-p<part>.<n>.md`: the issue and the part of its plan that makes the decision, and the decision's place among that part's decisions, from 1. Part 3a of issue #9 makes `decisions/9-p3a.1.md`, then `decisions/9-p3a.2.md`.

Cite it as "decision 9-p3a.1" in code comments, pull requests and other decisions. Two pull requests never take the same name, because two parts never share a branch, so no number has to be reserved and none is renumbered at a merge. A change too small for an issue makes no decision.

## The content

The same as an entry of DECISIONS.md:

```markdown
**<The choice, in one sentence.>** *(YYYY-MM-DD, issue #N part k)*

- **Why:** what failed or what was measured.
- **The rule:** what the code now does.
  - *Else:* each alternative, and why it lost.
```

## Reading them

**By subject:** [INDEX.md](INDEX.md) lists every decision, as of the last release. `python -I tools/decision_index.py` prints the same list with the newest ones too, and `python -I tools/decision_index.py thread start` only those with both words in the title. Don't edit the index in a pull request: a release writes it.

The decisions in the order they were made: `git log --diff-filter=A --format=%as --name-only -- decisions/`. The files of one issue: `ls decisions/9-*`. A decision that overturns another names it, and the older file gains a line `**Overturned by decision <name>.**` at its top.
