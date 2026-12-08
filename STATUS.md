# STL Rebuild plugin: status and priorities

As of 2026-12-09 (M2 in progress, plugin 0.12.0). A copy of the shared status doc, kept in step with it. The design is [DESIGN.md](DESIGN.md); decisions are in [DECISIONS.md](DECISIONS.md); SolidCraft's limits are in [docs/solidcraft-notes.md](docs/solidcraft-notes.md).

## Summary

- **Both pipelines now run (decision 208, your direction).** `rebuild` builds the designer tree; when it isn't within tolerance, the 0.8.0 routes (turned, extrusions, sides, sections) run too and the solid nearer the STL is kept (the designer tree on a tie within 0.1% of the surface). The reply's `route` says which. Your STLs are back to their 0.8.0 results; HYDRO_4 comes out as its 0.8.0 tree (revolve, lug slots and lugs in patterns).
- **M1b done (decisions 197–207):** shells (walls paired at one thickness, openings, inner rounds; ribs and bosses inside), tapered extrudes for drafted walls, patterns over part of a circle, sizes named for L, step and slot profiles, bases centred on the origin drawn symmetric, round tangent chains picked as a designer does. The plugin asks for SolidCraft's most fuel, 1e13 (decision 207).
- **M2 in progress (0.12.0, decisions 209–213):** revolved bases from the exact half profile; partial revolves (lugs, slots) read from their sides, joined or cut by a material test, patterned round the axis; separate rings merged by their joins; spokes spanning between walls. HYDRO_4 now keeps a designer tree (revolve and two lug sets, each patterned) at 0% off. Goldens: 90 of 96 match the original's shape.
- **Upstream:** posted [tangency-labs/solidcraft#28744](https://github.com/tangency-labs/solidcraft/issues/28744) (a shell added with `timeline.add` loses its face pick on a parameter change).
- **Next: M2:** partial revolves (lugs, windows, slots) and their patterns, grooves, cross holes and flats, so turned parts like HYDRO_4–6 win as designer trees.

## Milestones

| Milestone | What | Status |
| --- | --- | --- |
| M0 | Design, decisions; old documents removed | Done |
| M1a | Prismatic core: sharp model, extrusion and hole recognition, tree assembly; `build` takes a Program; tree gates in the golden runner | Done 8 Dec |
| M1b | Shell, taper, partial-circle patterns, named key dimensions, symmetric bases | Done 8 Dec |
| Combined | Designer tree, else the 0.8.0 routes, the nearer solid kept (0.11.0) | Done 8 Dec |
| M2 | Turned parts from faces (HYDRO_4, HYDRO_5, HYDRO_6_1) | In progress: revolves, lugs and slots; HYDRO_4 done |
| M3 | Multi-axis parts (HYDRO_1) | Not started |
| M4 | Modelled threads (Nut, Nut3) | Not started |
| M5 | Loft and sweep | Not started |

## The gates (goldens, SolidCraft 0.58.1, 8 Dec)

| Gate | Target | 0.11.0 combined | M1b designer only | M1a | 0.8.0 |
| --- | --- | --- | --- | --- | --- |
| G1 no slab, section, trim or addition features | None | 85 of 96 (11 parts built by the routes) | 96 of 96 | 96 of 96 | Failed on all |
| G2 tree similarity | 0.85 | 0.815 extrusion parts, 0.793 all | 0.820, 0.728 | 0.802, 0.677 | 0.675 |
| G3 at most 1.5× the original's features | Every part | 94 of 96 | 95 | 94 | |
| G4 geometry | Every part | 90 of 96 | 88 | 85 | |
| G5 named key dimensions | 70% | 73.5% | 81.6% | 71.4% | 41.6% |
| G6 sketches fully defined | All | All | All | All | |
| G7 flex test | All | 93 of 96 | 94 | 87 | |
| Shape match (0.05 mm, 0.1% volume) | one column | **89 of 96** | 76 | 71 | 82 |

## Your real-world STLs (8 Dec, plugin 0.11.0)

| STL | Kept | Off the STL (designer / routes) | Features |
| --- | --- | --- | --- |
| second_box | routes | 93% / 7.4% | 73 |
| 18 DP | routes | 12% / 6.1% | 47 |
| 20mm | routes | 51% / 8.5% | 54 |
| Extruder Cable Holder MK3 | routes, within tolerance | 54% / 0% | 2 |
| Dyson V7 wall mount | routes | 60% / 1.0% | 25 |
| perno stond | routes | no body / 3.8% | 13 |
| HYDRO_4 | designer (0.12.0): revolve, two lug sets, patterned | 0% / 0% | 5 |
| HYDRO_5 | routes, within tolerance | 52% / 0% | 6 |
| HYDRO_6_1 | routes | 43% / 0.7% | 5 |
| HYDRO_1 | designer | 36% / 48% | 4 |
| Nut, Nut3 | routes | no body, 97% / 33%, 25% | 8, 19 |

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
