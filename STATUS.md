# STL Rebuild plugin: status and priorities

As of 2026-12-09 (plugin 0.12.0, SolidCraft 0.59.0). This is a copy of the shared status doc, kept in step with it. Related documents:
- the design and plan: [DESIGN.md](DESIGN.md);
- the decisions: [DECISIONS.md](DECISIONS.md);
- SolidCraft's limits, and what the plugin does not work around: [docs/solidcraft-notes.md](docs/solidcraft-notes.md).

## Summary

- **New approach: trial and error** (decisions 219–220, DESIGN.md §4).
  - The plugin will propose the ways a part could have been made and test each against the STL, both ways, in its own geometry.
  - It verifies the best in SolidCraft and keeps the one that matches the STL and reads as designed.
  - It asks you to choose only when two designs fit equally well and differ in a way you'd see, at most once a run, through SolidCraft's follow-up form.
  - Milestones T1–T6 replace M2–M5.
- **Your directions** (decisions 217–218):
  - SolidCraft's bugs are fixed in SolidCraft, never worked around. A golden that a SolidCraft bug fails is on hold until a release fixes it (`golden/holds.json`; none yet). Five existing workarounds come out in T1.
  - The tree need not be the golden's, but it must read as designed. Tree similarity (G2) becomes face-kind agreement.
- **Golden tier D** (decisions 215–216): twelve complex hydroponic parts in the style of your HYDRO STLs, with 6–16 features each on a 60 mm bayonet tube.
  - First run: 1 of 12 match, 2 keep a designer tree, and 3 runs end on a refused command.
  - The tier found a one-sided comparison (a net cup with its slots left uncut won at "0%") and recognition gaps: turned bodies broken by ribs, branches, bends, threads and sloped spokes.
- **SolidCraft 0.59.0** is the default (decision 214). All 68 plugin tests pass, and goldens 1–96 come out exactly as on 0.58.1.
- **Next: T1.**
  - Measure both ways, which fixes the net cup.
  - Face-kind agreement and the question count in the golden runner.
  - The user board.
  - The five SolidCraft workarounds removed, with their parts on hold.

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
| T1 | Measure both ways; face-kind agreement and the question count; the user board; no SolidCraft workarounds | Next |
| T2 | The tester: point tests for every feature kind | Not started |
| T3 | Proposals: alternatives, the axis finder (branches, bends), region fits, the face model on other exporters' meshes | Not started |
| T4 | Search, verification in SolidCraft, clean-up | Not started |
| T5 | Asking you, only when needed | Not started |
| T6 | Vocabulary: the rest of M2, threads (old M4), lofts and sweeps (old M5) | Not started |
| — | Retire the legacy routes, when the search wins on the user board | Your call |

## The gates

The goldens on SolidCraft 0.59.0, 9 Dec. G1 counts the routes' slabs, sections and trims, which the combined plugin uses where the designer tree falls short. Tiers A–C, for comparison with earlier runs:

| Gate | Target | 0.12.0 (0.59.0) | 0.11.0 combined | M1b designer only | M1a | 0.8.0 |
| --- | --- | --- | --- | --- | --- | --- |
| G1 no slab, section, trim or addition features | None | 84 of 96 | 85 of 96 | 96 of 96 | 96 of 96 | Failed on all |
| G2 tree similarity (to become face-kind agreement) | 0.85 | 0.818 extrusion parts, 0.795 all | 0.815, 0.793 | 0.820, 0.728 | 0.802, 0.677 | 0.675 |
| G3 at most 1.5× the original's features | Every part | 94 of 96 | 94 | 95 | 94 | |
| G4 geometry | Every part | 90 of 96 | 90 | 88 | 85 | |
| G5 named key dimensions | 70% | 73.3% | 73.5% | 81.6% | 71.4% | 41.6% |
| G6 sketches fully defined | All | All | All | All | All | |
| G7 flex test | All | 93 of 96 | 93 | 94 | 87 | |
| Shape match (0.05 mm, 0.1% volume) | one column | **90 of 96** | 89 | 76 | 71 | 82 |

By tier:

