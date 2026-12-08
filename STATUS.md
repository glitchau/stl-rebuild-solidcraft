# STL Rebuild plugin: status and priorities

As of 2026-12-08 (after M1a). A copy of the shared status doc, kept in step with it. The design is [DESIGN.md](DESIGN.md); decisions are in [DECISIONS.md](DECISIONS.md); SolidCraft's limits are in [docs/solidcraft-notes.md](docs/solidcraft-notes.md).

## Summary

The plugin now builds the feature tree a person would have drawn, recognised from the STL's faces (milestone M1a, done 8 Dec). Nothing is sliced: what it can't recognise is left out of the solid and listed as a gap.

- **What M1a added:** each face's boundary loops and exact edges; the sharp model (blends taken out); recognisers for extrusions (base, bosses, pockets, steps, slots, through cuts) and holes (counterbore, countersink, drill point); tree assembly (fewest features, designer order, key sizes named, patterns of three or more); the builder's taper, up-to-face and two-sided extents, named sketch dimensions, feature patterns and mirror; `rebuild`, `rebuild-mesh` and `analyse` on the new pipeline; `build` takes a Program; replies list `gaps` and the `program`; new help text, agent skill and Assistant prompt. The old routes run only with `legacy_routes: true`.
- **Goldens (SolidCraft 0.58.1):** no slab, section, trim or addition features on any part (G1); tree similarity 0.802 on the 74 parts built by extrusion (target 0.8; it was 0.675); 71.4% of named dimensions recovered (was 41.6%); every sketch fully defined. Shape match fell from 82 to 71 of 96, because unrecognised regions are now gaps instead of slabs.
- **Your STLs:** 18 DP, 20mm, second_box and the cable holder come out as designer trees (base, cuts, holes, fillets, chamfers) explaining 61–86% of their surface, with the rest listed as gaps. The Dyson mount (cones and freeform blends) and perno stond (a turned part) are almost all gaps; the turned and threaded parts wait for M2–M4.
- **Decisions 185–196** are logged. You confirmed both open ones on 2026-12-08: 187 (a tie in feature count goes to the tree that draws less, then to cutting, refining 172 after your note that accuracy to the original matters most) and 190 (an unrecognised rounded corner is taken out and listed as a gap, leaving the corner sharp, rather than giving no body at all).
- **Next: M1b:** patterns and mirror beyond holes and simple copies, shell, draft and taper, named key dimensions in every sketch; then turned parts (M2).

## Milestones

| Milestone | What | Status |
| --- | --- | --- |
| M0 | Design, decisions; old documents removed | Done |
| M1a | Prismatic core: sharp model, extrusion and hole recognition, tree assembly; `build` takes a Program; old routes behind `legacy_routes`; tree gates in the golden runner | Done 8 Dec |
| M1b | Patterns and mirror, shell, draft, named key dimensions | Next |
| M2 | Turned parts from faces (HYDRO_4, HYDRO_5, HYDRO_6_1) | Not started |
| M3 | Multi-axis parts (HYDRO_1) | Not started |
| M4 | Modelled threads (Nut, Nut3) | Not started |
| M5 | Loft and sweep | Not started |

## The gates (goldens, SolidCraft 0.58.1, 8 Dec)

| Gate | Target | M1a | Retired design |
| --- | --- | --- | --- |
| G1 no slab, section, trim or addition features | None | Holds on 96 of 96 | Failed on all |
| G2 tree similarity | 0.85 (M1a: 0.8 on the 74 built by extrusion) | 0.802 (0.677 on all 96) | 0.675 |
| G3 at most 1.5× the original's features | Every part | 94 of 96 | |
| G4 geometry (a match, or with gaps no extra material) | Every part | 85 of 96 | |
| G5 named key dimensions | 70% | 71.4% | 41.6% |
| G6 sketches fully defined | All | All | |
| G7 flex test | All | 87 of 96 parts | |
| Shape match (0.05 mm, 0.1% volume) | one column | 71 of 96 | 82 of 96 |

## Your real-world STLs (8 Dec, plugin 0.9.0)

The share is of the STL's surface explained by features; the rest is listed as gaps and left out of the solid.

| STL | Features | Explained | Gaps | Retired design | Milestone |
| --- | --- | --- | --- | --- | --- |
| second_box | 17: base, 13 cuts, a pattern, a fillet, a chamfer | 64% | 8 (its interior) | 73 | M1a |
| 18 DP | 13: base, 8 cuts, 3 fillets, a chamfer | 86% | 18 small | 47 | M1a |
| 20mm | 17: base, 11 cuts, a hole, 3 fillets, a chamfer | 65% | 17 | 54 | M1a |
| Extruder Cable Holder MK3 | 9: 3 extrudes, 3 cuts, 3 fillets | 61% | 5 | 2 | M1a |
| Dyson V7 wall mount | 2 | 0% | 1 (cones, freeform) | 25 | M1b+ |
| perno stond | none (turned) | 0% | 1 | 13 | M2 |
| HYDRO_4, HYDRO_5, HYDRO_6_1 | 1–4 | 9–46% | 1–3 | 6, 6, 5 | M2 |
| HYDRO_1 | 6 | 22% | 3 | 17 slabs | M3 |
| Nut, Nut3 | none, 1 | 0–3% | 1 | 8, 19 slabs | M4 |

## Upstream SolidCraft issues

Rechecked 7 Dec on SolidCraft 0.57.0; the plugin now builds against 0.58.1 (8 Dec), whose release notes change none of these. The comments to post and six new feature requests are in the separate issues doc.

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
