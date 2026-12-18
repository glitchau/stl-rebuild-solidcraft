# STL Rebuild plugin: status and priorities

As of 2026-12-13 (plugin 0.17.6, SolidCraft 0.59.0). This is a copy of the shared status doc, kept in step with it. Related documents:
- the design and plan: [DESIGN.md](DESIGN.md);
- the decisions: [DECISIONS.md](DECISIONS.md) (169–250) and [decisions/](decisions/README.md);
- SolidCraft's limits, and what the plugin does not work around: [docs/solidcraft-notes.md](docs/solidcraft-notes.md).

## Summary

- **T1, part 1 is done** (0.13.0, decision 221).
  - **Measured both ways.** The check also tests points standing off each side of the STL's surface, and through its volume, against the solid. The designer tree and the routes are compared on the largest of three shares: the STL's area off, the area whose points the solid gets wrong, and the volume the two don't share. An uncut slot or a missing spoke now counts.
  - **G2 is face-kind agreement.** SolidCraft's face names give the feature that made each face. The golden runner also counts questions (G8).
  - **Four SolidCraft workarounds are removed:** the shell made twice, the parked trials, the 0.05 mm cut push and unconstrained sketches. Five shelled goldens still match, but their flex test fails until a release carries #28744's fix, so they are on hold.
  - **One accommodation kept:** the check's stepped mesh refining (#25864). It only keeps a mesh under SolidCraft's documented triangle cap; without it the check failed parts that match.
  - **The user board** now lists every STL with the kept tree, both-ways numbers, gaps and questions.
- **What the honest measure shows:**
  - No golden changed its match.
  - The net cup's solid cup now scores 11.6% off, not 0%. The designer tree scores 20.4% both ways, so the cup is still kept.
  - On HYDRO_4 the designer tree was incomplete (its sloped spokes and a cone face were gaps, 2% short) in a way the old measure missed; HYDRO_1's is likewise further off. Both now keep the routes' trees, HYDRO_4's being its revolve with patterned lugs.
- **Your directions** (decisions 217–220): no SolidCraft workarounds; the tree need not be the golden's but must read as designed; trial and error (T1–T6); a question only when absolutely needed.
- **T1, part 2** (0.13.1, decision 222): no tier-D run ends on a refused command any more. The end cap's false counterbore is checked against the material first, a section of the rebuild is read only where the plane crosses it, and circular patterns are timeline trials. The sensor lid's refused pattern is a suspected SolidCraft bug, to be reproduced before posting.
- **T2 is done** (0.14.0, decision 223). The plugin can now test whether any point is inside a Program's solid, in its own geometry. Where it can't be exact (round blends, drafts, shell walls on the thickness) it says "unknown". On all 84 matching goldens it agrees with SolidCraft at 99.9% or better (100.000% of 309,500 points), with 7.9% of points left unknown.
- **T3, part 1** (0.15.0, decision 224): any tree can now be measured both ways offline, with no SolidCraft. The designer builds the best four starting bases and keeps the one nearest the STL. Offline, 89 of 108 goldens fit (88 before); rail-frame went from 51% to 4.8% off, ribbed-tray from 69% to 22%. In SolidCraft no match changed, and hinge-leaf now keeps a designer tree.
- **T3, part 2** (0.16.0–0.17.0, decision 225):
  - A clean-up drops features that make the tree worse; the end cap and the reducer now keep designer trees (3.6% and 4.2% off).
  - A turned profile now closes across a corner whose chamfer the flats or a port broke; the sensor lid keeps a designer tree (20.5% off, from no revolve at all).
  - Tier D keeps 6 designer trees, up from 3.
  - The golden, tester and user runs take `--jobs N`: all goldens in about 12.5 minutes with 14 jobs.
