# STL Rebuild plugin: status and priorities

As of 2026-12-08. A copy of the shared status doc, kept in step with it.

## Summary
Phases 0, 1 and 3 are essentially done; Phase 4 (the Program and one builder) is under way, and Phase 2 resumes after it. The plugin (v0.8.0, now on SolidCraft **0.57.0**) rebuilds **82 of 96** golden test parts within tolerance (75 of the first 80, 7 of the 16 new tier C parts), and **19 of the 20** blend-heavy parts. Of the 12 real-world STLs, 2 are within tolerance; none is refused any more.

- **No refusals: done (decision 161).** A part no route reads is now built from stacked sections, with notes on what is still off: HYDRO_1 (47.8% of its surface off), Nut (33.0%) and Nut3 (24.8%) return bodies, as does the golden drafted-boss. Every golden and user STL now returns a body.
- **Fuel raised to 3 × 10^11 (decision 161, at your request).** Installing asks you to allow the extra fuel (SolidCraft can approve up to 10^13); no setting needs changing. A work budget stops optional trials at 2.25e11, so a run always ends with a body. arch-rack is back to 0.53% of its surface off and Dyson to 0.89 mm; nothing uses more than 1.07e11.
- **One builder for every route (decisions 167, 168):** every feature the plugin makes (extrudes, slabs, side additions and trims, holes, fillets, chamfers, revolves, patterns) is now planned as a Program feature and made by one builder, which also logs the Program of what it made. A pure refactor: all 96 goldens and all 12 of your STLs give exactly the same results as before. Next: one shared set of snapped coordinates across features (measured, as it changes numbers), then `build` taking a Program (WP4.3).
- **Program schema (decision 166):** the feature tree as data, `stl-rebuild.program/1`: extrudes (including pockets, side extrudes and trims), revolves, holes with counterbores, countersinks, drill points and patterns, fillets and chamfers, with parameters and expressions. Checked, with a JSON schema and round-trip tests. The builder now runs it (decisions 167, 168).
- **Golden tier C frozen (decision 165):** 16 new test parts for the features the plugin can't rebuild yet (draft, shell, hole stacks, threads, patterns, mirror, grooves, keyway, side step, boss on a slope). 7 match (as plain extrudes and holes); drafts, shells with bosses, hole stacks and threads are off, as expected. Two of them ended without a body; the slab fallback now builds safely, so every golden returns one.
- **Outlines on the STL's walls (decision 163):** each line and arc of an outline can now be put on the exact plane or cylinder wall it lies along, with corners where the walls meet. It's geometrically right (circles at their exact radius; one Dyson arc end corrected by 0.8 mm), and the goldens are unchanged. But the side-built STLs got no closer (Dyson 1.0% → 1.2–2.1%): the side route's add-and-trim trials flip on small outline changes. Off for now. WP2.4 turned out to have almost no cases (decision 164), so item 3 is paused until Phase 4 and golden tier C is next.
- **Outlines from faces, first step (decision 162):** the plugin can now cut the STL itself into exact closed outlines (no gaps, no host calls). Used in place of SolidCraft's fitted sections it made four of the side-built STLs worse, so it stays off until the face-model outlines (WP2.2) build on it. Results are unchanged.
- **Measure by area: done (decision 160).** Every check now reports the share of the STL's surface beyond tolerance, over every region: 20mm 8.5%, second_box 7.4%, 18 DP 6.1%, perno stond 3.8%, Dyson 1.0%, HYDRO_6_1 0.7%. Goldens: mean 0.013%, worst 0.70%.
- **Where to go next (7 Dec, decision 159):** read every outline from the face model (WP2.1, WP2.2, WP2.4). The per-STL fixes of 6 Dec have stopped paying: the last round changed no result. The full order is under "Priorities" below and in PLAN.md D0.
- **Measured by area, the side-built STLs are closer than they looked:** perno stond has 37.9% of its vertices beyond tolerance but only 3.8% of its surface. Vertices overweight finely tessellated blends, and a reply lists only the 10 largest regions. The targets are now by area (< 2% of the surface, worst < 1 mm, for parts built from several sides).
- **SolidCraft 0.57.0 (6 Dec, decision 158):** switched; plugin tests pass, goldens and all 12 real-world STLs give exactly the 0.56.0 results. Its coplanar-join fix covers a single displaced corner; 3 of 30 cases with every corner slightly off still fail.
- **SolidCraft requests posted on GitHub (7 Dec):** six feature requests (#27920–#27925: in-run fuel usage, checkpoints kept after a restore, sections as curves, point-to-surface distances, trimmed profile boundaries, feature suppression in variants) and updates on #22139, #25682, #25866, #26185 and #22706. From now on every SolidCraft issue found is posted. Bug candidates wait for a reproduction built from scratch; the shared doc lists them.
- **Scope (decision 157):** any single part, never assemblies; the goldens and the real-world STLs are examples only. A part the plugin can't fully convert is to be built as far as it goes, with notes on what is still wrong.
- **Pushed:** up to 3321a8f; decisions 157–168 are local (and tier C's commit in the goldens submodule).

## Priorities
The plugin's next work, in order. P1 items are each one to three sessions.

| # | Priority | Work | Size | Done when |
| --- | --- | --- | --- | --- |
| 1 | Done | **Measure by area** (decision 160): total area beyond tolerance and its share of the STL's surface, over every region | S | CSV and golden report carry it; targets restated by area |
| 2 | Done | **No refusals** (decision 161): best partial build plus notes for every refusal; a work budget that keeps the best build before the fuel cap; risky commands only as trials | M | HYDRO_1, Nut, Nut3, drafted-boss and arch-rack each return a body and notes; no run ends without a body |
| 3 | Paused | **Outlines from faces** (WP2.1, WP2.2, WP2.4). Native cut (162) and wall snapping (163) built and measured, both off; WP2.4 has almost no cases (164). Resumes after Phase 4 | M + M + S | enclosure-lid's base 80 × 50, keyed-pulley matches, curved walls no longer stair steps, less fuel per part, side-built STLs' area share down |
| 4 | Done | **Golden tier C** (decision 165): 16 feature-type parts frozen; 7 match | S–M | 16 parts frozen, results reported |
| 5 | P2 (started) | **Program and one builder** (Phase 4): schema (decision 166) and builder (decisions 167, 168) done, goldens and your STLs unchanged; next the shared coordinates, then `build` takes a Program | L | Goldens unchanged; `build` takes a program |
| 6 | P2 | **New feature types:** draft, shell, hole stacks, side features, tilted axes | L | drafted-boss and enclosure-lid match; tier C ≥ 75%; HYDRO_1's branches built |
| 7 | P2 | **Residual loop** (Phase 7) | L | Real-world STLs' area beyond tolerance halved |
| 8 | P2 | **Blend order** (WP3.2) and the turned route's leftovers (HYDRO_6_1) | M | As in the plan |
| 9 | P2 | **Speed** | M | second_box under 120 s (450 s today) |

After each P1 or P2 item, all 12 real-world STLs are rerun and compared by area; there are no more fixes aimed at one STL. Targets: under 2% of the surface beyond tolerance and worst deviation under 1 mm for parts built from several sides, under 0.5% for turned parts.

Upstream SolidCraft work (six feature requests, five updates to open issues, two unconfirmed bugs, each checked on 0.57.0 and written to paste into GitHub) is kept in a separate shared doc, "SolidCraft: bugs and improvements to file on GitHub". The six requests and five updates were posted on 7 Dec; the two bug candidates wait for a reproduction built from scratch.

## Priority key

| Priority | Meaning |
| --- | --- |
| P1 | Do next: directly improves your real-world STLs or unblocks other work |
| P2 | Important: needed to pass a phase gate or for robustness |
| P3 | Valuable, but can wait until P1 and P2 are done |
| P4 | Later or optional: polish, or outside v1's scope |

## Work packages: done vs to do

Every work package in PLAN.md with its status and priority; 14 are done, 8 partly done and 12 not started. Sorted by phase.

| Phase | WP | What | Status | Priority |
| --- | --- | --- | --- | --- |
| 0 | WP0.1 | Use the newest SolidCraft (now 0.57.0) | Done |  |
| 0 | WP0.2 | Safe trial for any feature | Done |  |
| 0 | WP0.3 | Check v2 (exact distances, percentiles, regions) | Done |  |
| 0 | WP0.4 | Metrics v2 and the user-STL harness | Done |  |
| 0 | new | Measure by area: total area beyond tolerance and its share of the surface | Done |  |
| 0 | WP0.5 | Code health (thresholds module, typed refusals) | Partly done | P4 |
| 0 | WP0.6 | rail-frame as a feature tree | Done |  |
| 0 | WP0.7 | Fillets on every route | Done |  |
| 1 | WP1.1 | Face model: faces, surfaces, edges, corners | Done |  |
| 1 | WP1.2 | Face model in `analyse` | Done |  |
| 1 | WP1.3 | Speed and memory | Partly done | P4 |
| 2 | WP2.1 | 2.5D sections from wall faces (exact outlines): native cut and wall snapping built, both off (decisions 162, 163); paused until Phase 4 | Partly done | P2 |
| 2 | WP2.2 | Other sides from faces (keyed-pulley's keyway, curved side walls); paused until Phase 4 | Not started | P2 |
| 2 | WP2.3 | Turned profile from faces: done for one ring and for rings joined by spokes; left: HYDRO_6_1's lugs and windows | Partly done | P2 |
| 2 | WP2.4 | Sharp levels (rounds no longer split slabs; fewer tiny levels): measured, almost no cases (decision 164); paused until Phase 4 | Not started | P2 |
| 3 | WP3.1 | Blend recognition (fillets, chamfers, variable, setbacks) | Done |  |
| 3 | WP3.2 | Blend order: rules R2–R7 and trials where ambiguous | Partly done | P2 |
| 3 | WP3.3 | Blend builder: `fit: reduce` in the fallback ladder | Partly done | P3 |
| 3 | WP3.4 | Blend builder on the turned route | Done |  |
| 3 | WP3.5 | Golden tier B: 20 blend parts | Done |  |
| 4 | WP4.1–4.3 | Program (feature IR) and one builder: schema (166) and builder (167, 168) done; left: the coordinate lattice and WP4.3 (build takes a Program) | Partly done | P2 |
| 5 | WP5.1–5.3 | Design intent: named dimensions, patterns, snapping | Not started | P3 |
| 6 | new | Golden tier C: 16 feature-type parts (draft, shell, holes, threads, patterns, side features) | Done |  |
| 6 | WP6.1 | Draft and taper (drafted-boss) | Not started | P2 |
| 6 | WP6.2 | Shell (enclosure-lid) | Not started | P2 |
| 6 | WP6.3 | Hole stacks and drill points (threads stay P4: Nut) | Not started | P2 |
| 6 | WP6.4 | Side features: slots, keyways, ribs (arch-rack) | Not started | P2 |
| 6 | WP6.5 | Revolved cuts on prisms (hex-cone-chamfer) | Not started | P3 |
| 6 | new | Turned features about tilted axes (HYDRO_1's branches) | Not started | P2 |
| 7 | WP7.1–7.3 | Residual loop: candidates, pruning, budget | Not started | P2 |
| 8 | WP8.1 | Your STLs: re-measured by area after each item (no per-STL fixes) | Partly done | P2 |
| 8 | new | No refusals: build what it can, note what is still wrong (decisions 157, 161) | Done |  |
| 8 | WP8.2 | Report panel in SolidCraft | Not started | P4 |
| 8 | WP8.3 | Leftover regions listed, optional verdict | Not started | P4 |

## Your real-world STLs
2 of 12 are rebuilt within tolerance (0.05 mm); none is refused. Latest runs on SolidCraft 0.57.0 (7 Dec), with fuel 3e11. Sorted worst first by the area of the STL's surface beyond tolerance; "≥" where a reply lists only the 10 largest regions, so the true area is larger.

| STL | Route | Result | Area beyond tolerance | Vertices beyond tolerance | Worst deviation (mm) | What it needs | Priority |
| --- | --- | --- | --- | --- | --- | --- | --- |
| HYDRO_1 | sections | partial | 47.8% | – | 5.60 | Revolves about tilted axes (three 45° branches) | P2 |
| Nut | sections | partial | 33.0% | – | 2.44 | Threads stay out of v1's scope | P4 |
| Nut3 | sections | partial | 24.8% | – | 0.56 | Outlines from faces (476 faces) | P1 |
| second_box | sides | outside | 7.4% | 46.3% | 3.00 | Long wall bands beside its pockets: outlines from faces | P1 |
| 20mm | sides | outside | 8.5% | 35.1% | 4.48 | Curved walls as stair steps; its Z side doesn't fully read and runs out of fuel: outlines from faces, sharp levels | P1 |
| 18 DP | sides | outside | 6.1% | 34.3% | 4.00 | Its R20 arc wall as stair steps: outlines from faces; then side features | P1 |
| perno stond | sides | outside | 3.8% | 37.9% | 0.86 | Its two corner rounds at the full round's ends | P2 |
| Dyson V7 wall mount | sides | outside | 1.0% | 7.2% | 0.89 | Blends SolidCraft refuses (R3 on a thin lip, R1.5, a chamfer) | P3 |
| HYDRO_6_1 | turned | outside | 0.7% | 1.0% | 2.60 | Three lugs and small windows near the top | P2 |
| HYDRO_4 | turned | outside | 0% | 0.2% | 0.50 | Small rounds at the slot ends and spoke edges (single vertices) | P3 |
| HYDRO_5 | turned | within | 0% | 0% | 0.005 | – |  |
| Extruder Cable Holder MK3 | features | within | 0% | 0% | 0.004 | – |  |

## Upstream SolidCraft issues
Rechecked 7 Dec by rerunning each issue's reproduction on SolidCraft 0.57.0 (released 6 Dec); the plugin now builds against it. The comments to post and six new feature requests are in the separate issues doc.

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
