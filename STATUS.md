# STL Rebuild plugin: status and priorities

As of 2026-12-03. A copy of the shared status doc, kept in step with it.

## Summary

Phases 0, 1 and 3 are essentially done; Phase 2 has just started; Phases 4 to 8 are not started. The plugin (v0.8.0 on SolidCraft 0.54.0) rebuilds **75 of 80** golden test parts within tolerance, and **19 of the 20** blend-heavy parts.

- **Done today:** turned parts now read their profile from the STL's faces (WP2.3, first cut). HYDRO_4's worst error fell from 5.7 mm to 2.5 mm, HYDRO_5 is back within tolerance, and HYDRO_6_1 went from 38% of its vertices beyond tolerance to 1%, HYDRO_4 from 9.9% to 0.2%, and the Dyson mount from 13% to 4.5%.
- **Biggest gap:** real-world parts. 2 of the 12 user STLs fully meet tolerance; the HYDRO parts need multi-ring turned profiles and tilted axes.
- **Pushed:** up to db3731b; the HYDRO_4 and Dyson work and a note on second_box are three local commits.

## Priority key

| Priority | Meaning |
| --- | --- |
| P1 | Do next: directly improves your real-world STLs or unblocks other work |
| P2 | Important: needed to pass a phase gate or for robustness |
| P3 | Valuable, but can wait until P1 and P2 are done |
| P4 | Later or optional: polish, or outside v1's scope |

## Work packages: done vs to do

Every work package in PLAN.md with its status and priority; 10 are done, 6 partly done and 15 not started. Sorted by phase.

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
| 3 | WP3.4 | Blend builder on the turned route | Not started | P1 |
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
| 8 | WP8.2 | Report panel in SolidCraft | Not started | P4 |
| 8 | WP8.3 | Leftover regions listed, optional verdict | Not started | P4 |

## Your real-world STLs

2 of 12 are rebuilt within tolerance (0.05 mm); 3 are refused. Latest runs, worst first by share of the STL's vertices beyond tolerance.

| STL | Route | Result | Vertices beyond tolerance | Worst deviation (mm) | What it needs | Priority |
| --- | --- | --- | --- | --- | --- | --- |
| HYDRO_1 | none | refused | – | – | Revolves about tilted axes (three 45° branches) | P2 |
| Nut | none | refused | – | – | Threads (out of v1's scope) | P4 |
| Nut3 | none | refused | – | – | Too complex for v1 (476 faces) | P4 |
| second_box | sides | outside | 73% | 7.69 | A slab the kernel won't join (vertices 1e-5 mm apart); retrying it trips SolidCraft's command result size limit | P3 |
| perno stond | sides | outside | 61% | 1.64 | Blends on an over-split mesh | P2 |
| 18 DP | sides | outside | 41% | 8.30 | Side features, residual loop | P3 |
| 20mm | sides | outside | 37% | 6.32 | Side features, residual loop | P3 |
| Dyson V7 wall mount | sides | outside | 4.5% | 4.63 | Rounded corners and edges the rebuild leaves sharp | P2 |
| HYDRO_6_1 | turned | outside | 1% | 2.60 | Three lugs and small windows near the top | P2 |
| HYDRO_4 | turned | outside | 0.2% | 0.80 | Small rounds at the slot ends and spoke edges | P3 |
| HYDRO_5 | turned | within | 0% | 0.008 | – |  |
| Extruder Cable Holder MK3 | features | within | 0% | 0.011 | – |  |

HYDRO_6_1 revolves its exact rings and joins them with its own sections across the axis. HYDRO_4 now builds both its lug sets, cuts its three slots and adds its four bottom spokes. The tolerance check got stricter today (a flat STL facet no longer counts as curved), so the rebuild-side shares rose a little on the other parts with no change in their geometry.

## Recommended next steps

The P1 items first, in this order; each is roughly one session.

1. **Push the three local commits** when you say so (goldens 75 of 80, user STLs checked).
2. **WP8.1, the side-built STLs (P1):** classify the off regions of second_box, perno stond, 18 DP, 20mm and Dyson, and fix what the phases cover; second_box (73%) and perno stond first; perno stond is a mesh-modeller export, which needs fitting at your tolerance rather than to exact surfaces.
3. **WP3.4, blends on the turned route (P2):** turned profiles' fillets and chamfers become features (editability more than accuracy now).
4. **Then the P2 items:** WP2.1/2.2 (exact outlines from faces, keyed-pulley), turned features about tilted axes (HYDRO_1), blend order rules, draft and shell (drafted-boss, enclosure-lid), and the residual loop.
