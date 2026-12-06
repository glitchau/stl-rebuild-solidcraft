# STL Rebuild plugin: status and priorities

As of 2026-12-06. A copy of the shared status doc, kept in step with it.

## Summary
Phases 0, 1 and 3 are essentially done; Phase 2 has just started; Phases 4 to 8 are not started. The plugin (v0.8.0, now on SolidCraft **0.56.0**) rebuilds **71 of 80** golden test parts within tolerance, and **16 of the 20** blend-heavy parts.

- **Done today:** switched to SolidCraft 0.56.0. It now refuses a hole started off a face and returned a list of second_box's edges too big for a plugin, so the plugin puts each hole's start on the face and skips listing more than 2,800 edges. second_box went from 73% of its vertices beyond tolerance to 46.5%.
- **Regressions found:** a full golden run gives 71 of 80, not 75. The 75 came from partial runs. Three blend parts broke at the variable-rounds commit and keyed-shaft at the lug-and-slot commit, on 0.54.0 too. arch-rack now needs 1.06e11 fuel, just over the 1e11 cap.
- **Biggest gap:** real-world parts. 2 of the 12 user STLs fully meet tolerance; the HYDRO parts need multi-ring turned profiles and tilted axes.
- **Pushed:** up to db3731b; four local commits plus today's are not pushed.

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
2 of 12 are rebuilt within tolerance (0.05 mm); 3 are refused. Latest runs (SolidCraft 0.56.0, 6 Dec), worst first by share of the STL's vertices beyond tolerance.

| STL | Route | Result | Vertices beyond tolerance | Worst deviation (mm) | What it needs | Priority |
| --- | --- | --- | --- | --- | --- | --- |
| HYDRO_1 | none | refused | – | – | Revolves about tilted axes (three 45° branches) | P2 |
| Nut | none | refused | – | – | Threads (out of v1's scope) | P4 |
| Nut3 | none | refused | – | – | Too complex for v1 (476 faces) | P4 |
| perno stond | sides | outside | 54.5% | 0.82 | Blends on an over-split mesh | P2 |
| second_box | sides | outside | 46.5% | 3.00 | A slab the kernel won't join; now 446 s | P3 |
| 18 DP | sides | outside | 39% | 3.45 | Side features, residual loop | P3 |
| 20mm | sides | outside | 37% | 4.48 | Side features, residual loop | P3 |
| Dyson V7 wall mount | sides | outside | 4.4% | 1.11 | Rounded corners and edges the rebuild leaves sharp | P2 |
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
| #24816 / PR #25116 | File field with Browse… | PR reworked as a `file` control; one check fails (`tr` → `tr_by_id` in `controls.rs`) | Needed so `rebuild` can pick an STL from a dialog |

## Recommended next steps
The P1 items first, in this order; each is roughly one session.

1. **Fix the golden regressions:** the three blend parts that broke at the variable-rounds commit, and keyed-shaft at the lug-and-slot commit. That gets the goldens back to 75 of 80.
2. **Fix the failing check on PR #25116** (`tr` → `tr_by_id`, two lines) so the file picker can merge.
3. **WP8.1, the side-built STLs (P1):** classify the off regions of perno stond, second_box, 18 DP, 20mm and Dyson, and fix what the phases cover.
4. **WP3.4, blends on the turned route (P1).**
5. **Then the P2 items:** WP2.1/2.2, tilted axes (HYDRO_1), blend order rules, draft and shell, the residual loop, and arch-rack's fuel (1.06e11 against the 1e11 cap).
