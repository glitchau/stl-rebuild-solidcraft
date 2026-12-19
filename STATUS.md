# STL Rebuild plugin: status and priorities

As of 2026-12-19 (plugin 0.28.0, SolidCraft 0.67.1). Only a release PR updates this file (issue #54); the shared status doc follows it. Related documents:
- the design and plan: [DESIGN.md](DESIGN.md);
- the decisions: [DECISIONS.md](DECISIONS.md) (169–250) and [decisions/](decisions/README.md);
- SolidCraft's limits, and what the plugin does not work around: [docs/solidcraft-notes.md](docs/solidcraft-notes.md).

## Summary

### Release 0.28.0 (19 Dec)

- **SolidCraft 0.67.1 is the default** (#49). Its #28744 fix takes the five shelled goldens off hold: none is held now.
- **New readings:**
  - a cross hole through one wall of a tube (#61); a turned shaft with flats is a revolve and one cut (#62);
  - a path the turned profile leaves out is a lug or slot over the spans its faces cover (#41); turned trees name their diameters and lengths (#65);
  - a spoke too steep for a taper is an extrude and a Draft (#42); a convex prism read from its walls, its corners turned off at the ends a revolve cut (#50);
  - threads read from the mesh by their helix, matched to ISO sizes, and built as thread features (#46).
- **New vocabulary in a Program:** lofts through planar sections (#58) and sweeps along lines and arcs (#59), with two loft goldens (tier F, #64). The plugin doesn't recognise lofts or sweeps from a mesh yet.
- **Offline only so far:** a beam search over trees (#45). The plugin still assembles greedily.
- **The measure:** the designer/routes choice now also counts area the rebuild adds beyond tolerance (#40). The routes' off shares on the board rose for that reason only: their solids are the same as on 0.67.1 before.
- **Goldens:** 96 of 112 match (93 of 110 at 0.17.6). G2 0.930, G5 72.9% (target met), G9 90 long dimensions, from 179. Tier D keeps 11 designer trees of 12, from 7.
- **Your STLs:** HYDRO_4 now keeps a designer tree at 0.5% off (routes 1.6%), and HYDRO_1 one at 22% (routes 67%). The rest keep the routes with the same solids.
- **Known:** end-cap-drain fails on 0.67: the routes' check sections the rebuilt body on a tilted plane that misses it, and SolidCraft refuses an empty section, which ends the run (the plugin's guard, #48). second_box is 13.8% off, from 7.3% on 0.59.0 (SolidCraft #34571).
- **Next:** lofts and sweeps recognised from the mesh (#9 parts 7c and 8b, in progress); the search used by the plugin (#7 part 2).

### Earlier (to 0.17.6)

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
| T3 | Proposals: alternatives, the axis finder (branches, bends), region fits, the face model on other exporters' meshes | Nearly done (0.28.0): part 10, the closing run, left |
| T4 | Search, verification in SolidCraft, clean-up | Started (0.28.0): beam search, offline only |
| T5 | Asking you, only when needed | Not started |
| T6 | Vocabulary: the rest of M2, threads (old M4), lofts and sweeps (old M5) | Started (0.28.0): cross holes, flats, turned sizes, threads; lofts and sweeps in a Program |
| — | Retire the legacy routes, when the search wins on the user board | Your call |

## The gates

The goldens on SolidCraft 0.67.1, 19 Dec, plugin 0.28.0. Parts 111 and 112 (tier F, lofts) are new. No part is on hold. end-cap-drain fails to run (below), so the gates count 111 parts. G1 counts the routes' slabs, sections and trims, which the combined plugin uses where the designer tree falls short.

| Gate | Target | 0.28.0, all tiers (111 parts) | 0.17.6 (105 parts) |
| --- | --- | --- | --- |
| G1 no slab, section, trim or addition features | None | 101 of 111 | 90 of 105 |
| G2 face-kind agreement | 0.85 | **0.930**; 95 parts at 0.85 or more | 0.909; 88 parts |
| G3 at most 1.5× the original's features | Every part | 108 of 111 | 99 of 105 |
| G4 geometry | Every part | 101 of 111 | 93 of 105 |
| G5 named key dimensions | 70% | **72.9%** | 65.9% |
| G6 sketches fully defined | All | All | All |
| G7 flex test | All | 106 of 111 | 102 of 105 |
| G8 questions | None | 0 | 0 |
| G9 sketch dimensions with more than 2 decimal places | None | 90 of 1,224, in 17 parts | 179 of 1,240, in 17 parts |
| Shape match (0.05 mm, 0.1% volume) | one column | 96 of 112 | 93 of 110 (88 of 105 not held) |

By tier:

| Tier | Parts | Run | Shape match | Designer tree (G1) | G2 face kinds | G4 | G5 | Features, original → rebuilt | G9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A, small parts | 1–60 | 60 | 58 | 54 | 0.951 | 58 | 74.3% | 3.6 → 3.0 | 39 of 695 |
| B, blends | 61–80 | 20 | 19 | 18 | 0.980 | 19 | 86.7% | 3.5 → 3.2 | 18 of 101 |
| C, feature types | 81–96 | 16 | 16 | 16 | 0.936 | 16 | 87.3% | 4.2 → 3.3 | 0 of 82 |
| D, hydroponic system | 97–108 | 12 (1 failed) | 1 | 11 | 0.803 | 6 | 36.4% | 9.7 → 9.7 | 33 of 339 |
| E, several patterns | 109–110 | 2 | 2 | 2 | 0.998 | 2 | 52.8% | 8.0 → 7.5 | 0 of 7 |
| F, lofts | 111–112 | 2 | 0 | 0 | 0.356 | 0 | 0.0% | 2.0 → 13.0 | 0 of 0 |

**Not matching yet:** the two loft goldens (the plugin doesn't recognise lofts yet: #9 part 7c), sensor-lid (120 mm² missing at its tapped thread), net-cup (no STL area beyond tolerance, but the rebuild reaches 0.48 mm past the STL in one place), and most of tier D.

**Failed to run:** end-cap-drain. On SolidCraft 0.67 the run ends with "Fit Curves to Section … projects to nothing on this sketch plane". The routes' check sections the rebuilt body on a plane tilted 30° about Y; the plugin decides whether the plane crosses the body from the body's axis-aligned box, which a tilted plane can pass while missing the body. SolidCraft refuses the empty section, and a refused command ends a plugin's run (SolidCraft #25682). On 0.59.0 the body built at that point reached the plane. The fix is the plugin's: #48.

**On hold for SolidCraft fixes:** none.

**Offline** (the plugin's own tester, no SolidCraft, `golden/offline_score.py`): 112 goldens scored, mean 3.25% of the surface off, 94 fit both ways (under 0.1%). The last committed run (110 goldens, before #54's rule) had a mean of 4.29%.

**The tester against SolidCraft** (`golden/tester_check.py`): 100.000% of 333,739 points agree on all 91 matching goldens (84 at 0.14.0), none below 99.9%.

## Your real-world STLs

Rebuilt by 0.28.0 on SolidCraft 0.67.1, 19 Dec. "Off" is measured both ways: the largest of the STL's area beyond tolerance, the area whose test points the solid gets wrong, the volume the two don't share, and (from #40) the area the rebuild adds beyond tolerance. It is given for the designer tree and the routes, and the nearer one is kept. "Long" counts the sketch dimensions with more than 2 decimal places.

| STL | Kept | Off: designer / routes | Features | Long | Change since 0.17.6 |
| --- | --- | --- | --- | --- | --- |
| second_box | routes | 73% / 13.8% | 27 | 481 of 1,428 | further off on SolidCraft 0.60+ (SolidCraft #34571); 11 of 12 flex tests pass |
| 18 DP | routes | 100% / 12.2% | 43 | 610 of 1,438 | same solid as on 0.67.1; the higher share is #40's measure |
| 20mm | routes | 50% / 10.0% | 55 | 1,006 of 1,586 | same solid; #40's measure |
| Extruder Cable Holder MK3 | routes, within tolerance | 100% / 0% | 2 | 5 of 49 | same |
| Dyson V7 wall mount | routes | 53% / 1.9% | 24 | 441 of 758 | nearer (2.6%) |
| perno stond | routes | 100% / 8.9% | 13 | 71 of 152 | same solid; #40's measure |
| HYDRO_4 | **designer**: revolves, patterns and a Draft | 0.5% / 1.6% | 10 | 2 of 55 | designer tree kept, from the routes (#41, #42) |
| HYDRO_5 | routes, within tolerance | 72% / 0.1% | 6 | 1 of 16 | same |
| HYDRO_6_1 | routes | 6.4% / 4.0% | 8 | 31 of 237 | designer tree nearer (9.8%) |
| HYDRO_1 | **designer**, 4 gaps | 22% / 67% | 14 | 0 of 59 | designer tree kept, from the routes (#61) |
| Nut, Nut3 | routes | 100% / 85%; 100% / 32% | 8, 19 | 0 | same |
| 3-Way Planting Module | designer, mostly gaps | 100% / 100% | 1 | 0 of 3 | same |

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
| #28744 | A shell added with `timeline.add` keeps its face pick as a fixed point | **Fixed**, released in 0.67.0 | The five shelled goldens are off hold (0.28.0) |
| #34571 | Fit Curves to Section leaves a filleted solid's corner arcs ~0.000125 mm short of its lines (0.60–0.67.1) | Open | second_box 7.3% → 13.8% off; #48 part 2 reruns the board when it is fixed |
