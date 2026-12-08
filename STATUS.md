# STL Rebuild plugin: status and priorities

As of 2026-12-08. A copy of the shared status doc, kept in step with it. The design is [DESIGN.md](DESIGN.md); decisions are in [DECISIONS.md](DECISIONS.md).

## Summary

- **Redesign (decision 169).** The plugin's job is now the feature tree a person would have drawn: extrudes, cuts, revolves, holes, patterns, shells, drafts, fillets and chamfers, recognised from the STL's faces.
- **The slice-based design is retired.** It built stacked slab and section extrudes, outline trims and side additions: second_box came out as 73 features, 20mm as 54, and HYDRO_1, Nut and Nut3 as plain stacks of slices. Its plan and decisions 1–168 are removed from the repository; the git tag `legacy-slice-design` keeps them.
- **Your answers (decisions 170–179):**
  - Gaps are reported, never filled.
  - The plugin proposes the tree and an AI refines it through the Program.
  - Fewest features wins; on a tie, cut from the block.
  - The old routes stay as an opt-in, off by default.
  - All four kinds of part are in scope, in this order: prismatic, turned, multi-axis, threaded.
  - Key sizes are named; edge rounds are Fillet features.
  - Draft, shell, loft, sweep and modelled threads are allowed.
  - The work goes on autonomously, with every decision logged.
- **The code is unchanged so far.** Until milestone M1a lands, the plugin still builds the old way.
- **Next: M1a, the prismatic core** (DESIGN.md §8).

## Milestones

| M | What | Status |
| --- | --- | --- |
| M0 | Design, decisions; old documents removed | Done |
| M1a | Prismatic core: sharp model, extrusion and hole recognition, tree assembly; `build` takes a Program; old routes behind `legacy_routes`; tree gates in the golden runner | Next |
| M1b | Patterns and mirror, shell, draft, named key dimensions | Not started |
| M2 | Turned parts from faces | Not started |
| M3 | Multi-axis parts (HYDRO_1) | Not started |
| M4 | Modelled threads (Nut, Nut3) | Not started |
| M5 | Loft and sweep | Not started |

## How success is measured

The tree counts, not only the shape (decision 181):
- no slab, section, trim or addition features;
- a tree close to the original design's: tree similarity at least 0.85, and at most 1.5 times its feature count;
- each feature's faces within tolerance;
- at least 70% of the named key dimensions recovered;
- every sketch fully defined;
- the flex test passes.

**Baseline to beat**, from the retired design on SolidCraft 0.57.0:

| Measure | Result |
| --- | --- |
| Goldens matching the original's shape | 82 of 96 |
| Trees with the original's mix of feature kinds | 36 of 96 |
| Mean tree similarity | 0.675 |
| Named dimensions recovered | 41.6% |

## Your real-world STLs: the baseline

As the retired design built them (7–8 Dec, SolidCraft 0.57.0):

| STL | Old route | Features | Area beyond tolerance | Milestone |
| --- | --- | --- | --- | --- |
| second_box | sides | 73 (17 extrudes, 17 trims, 11 additions, 24 pockets) | 7.4% | M1a |
| 20mm | sides | 54 (18 extrudes, 16 trims, 12 pockets) | 8.5% | M1a |
| 18 DP | sides | 47 (11 extrudes, 8 trims, 5 additions, 20 pockets) | 6.1% | M1a |
| Dyson V7 wall mount | sides | 25 (12 extrudes, 9 trims, 2 additions) | 1.0% | M1a |
| perno stond | sides | 13 (5 trims, 4 additions) | 3.8% | M1a |
| Extruder Cable Holder MK3 | features | 2 (extrude, fillet) | 0% | M1a |
| HYDRO_4 | turned | 6 | 0% | M2 |
| HYDRO_5 | turned | 6 | 0% | M2 |
| HYDRO_6_1 | turned | 5 | 0.7% | M2 |
| HYDRO_1 | sections | 17 slabs | 47.8% | M3 |
| Nut | sections | 8 slabs | 33.0% | M4 |
| Nut3 | sections | 19 slabs | 24.8% | M4 |

## Priority key

| Priority | Meaning |
| --- | --- |
| P1 | Do next: directly improves your real-world STLs or unblocks other work |
| P2 | Important: needed to pass a milestone's gate or for robustness |
| P3 | Valuable, but can wait until P1 and P2 are done |
| P4 | Later or optional |

SolidCraft's limits and its open issues that matter here are in [docs/solidcraft-notes.md](docs/solidcraft-notes.md).