| Tier | Parts | Run | Shape match | Designer tree (G1) | G2 | G4 | G5 | Features, original → rebuilt |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A, small parts | 1–60 | 60 | 58 | 52 | 0.786 | 58 | 70.1% | 3.6 → 3.0 |
| B, blends | 61–80 | 20 | 19 | 18 | 0.926 | 19 | 85.6% | 3.5 → 3.2 |
| C, feature types | 81–96 | 16 | 13 | 14 | 0.666 | 13 | 69.9% | 4.2 → 4.5 |
| D, hydroponic system | 97–108 | 12 (3 failed) | 1 | 2 | 0.237 | 2 | 9.7% | 9.2 → 11.4 |

On hold for SolidCraft fixes: none.

## Your real-world STLs

Rebuilt by 0.12.0 on SolidCraft 0.59.0, 9 Dec, with the same results as on 0.58.1. "Off" is the share of the STL's surface beyond tolerance, for the designer tree and for the routes, and the nearer one is kept. It counts only the STL's side; the two-sided figures come with T1 (decision 216). The runs took longer this evening on both releases alike: that was this computer's load, not SolidCraft.

| STL | Kept | Off: designer / routes | Features |
| --- | --- | --- | --- |
| second_box | routes | 88% / 7.4% | 73 |
| 18 DP | routes | 12% / 6.1% | 47 |
| 20mm | routes | 53% / 8.5% | 54 |
| Extruder Cable Holder MK3 | routes, within tolerance | 49% / 0% | 2 |
| Dyson V7 wall mount | routes | 98% / 1.0% | 25 |
| perno stond | routes | no body / 3.8% | 13 |
| HYDRO_4 | designer: revolve, two lug sets, patterned | 0% / 0% | 5 |
| HYDRO_5 | routes, within tolerance | 52% / 0% | 6 |
| HYDRO_6_1 | routes | 3.8% / 0.7% | 5 |
| HYDRO_1 | designer | 36% / 48% | 6 |
| Nut, Nut3 | routes | no body, 97% / 33%, 25% | 8, 19 |

## Upstream SolidCraft issues

- **SolidCraft's bugs are not worked around** (decision 217). Each one found is posted (search first, generic wording), and the goldens it fails go on hold.
- The table was rechecked on 7 Dec (SolidCraft 0.57.0); the 0.58 and 0.59.0 release notes change none of the open ones. The comments to post and six new feature requests are in the separate issues doc.

| Issue | What | State | Effect on the plugin |
| --- | --- | --- | --- |
| #22139 | Coplanar joins fail `certified_vertex_gaps` | **Partly fixed** in 0.57.0 (PR #26521); still open | The loose-sketch retry goes in T1; parts that need it go on hold |
| #24815 | `timeline.add`/`suppress` of a failing feature ended the run | Fixed (in 0.54.0) | Trials through `timeline.add`: the documented way, kept |
| #26188 | Auto Constrain rounds dimensions to 6 decimals | Fixed (PR #26191) | Snapped sketches keep full precision |
| #26189 | A finished run doesn't report its fuel | Fixed (PR #26305) | `tools/rebuild.py` prints the fuel used |
| #26186 | `component.links` refused from a read entry | Fixed (PR #26212) | Not this plugin (the section-library plugin) |
| #25866 | Reply over 1 MiB ends the run | **Partly:** the error names the command and its size; still ends the run | The plugin keeps replies under the limit |
| #25682 | Any command SolidCraft refuses ends the run | Open, no maintainer reply | Trials only through `timeline.add`; the parked trials go in T1. A fix would make trial and error simpler and faster; a fix PR is your call |
| #22706 | `model.mesh` 16,384-triangle cap | Open | `rebuild-mesh` limited to small meshes |
| #25864 | `model.mesh` triangle count jumps ~3× | Open; not rechecked | The stepped refining goes in T1; parts that need it go on hold |
| #2963 | Cut leaves a zero-thickness sheet | Open; not rechecked | The 0.05 mm push goes in T1; parts that need it go on hold |
| #26185 | A panic's message and earlier log lines are lost | Open | Debugging needs the refused-name trick |
| #26187 | `files.read-file` has no offset/length | Claimed, no fix yet | STLs over 1 MiB need the folder field |
| #24816 / PR #25116 | File field with Browse… | PR open (a `file` control) | Needed so `rebuild` can pick an STL from a dialog |
| #28744 | A shell added with `timeline.add` keeps its face pick as a fixed point | **Fixed** by PR #28766 (merged 9 Dec), in the next release | Decision 206's workaround goes in T1; shell goldens' flex tests on hold until that release |