- **Sketches use numbers a person types** (0.17.1–0.17.4, decisions 226–230, issue #15): two decimal places in mm.
  - Outlines, levels and hole points are drawn on round numbers, in the designer tree and the routes. What is round is dimensioned first.
  - In the routes' trees, a dimension with no round choice keeps its long value. Rounding those too made three of your STLs fit worse, and you chose the fit.
  - Dimensions with more than 2 places: 179 of 1,305 on the goldens, and 3,688 of 7,934 on your STLs (46%). The new gate G9 counts them, and a golden run names each part that gets worse.
  - A pocket cut on a face is no longer left out (decision 227).
  - The cost: the Dyson mount is 2.6% off, from 1.7%, and 18 DP's designer tree, which isn't the one kept, is further off. Golden arch-rack's share of surface beyond tolerance went from 0.5% to 2.0%. The goldens take about a third longer to run than on 0.17.3.
- **Rings of holes are patterns** (0.17.5–0.17.6, decisions 231–232, issue #16).
  - Equal holes in several rings round one centre are one hole and one circular pattern for each ring, and the rings share one diameter. Before, every hole was a loose sketch point with two dimensions.
  - HYDRO_6_1's 54 loose points are now three holes with patterns of 14, 18 and 22. Its sketch dimensions went from 345 to 237. The strainer golden's went from 110 to 38.
  - Two new goldens (109–110, tier E) cover it. No other golden and no other STL of yours changed.
- **T3, part 3:** the axis finder gathers every axis and direction a part is built about (PR #14).
- **Next:** T3, part 4: branches and ports on their own axis (the tower, the hub, the elbow, HYDRO_1). It is in review (PR #18).

## Milestones

The order of part kinds is yours (decision 174): prismatic, turned, multi-axis, threads. From 9 Dec the work is the trial-and-error rework, in this order.

| Milestone | What | Status |
| --- | --- | --- |
| M0 | Design, decisions; old documents removed | Done 8 Dec |
| M1a | Prismatic core: sharp model, extrusion and hole recognition, tree assembly; `build` takes a Program; tree gates in the golden runner | Done 8 Dec |
| M1b | Shell, taper, partial-circle patterns, named key dimensions, symmetric bases | Done 8 Dec |
| Combined | Designer tree, else the 0.8.0 routes, the nearer solid kept (0.11.0) | Done 8 Dec |
| M2, part 1 | Revolved bases, partial revolves (lugs, slots) with patterns, rings merged by joins (0.12.0) | Done 9 Dec |
| Tier D | Twelve complex hydroponic goldens; SolidCraft 0.59.0; goldens on hold for SolidCraft bugs | Done 9 Dec |
| T1 | Measure both ways; face-kind agreement and the question count; the user board; no SolidCraft workarounds | Done 10 Dec (0.13.0–0.13.1) |
| T2 | The tester: point tests for every feature kind | Done 10 Dec (0.14.0) |
| T3 | Proposals: alternatives, the axis finder (branches, bends), region fits, the face model on other exporters' meshes | Started 10 Dec (0.15.0) |
| T4 | Search, verification in SolidCraft, clean-up | Not started |
| T5 | Asking you, only when needed | Not started |
| T6 | Vocabulary: the rest of M2, threads (old M4), lofts and sweeps (old M5) | Not started |
| — | Retire the legacy routes, when the search wins on the user board | Your call |

## The gates

The goldens on SolidCraft 0.59.0, 13 Dec, plugin 0.17.6. Parts 109 and 110 are new, so the set has two more parts than on 0.17.4. Five shelled parts are on hold (below) and left out. G1 counts the routes' slabs, sections and trims, which the combined plugin uses where the designer tree falls short.

| Gate | Target | 0.17.6, all tiers (105 parts) | 0.17.4 (103 parts) |
| --- | --- | --- | --- |
| G1 no slab, section, trim or addition features | None | 90 of 105 | 88 of 103 |
| G2 face-kind agreement | 0.85 | **0.909**; 88 parts at 0.85 or more | 0.907; 86 parts |
| G3 at most 1.5× the original's features | Every part | 99 of 105 | 97 of 103 |
| G4 geometry | Every part | 93 of 105 | 91 of 103 |
| G5 named key dimensions | 70% | 65.9% | 66.3% |
| G6 sketches fully defined | All | All | All |
| G7 flex test | All | 102 of 105 | 100 of 103 |
| G8 questions | None | 0 | 0 |
| G9 sketch dimensions with more than 2 decimal places | None | 179 of 1,240, in 17 parts | 179 of 1,305, in 17 parts |
| Shape match (0.05 mm, 0.1% volume) | one column | 93 of 110 (88 of 105 not held) | 91 of 108 (86 of 103) |

By tier:

| Tier | Parts | Run | Shape match | Designer tree (G1) | G2 face kinds | G4 | G5 | Features, original → rebuilt | G9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A, small parts | 1–60 | 58 | 56 | 52 | 0.950 | 56 | 71.1% | 3.7 → 3.0 | 39 of 693 |
| B, blends | 61–80 | 20 | 19 | 18 | 0.980 | 19 | 85.6% | 3.5 → 3.2 | 18 of 101 |
| C, feature types | 81–96 | 13 | 10 | 11 | 0.907 | 10 | 63.0% | 3.5 → 4.2 | 0 of 62 |
| D, hydroponic system | 97–108 | 12 | 1 | 7 | 0.577 | 6 | 14.2% | 9.7 → 11.5 | 122 of 377 |
| E, several patterns | 109–110 | 2 | 2 | 2 | 0.998 | 2 | 47.2% | 8.0 → 7.5 | 0 of 7 |

**On hold for SolidCraft fixes:** open-box, rect-tube, shelled-box, shelled-box-ribs and shelled-box-bosses. Each still matches, but one flex test fails until a release has #28744's fix.

## Your real-world STLs

Rebuilt by 0.17.6 on SolidCraft 0.59.0, 13 Dec. "Off" is measured both ways: the largest of the STL's area beyond tolerance, the area whose test points the solid gets wrong, and the volume the two don't share. It is given for the designer tree and the routes, and the nearer one is kept. "Long" counts the sketch dimensions with more than 2 decimal places.

| STL | Kept | Off: designer / routes | Features | Long | Change since 0.17.0 |
| --- | --- | --- | --- | --- | --- |
| second_box (and its copy) | routes | 100% / 7.3% | 81 | 1,363 of 3,289 | 8 more features; 10 of 12 flex tests pass, from 11 |
| 18 DP | routes | 24% / 6.1% | 46 | 736 of 1,631 | designer tree further off (16%) |
| 20mm | routes | 56% / 7.8% | 55 | 1,004 of 1,586 | nearer (8.5%) |
| Extruder Cable Holder MK3 | routes, within tolerance | 100% / 0% | 2 | 5 of 49 | same |
| Dyson V7 wall mount | routes | 100% / 2.6% | 26 | 448 of 777 | further off (1.7%) |
| perno stond | routes | 100% / 3.9% | 13 | 71 of 152 | nearer (4.0%) |
| HYDRO_4 | routes: revolve with patterned lugs | 5.8% / 1.6% | 6 | 29 of 86 | same |
| HYDRO_5 | routes, within tolerance | 76% / 0% | 6 | 1 of 16 | same |
| HYDRO_6_1 | routes | 9.8% / 4.9% | 8 | 31 of 237 | its 54 holes are three patterned rings; the same solid (4.2%: one sample point more reads as off, issue #10) |
| HYDRO_1 | routes | 86% / 48% | 17 | 0 | same |
| Nut, Nut3 | routes | 100% / 83%; 100% / 32% | 8, 19 | 0 | same |
| 3-Way Planting Module | designer, mostly gaps | 100% / no solid | 1 | 0 of 3 | same |

## Upstream SolidCraft issues

- **SolidCraft's bugs are not worked around** (decision 217). Each one found is posted (search first, generic wording), and the goldens it fails go on hold.
- The table was rechecked on 7 Dec (SolidCraft 0.57.0); the 0.58 and 0.59.0 release notes change none of the open ones. The comments to post and six new feature requests are in the separate issues doc.

| Issue | What | State | Effect on the plugin |
| --- | --- | --- | --- |
| #22139 | Coplanar joins fail `certified_vertex_gaps` | **Partly fixed** in 0.57.0 (PR #26521); still open | The loose-sketch retry is gone (0.13.0); no golden needed it |
| #24815 | `timeline.add`/`suppress` of a failing feature ended the run | Fixed (in 0.54.0) | Trials through `timeline.add`: the documented way, kept |
| #26188 | Auto Constrain rounds dimensions to 6 decimals | Fixed (PR #26191) | Snapped sketches keep full precision |
| #26189 | A finished run doesn't report its fuel | Fixed (PR #26305) | `tools/rebuild.py` prints the fuel used |
| #26186 | `component.links` refused from a read entry | Fixed (PR #26212) | Not this plugin (the section-library plugin) |
| #25866 | Reply over 1 MiB ends the run | **Partly:** the error names the command and its size; still ends the run | The plugin keeps replies under the limit |
| #25682 | Any command SolidCraft refuses ends the run | Open, no maintainer reply | Trials only through `timeline.add`; the parked trials are gone (0.13.0). A fix would make trial and error simpler and faster; a fix PR is your call |
| #22706 | `model.mesh` 16,384-triangle cap | Open | `rebuild-mesh` limited to small meshes |
| #25864 | `model.mesh` triangle count jumps ~3× | Open | The stepped refining is kept: it only stays under the documented cap (decision 221) |
| #2963 | Cut leaves a zero-thickness sheet | Open | The 0.05 mm push is gone (0.13.0); no golden needed it |
| #26185 | A panic's message and earlier log lines are lost | Open | Debugging needs the refused-name trick |
| #26187 | `files.read-file` has no offset/length | Claimed, no fix yet | STLs over 1 MiB need the folder field |
| #24816 / PR #25116 | File field with Browse… | PR open (a `file` control) | Needed so `rebuild` can pick an STL from a dialog |
| #28744 | A shell added with `timeline.add` keeps its face pick as a fixed point | **Fixed** by PR #28766 (merged 9 Dec), in the next release | Workaround gone (0.13.0); five shelled goldens on hold until that release |
