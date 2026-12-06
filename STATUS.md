# STL Rebuild plugin: status and priorities

As of 2026-12-06. A copy of the shared status doc, kept in step with it.

## Summary
Phases 0, 1 and 3 are essentially done; Phase 2 has just started; Phases 4 to 8 are not started. The plugin (v0.8.0, now on SolidCraft **0.56.0**) rebuilds **75 of 80** golden test parts within tolerance, and **19 of the 20** blend-heavy parts.

- **Done today:** switched to SolidCraft 0.56.0. It now refuses a hole started off a face and returned a list of second_box's edges too big for a plugin, so the plugin puts each hole's start on the face and skips listing more than 2,800 edges. second_box went from 73% of its vertices beyond tolerance to 46.5%.
- **Regressions fixed (6 Dec):** the full golden run had dropped to 71 of 80. Three blend parts broke when chamfers carried round rounded corners stopped being recognised, and keyed-shaft when its keyway was cut as a turned slot. Both are fixed, and outline trims now stay clear of curved surfaces, which also helped keyed-pulley. arch-rack sits right at the 1e11 fuel cap (about 1.06e11).
- **Biggest gap:** real-world parts. 2 of the 12 user STLs fully meet tolerance; the HYDRO parts need multi-ring turned profiles and tilted axes.
- **WP8.1 continued (6 Dec):** the side route's base is the union of its sections (decision 154); a side's trims are checked against the exact change (155: 18 DP's arc wall), and read the union of the slab's sections with finer arcs (156: perno stond's full round). Vertices beyond tolerance: perno 54.6% → 37.9%, 18 DP 38.8% → 34.3%, 20mm 37% → 35.1%. Dyson moved the other way (4.5% → 7.25%, over its < 5% target) because a different main side now builds first. Goldens unchanged at 75 of 80.
- **Scope (decision 157):** any single part, never assemblies; the goldens and your STLs are examples only. A part the plugin can't fully convert is to be built as far as it goes, with notes on what is still wrong. Also this round: section gaps at small corner rounds bridged, an empty slab no longer taken as the base, and a main side that only partly reads tried last (20mm had run out of fuel on it). Results unchanged.
- **Pushed:** up to 3321a8f; decision 157 is local.

## Priority key

| Priority | Meaning |
| --- | --- |
| P1 | Do next: directly improves your real-world STLs or unblocks other work |
| P2 | Important: needed to pass a phase gate or for robustness |
| P3 | Valuable, but can wait until P1 and P2 are done |
| P4 | Later or optional: polish, or outside v1's scope |

## Work packages: done vs to do

Every work package in PLAN.md with its status and priority; 10 are done, 6 partly done and 16 not started. Sorted by phase.

| Phase | WP | What | Status | Priority |
| --- | --- | --- | --- | --- |
| 0 | WP0.1 | Use the newest SolidCraft (now 0.54.0) | Done |  |
| 0 | WP0.2 | Safe trial for any feature | Done |  |
| 0 | WP0.3 | Check v2 (exact distances, percentiles, regions) | Done |  |
| 0 | WP0.4 | Metrics v2 and the user-STL harness | Done |  |
| 0 | WP0.5 | Code health (thresholds module, typed refusals) | Partly done | P4 |
| 0 | WP0.6 | rail-frame as a feature tree | Done |  |
| 0 | WP0.7 | Fillets on every route | Done |  |
| 1 | WP1.1 | Face model: faces, surfaces, edges, corners | Done |  |
| 1 | WP1.2 | Face model in `analyse` | Done |  |
| 1 | WP1.3 | Speed and memory | Partly done | P4 |
| 2 | WP2.1 | 2.5D sections from wall faces (exact outlines) | Not started | P2 |
| 2 | WP2.2 | Other sides from faces (keyed-pulley's keyway) | Not started | P2 |
| 2 | WP2.3 | Turned profile from faces: done for one ring and for rings joined by spokes; left: meshes that break the face model (HYDRO_5) | Partly done | P1 |
| 2 | WP2.4 | Sharp levels (rounds no longer split slabs) | Not started | P3 |
| 3 | WP3.1 | Blend recognition (fillets, chamfers, variable, setbacks) | Done |  |
| 3 | WP3.2 | Blend order: rules R2–R7 and trials where ambiguous | Partly done | P2 |
| 3 | WP3.3 | Blend builder: `fit: reduce` in the fallback ladder | Partly done | P3 |
| 3 | WP3.4 | Blend builder on the turned route | Done | P1 |
| 3 | WP3.5 | Golden tier B: 20 blend parts | Done |  |
| 4 | WP4.1–4.3 | Program (feature IR) and one builder | Not started | P3 |
| 5 | WP5.1–5.3 | Design intent: named dimensions, patterns, snapping | Not started | P3 |
| 6 | WP6.1 | Draft and taper (drafted-boss) | Not started | P2 |
| 6 | WP6.2 | Shell (enclosure-lid) | Not started | P2 |
| 6 | WP6.3 | Hole stacks, drill points, threads (Nut) | Not started | P4 |
| 6 | WP6.4 | Side features: slots, keyways, ribs (arch-rack) | Not started | P2 |
| 6 | WP6.5 | Revolved cuts on prisms (hex-cone-chamfer) | Not started | P3 |
| 6 | new | Turned features about tilted axes (HYDRO_1's branches) | Not started | P2 |
| 7 | WP7.1–7.3 | Residual loop: candidates, pruning, budget | Not started | P2 |
| 8 | WP8.1 | Your STLs: classify what is off, hit the targets | Partly done | P1 |
| 8 | new | No refusals: build what it can, note what is still wrong (decision 157) | Not started | P1 |
| 8 | WP8.2 | Report panel in SolidCraft | Not started | P4 |
| 8 | WP8.3 | Leftover regions listed, optional verdict | Not started | P4 |

## Your real-world STLs
2 of 12 are rebuilt within tolerance (0.05 mm); 3 are refused. Latest runs (SolidCraft 0.56.0, 6 Dec), worst first by share of the STL's vertices beyond tolerance.

| STL | Route | Result | Vertices beyond tolerance | Worst deviation (mm) | What it needs | Priority |
| --- | --- | --- | --- | --- | --- | --- |
| HYDRO_1 | none | refused | – | – | Revolves about tilted axes (three 45° branches) | P2 |
| Nut | none | refused | – | – | Threads (out of v1's scope) | P4 |
| Nut3 | none | refused | – | – | Too complex for v1 (476 faces) | P4 |
| second_box | sides | outside | 46.3% | 3.00 | A slab the kernel won't join | P3 |
| perno stond | sides | outside | 37.9% | 0.86 | Its two corner rounds at the full round's ends | P2 |
| 20mm | sides | outside | 35.1% | 4.48 | Curved walls as stair steps: its Z side doesn't fully read (slab 31) and costs more than the fuel cap | P3 |
| 18 DP | sides | outside | 34.3% | 4.00 | Side features, residual loop | P3 |
| Dyson V7 wall mount | sides | outside | 7.25% | 0.89 | Blends SolidCraft refuses (R3 on a thin lip, R1.5, a chamfer); X is the right main side (420 mm² off vs Z's 3,378) | P3 |
| HYDRO_6_1 | turned | outside | 1% | 2.60 | Three lugs and small windows near the top | P2 |
| HYDRO_4 | turned | outside | 0.2% | 0.50 | Small rounds at the slot ends and spoke edges | P3 |
| HYDRO_5 | turned | within | 0% | 0.005 | – |  |
| Extruder Cable Holder MK3 | features | within | 0% | 0.004 | – |  |

## Upstream SolidCraft issues
Rechecked 2026-12-06 by rerunning each issue's reproduction on SolidCraft 0.56.0 (pre-release, 5 Dec; 0.55.0 is the latest stable). The plugin now builds against 0.56.0.

| Issue | What | State on 0.56.0 | Effect on the plugin |
| --- | --- | --- | --- |
| #24815 | `timeline.add`/`suppress` of a failing feature ended the run | Fixed (in 0.54.0) | Trial features via `timeline.add` work; already used |
| #26188 | Auto Constrain rounds dimensions to 6 decimals | **Fixed** (PR #26191) | Snapped sketches keep full precision |
| #26189 | A finished run doesn't report its fuel | **Fixed** (PR #26305) | `tools/rebuild.py` prints the fuel used; no debug zips needed |
| #26186 | `component.links` refused from a read entry | **Fixed** (PR #26212) | Not this plugin (the section-library plugin) |
| #25866 | Reply over 1 MiB ends the run | **Partly:** the error names the command and its size; still ends the run (claimed) | Plugin guards `model.edges` (2,800 edges) |
| #25682 | Any command SolidCraft refuses ends the run | Open, no replies; unchanged | Blocks safe fillet/chamfer/shell trials and `model.mesh` fallbacks |
| #22706 | `model.mesh` 16,384-triangle cap | Open; unchanged | `rebuild-mesh` still limited to small meshes |
| #25864 | `model.mesh` triangle count jumps ~3× | Open; unchanged | Keep the cautious refine steps |
| #22139 | Coplanar joins fail `certified_vertex_gaps` | Open; unchanged; fix PR #26521 open | Loose-sketch retry stays |
| #2963 | Cut leaves a zero-thickness sheet | Open; unchanged | Keep the 0.05 mm clearance |
| #26185 | A panic's message and earlier log lines are lost | Open; unchanged | Debugging needs the refused-name trick |
| #26187 | `files.read-file` has no offset/length | Claimed, no fix yet | STLs over 1 MiB need the folder field |
| #24816 / PR #25116 | File field with Browse… | PR reworked as a `file` control; the `tr_by_id` fix is committed | Needed so `rebuild` can pick an STL from a dialog |

## Recommended next steps
The P1 items first, in this order; each is roughly one session.

1. **No refusals (P1, decision 157):** replace each refusal (no route fits, too many levels, no side builds, open surface) with the best partial build and notes on what is still wrong; HYDRO_1, Nut, Nut3 and golden drafted-boss are refused today.
2. **WP8.1 continued (P1):** 20mm's Z side (its last open slab, and fewer tiny levels so it fits the fuel cap), then second_box's long wall bands.
3. **Then the P2 items:** WP2.1/2.2, tilted axes (HYDRO_1), blend order rules, draft and shell, the residual loop, and arch-rack's fuel (1.06e11 against the 1e11 cap).
