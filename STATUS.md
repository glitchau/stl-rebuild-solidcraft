# STL Rebuild plugin: status and priorities

As of 2026-12-08. A copy of the shared status doc, kept in step with it. The design is [DESIGN.md](DESIGN.md); decisions are in [DECISIONS.md](DECISIONS.md); SolidCraft's limits are in [docs/solidcraft-notes.md](docs/solidcraft-notes.md).

## Summary

The plugin is being redesigned to build the feature tree a person would have drawn: extrudes, cuts, revolves, holes, patterns, shells, drafts, fillets and chamfers, recognised from the STL's faces (decision 169). The code is unchanged so far: until milestone M1a lands, the plugin still builds the old way.

- **The slice-based design is retired.** It built stacked slab and section extrudes, outline trims and side additions: second_box came out as 73 features, 20mm as 54, and HYDRO_1, Nut and Nut3 as plain stacks of slices. Its plan and decisions 1–168 are removed from the repository; the git tag `legacy-slice-design` keeps them.
- **Your answers (decisions 170–179):**
    - Gaps are reported, never filled.
    - The plugin proposes the tree; an AI refines it through the Program.
    - Fewest features wins; on a tie, cut from the block.
    - The old routes stay as an opt-in, off by default.
    - All four kinds of part, in this order: prismatic, turned, multi-axis, threaded.
    - Key sizes are named; edge rounds are Fillet features.
    - Draft, shell, loft, sweep and modelled threads are allowed.
    - The work goes on autonomously, with every decision logged.
- **Next: M1a, the prismatic core:** the sharp model, extrusion and hole recognition, tree assembly, `build` taking a Program, the old routes behind `legacy_routes`, and the tree gates in the golden runner.
- **SolidCraft issues** found along the way are still posted on GitHub. Links and candidates are in the shared doc "SolidCraft: bugs and improvements to file on GitHub".

## Milestones

The order is yours (decision 174): prismatic, turned, multi-axis, threads. M1a is next.

| Milestone | What | Status |
| --- | --- | --- |
| M0 | Design, decisions; old documents removed | Done |
| M1a | Prismatic core: sharp model, extrusion and hole recognition, tree assembly; `build` takes a Program; old routes behind `legacy_routes`; tree gates in the golden runner | Not started |
| M1b | Patterns and mirror, shell, draft, named key dimensions | Not started |
| M2 | Turned parts from faces (HYDRO_4, HYDRO_5, HYDRO_6_1) | Not started |
| M3 | Multi-axis parts (HYDRO_1) | Not started |
| M4 | Modelled threads (Nut, Nut3) | Not started |
| M5 | Loft and sweep | Not started |

## How success is measured

The tree counts, not only the shape (decision 181). A rebuild of a golden part passes when:

- it has no slab, section, trim or addition features;
- its tree is close to the original design's: tree similarity at least 0.85, and at most 1.5 times its feature count;
- each feature's faces are within tolerance;
- at least 70% of the named key dimensions come back;
- every sketch is fully defined, and the flex test passes.

| Baseline to beat (retired design, SolidCraft 0.57.0) | Result |
| --- | --- |
| Goldens matching the original's shape | 82 of 96 |
| Trees with the original's mix of feature kinds | 36 of 96 |
| Mean tree similarity | 0.675 |
| Named dimensions recovered | 41.6% |

## Your real-world STLs: the baseline

As the retired design built them (7–8 Dec, SolidCraft 0.57.0). Each is rebuilt again at its milestone and judged on its tree: feature count and kinds, the share of the surface explained, and the gaps listed.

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

## Upstream SolidCraft issues

Rechecked 7 Dec by rerunning each issue's reproduction on SolidCraft 0.57.0 (released 6 Dec); the plugin builds against it. The comments to post and six new feature requests are in the separate issues doc.

| Issue | What | State on 0.57.0 | Effect on the plugin |
| --- | --- | --- | --- |
| #22139 | Coplanar joins fail `certified_vertex_gaps` | **Partly fixed** in 0.57.0 (PR #26521); still open | A single displaced corner builds; 3 of 30 cases with all four corners off still fail. The loose-sketch retry stays, though no user STL needed it on 0.56.0 or 0.57.0 |
| #24815 | `timeline.add`/`suppress` of a failing feature ended the run | Fixed (in 0.54.0) | Trial features via `timeline.add` work; already used |
| #26188 | Auto Constrain rounds dimensions to 6 decimals | Fixed (PR #26191) | Snapped sketches keep full precision |
| #26189 | A finished run doesn't report its fuel | Fixed (PR #26305) | `tools/rebuild.py` prints the fuel used |
| #26186 | `component.links` refused from a read entry | Fixed (PR #26212) | Not this plugin (the section-library plugin) |
| #25866 | Reply over 1 MiB ends the run | **Partly:** the error names the command and its size; still ends the run | Plugin guards `model.edges` (2,800 edges) |
| #25682 | Any command SolidCraft refuses ends the run | Open, no replies since 2 Dec; unchanged | Blocks safe shell trials and `model.mesh` fallbacks; a fix PR is your call |
| #22706 | `model.mesh` 16,384-triangle cap | Open; unchanged | `rebuild-mesh` still limited to small meshes |
| #25864 | `model.mesh` triangle count jumps ~3× | Open; not rechecked | Keep the cautious refine steps |
| #2963 | Cut leaves a zero-thickness sheet | Open; not rechecked | Keep the 0.05 mm clearance |
| #26185 | A panic's message and earlier log lines are lost | Open; unchanged (the trap now shows fuel figures) | Debugging needs the refused-name trick |
| #26187 | `files.read-file` has no offset/length | Claimed, no fix yet | STLs over 1 MiB need the folder field |
| #24816 / PR #25116 | File field with Browse… | PR open (a `file` control) | Needed so `rebuild` can pick an STL from a dialog |
