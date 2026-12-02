# STL Rebuild: golden set report

2026-12-01, STL Rebuild 0.8.0 on SolidCraft 0.52.0. Commits `ee0a299` onwards (local only).

## Summary

- **60 golden parts**, each drawn in SolidCraft with named design dimensions. Each was exported as an STL at standard quality, rebuilt by the plugin at 0.05 mm, and compared with the original solid by a separate tool.
- **52 of 60 rebuild to match** the original: within 0.05 mm everywhere and within 0.1% on volume. **7 differ** and **1 is refused** (the drafted boss).
- The **plugin's own verdict agreed** with the independent comparison on all 59 parts that built. It never reported a pass that wasn't one, or the other way round.
- **The matches are close.** The median largest deviation is 0.009 mm and the worst is 0.023 mm, against a 0.05 mm tolerance. Volumes are equal to rounding.
- **They're fast**: a median of 2.2 s per part, 19 s at most.
- **Your STLs:** second_box went from +7.1% volume and 14.5 mm off to −0.07% and 3.0 mm. perno stond went from −49% to +2.5%. The Dyson mount is back to +2.8% (from +4.9% mid-session). 18 DP is back where it started (+5.9%): it reached +3.5% mid-session, but it swings with what the kernel refuses. 20mm is still refused by SolidCraft's kernel (#22139).
- **Two SolidCraft issues filed and one comment posted**, after searching the existing issues (see [SolidCraft issues](#solidcraft-issues)).

Progress over the session:

| Round | Golden parts | Match |
|---|---|---|
| First ten parts, before any fixes | 10 | 6 |
| Golden fixes (arcs, holes across, directions, cavities) | 10 | 8 |
| Intersecting features (outline trims) | 10 | 9 |
| Parts like second_box added | 14 | 12 |
| 36 more parts added (first run) | 50 | 37 |
| Turned arcs, countersinks, cylinder axes, sides after a revolve | 50 | 40 |
| 10 fillet and chamfer parts added | 60 | 46 |
| Circle-edge chamfers, rounded upright cylinders | 60 | 49 |
| Holes across round bars, other sides read more carefully | 60 | **52** |

## How it was measured

- The 60 parts are frozen in [stl-rebuild-goldens](https://github.com/glitchau/stl-rebuild-goldens) (`golden/originals`): each part's `original.sc`, with a SHA-256 in its manifest, so every result is measured against exactly the same part. They were defined as SolidCraft command scripts in `golden/definitions/`, each with the design dimensions a good rebuild should give back and the features it was made from.
- `golden/check_parts.py` builds a definition and checks it makes one closed body. Volumes were checked by hand on a sample, for example the T-slot block at 79,961 mm³ and the lattice plate at 16,384 mm³.
- `golden/run.py` takes each part through these steps:
  1. checks the frozen original against its SHA-256 and exports an STL at standard quality, as a user would;
  2. rebuilds that STL through the plugin's file route at a 0.05 mm tolerance;
  3. exports both bodies finely (0.01 mm chord);
  4. measures the deviation both ways with `crates/stlr-core/examples/compare.rs`, which is separate from the plugin's own check;
  5. compares volume, area, face types, feature kinds and recovered dimensions.
- **Results are kept per part**, so parts can be rerun on their own: `--failing` reruns the ones that don't match, and `--batch N --index K` runs a portion. Each run installs its own copy of the plugin, so the plugin can be rebuilt while a run is going.
- **"Match"** means within 0.05 mm everywhere and the volume within 0.1%.

## Results by route

The route is how the plugin chose to build each part.

| Route the plugin took | Parts | Match | Not yet |
|---|---|---|---|
| Extrusions along one direction, with rounds and chamfers on the caps | 36 | 33 | chamfered-cube, round-top-plate, rounded-slot |
| Made from several sides | 12 | 9 | enclosure-lid, arch-rack, filleted-cube |
| Turned (a revolve) | 10 | 9 | keyed-pulley |
| One exact extrude per slab (the fallback) | 1 | 1 | |
| Refused | 1 | 0 | drafted-boss |

Every part, with its numbers, is in [REPORT.md](REPORT.md).

**Feature recognition:**
- **Face types:** 46 of the 59 rebuilt parts have the same number of planar, cylindrical, conical and other faces as the original.
- **Design dimensions:** 122 of the 321 named dimensions come back as parameters. This counts only named parameters. Outline sizes, such as a plate's length and width, sit in the sketches as dimensions rather than as named parameters, so they show as not found.
- **Features that are now recognised:** countersunk holes (also used for chamfered hole edges), holes in patterns, chamfers and rounds on straight and full-circle cap edges, a two-distance chamfer, pockets with fillets, and islands in pockets.

## What was fixed

Each fix was driven by a golden part, and added only after all 48 plugin tests passed. The decision numbers refer to [DECISIONS.md](../../DECISIONS.md).

| Fix | Parts fixed | Decision |
|---|---|---|
| Turned profiles' arcs were drawn the long way round (the sketch mapping mirrored them) | stepped-shaft | 77 |
| A hole lying across the build direction was taken for a rounded edge | l-bracket | 78, 103 |
| Candidate directions are named by the facet normal with the most area, and close ties are broken by overall fit | l-bracket | 79 |
| Joined extrudes take only the solid regions of their sketch, matched to the drawn curves | enclosure-lid (cavity), pocket-island | 80, 87 |
| Small parts made from several sides try each main side | clamp-block | 81 |
| Outline trims: an edge chamfered or rounded along another side is cut back | clamp-block | 84 |
| Side additions: material another side shows is added back | arch-rack (−4.4% → −1.4%), wedge | 90 |
| Trims and additions are tried in a copy first, so a kernel refusal can't end the run | perno stond, 18 DP, second_box | 89 |
| The check's nearest-point tree splits long thin facets | arch-rack (ran out of fuel) | 91 |
| The check refines its mesh in safe steps (a refused `model.mesh` ends the run) | perno stond | 92 |
| Turned sections are halved through arcs too | domed-knob, round-end-pin | 96 |
| Countersinks: a 45° cone of facets at a hole's mouth | countersunk-strip, chamfered-holes | 97 |
| Cylinder axes are offered as directions | cross-drilled (now read from all three sides) | 98 |
| After a revolve, holes, pockets, trims and additions from the other sides | keyed-pulley (1.18 → 0.47 mm) | 99, 104 |
| Chamfers and rounds on full-circle cap edges, measured from the cylinder | hex-bolt-blank, round-puck | 100, 103 |
| Trim sketches draw each edge once and never name an ambiguous region | second_box (stopped failing) | 101 |
| An upright cylinder joined smoothly to its rounds is a wall with rounds, not a hole | filleted-boss, round-puck | 103 |
| Other sides get the part's own ends as levels (a round bar has no flat face across) | keyed-shaft | 106 |
| On other sides, holes are read before trims, and more heights are sampled so a cross hole doesn't win a tie | arch-rack (−1.37% → +0.14%) | 107, 108 |
| A hole starts where a ray meets the rebuilt face: levels from the STL can be a fraction of a micrometre off it, and SolidCraft drills only from a face | cross-drilled, cable-clip | 109 |
| Corners where an axis-aligned line meets an arc snap exactly, so profiles get round values (cable-clip: 1.999869 → 2, R 6.999977 → 7) | (dimensions) | 111 |
| A side's features must not move the volume further off by more than 0.5% | second_box, Dyson, perno stond | 112 |
| Trims and additions skip sliver regions, which the kernel can fail to extrude even parked | 18 DP (stopped failing) | 113 |

Two attempted fixes were reverted (decision 103). Measuring arc edges from their circle broke a plugin test. A looser on-face band misread rounded-slot's rounds as an oversized chamfer, and SolidCraft's refusal of that chamfer ended the run.

## The 8 that don't match yet

| Part | Off by | Why | What would fix it |
|---|---|---|---|
| arch-rack | 3.0 mm, +0.14% | The rails end inside the posts, where round meets round (the STL-to-rebuild gap is down from 3.0 to 0.85 mm). | Additions that reach into a slab past a curved post. |
| filleted-cube | 1.2 mm | Corners where three rounds meet (spherical blends) | Blend corners: round all the edges of an outline in one feature. |
| enclosure-lid | 1.0 mm | The shell's rounded inside top edge adds material that a cut can't make. | Additions for rounds, or recognising shells. |
| keyed-pulley | 0.6 mm | The keyway is cut into the bore, so its floor is partly in empty space. The trim is read from the middle section, where the bore is highest (z = 5), and the bore drops to 4.77 at the keyway's edges, leaving a sliver. | Read a trim's region from several sections across its slab, and check the union against all of them. |
| round-top-plate | 0.84 mm | The round's corner pieces, where it runs over the plate's rounded corners, aren't measured. | Measure rounds on arc edges (tried; it broke a test and was reverted). |
| rounded-slot | 0.63 mm | The slot's top-edge rounds aren't measured: the rebuilt slot is 1.3 µm off the STL's. | A looser on-face band (tried; it misread the rounds as a chamfer and was reverted). |
| chamfered-cube | 0.58 mm | Three-way chamfer corners: the vertical chamfers come from the outline, the top and bottom ones from cap chamfers, and the corners differ. | As for filleted-cube. |
| drafted-boss | refused | A drafted (tapered) round boss: the cone is neither wall nor cap. | Read tapered walls as extrude-with-draft for round outlines too. Tapered flat walls already work. |

Rounds and chamfers have a particular risk. SolidCraft gives a plugin no safe way to try a fillet or chamfer: a refused one ends the whole run (#24815), and unlike trims and additions, a fillet can't be parked away from the part and tried in a copy. So measuring them has to be right first time, and the two reverted attempts stay reverted.

## Your STLs

| Part | Before this session | Now |
|---|---|---|
| Cable holder | within tolerance | within tolerance |
| HYDRO_5 | within tolerance | within tolerance |
| perno stond | −49% volume; 9.4 mm and 2.6 mm | +2.5%; 0.82 mm and 1.22 mm |
| Dyson V7 mount | +2.9%; 9.6 mm and 4.6 mm | +2.8%; 9.6 mm and 5.2 mm |
| 18 DP | +5.9%; 3.5 mm from the STL to the rebuild, 8.2 mm back | +5.9%; 3.5 mm and 8.3 mm. It was +3.5% mid-session; it swings with what the kernel refuses (decision 110) |
| second_box | +7.1% (−4.6% mid-session); 14.5 mm and 1.5 mm | −0.07%; 3.0 mm and 9.3 mm, in 190 s. It needed unconstrained sketches (the kernel refused the constrained build) |
| 20mm | refused by the kernel | refused by the kernel (#22139) |

The two distances are the largest gap from the STL to the rebuild, then from the rebuild back to the STL. Since decision 91, the check samples the middle of large faces, so the second distance is more honest than before and can read worse for the same rebuild. second_box now takes 321 s (it was 237 s), because of the stricter check and the trims tried in a copy. That's still within your 10-minute limit.

## SolidCraft issues

Searched first, as asked; nothing from your STLs went into them.

- **[tangency-labs/solidcraft#24815](https://github.com/tangency-labs/solidcraft/issues/24815) (new):** in a plugin, `timeline.add` and `timeline.suppress` end the whole run when the feature fails, though from a script they return its `error`. It's reproduced with a probe plugin (`crates/probe-plugin`, `tools/probe`) on public scripts from #24777 and #21312. This is what makes rounds and chamfers risky, and it's why trims and additions are tried in a copy.
- **[tangency-labs/solidcraft#24816](https://github.com/tangency-labs/solidcraft/issues/24816) (new):** a file field with Browse… for command plugins (what you asked for at the start).
- **[Comment on #22706](https://github.com/tangency-labs/solidcraft/issues/22706#issuecomment-7298484484):** the `model.mesh` 16,384-triangle cap, with our two cases: the Rebuild open STL button, and the check's own mesh.
- **Corrected** (2026-12-01): the units in my earlier comment on #22139, now 0.016–0.02 µm, with a note. The posts above were also reworded so they no longer name this plugin.

## Round values

Designers mostly work to whole millimetres or one decimal place, and the plugin already prefers those: each value snaps to the coarsest of 10, 5, 1, 0.5, 0.25 and 0.1 mm (then finer steps) that's within a tenth of the tolerance. In the golden rebuilds, 228 of 1,017 sketch values aren't a multiple of 0.1 mm, down from 249. Most of those are right as they are (√2 lengths of 45° chamfers, hexagon sides, slanted lines). The ones that aren't come from trims and additions read from other sides, and from rounds that aren't recognised. enclosure-lid's 49.65 mm is one of those: its main sketch is read inside a round on one top edge, where the outline really is 0.35 mm narrower (decision 111).

## SolidCraft 0.53.0 (WP0.1, 2026-12-01)

The same plugin (0.8.0) on SolidCraft 0.53.0's CLI: it loads unchanged, all 48 plugin tests pass, and **52 of 60 golden parts still match**. Only two parts changed, and both improved:

| Part | 0.52.0 | 0.53.0 |
|---|---|---|
| filleted-cube | 1.25 mm, +1.62% | **0.68 mm, +0.05%**: two outline trims the 0.52.0 kernel refused now build |
| enclosure-lid | 1.008 mm, −0.004% | 1.006 mm, −0.013% (one more side extrusion and trim) |

Every other golden part is identical. Median time is 2.05 s, against 2.2 s.

The user's STLs:

| STL | 0.52.0 | 0.53.0 |
|---|---|---|
| Cable holder, HYDRO_5, perno stond, Dyson | as before | identical |
| 18 DP | +5.9%, 3,022 of 7,143 vertices outside tolerance, 138 s | identical, **102 s** |
| second_box | −0.07%, 2,676 of 3,950 outside, unconstrained | +1.26%, 2,664 of 3,950 outside, unconstrained |
| 20mm | refused (vertex/face gap) | still refused, now "not a closed solid" |

0.53.0 is now the target (decision 116): `build.sh`, `golden/run.py` and `tools/rebuild.py` default to its CLI in `../solidcraft-0.53.0/cli/`. The plugin still works on 0.52.0.

## SolidCraft 0.54.0 and check v2 (2026-12-02)

**0.54.0 (pre-release), plugin unchanged:** all 48 plugin tests pass, and the user's STLs give the same geometry as on 0.53.0. Its fix for tangency-labs/solidcraft#24815 makes a feature added with `timeline.add` that fails come back with its error instead of ending the run (decision 119).

**Check v2 (WP0.3):** exact distances to cones, spheres and tori; p50/p95/p99 and the share beyond tolerance each way; the 10 largest residual regions (connected STL vertices beyond tolerance, with area, box, largest deviation and whether material is missing or extra). HYDRO_5's false 0.12 mm at its torus is gone: STL→rebuilt is now 0.0049 mm.

**Sides-route fillets (WP0.7, first step; decisions 120-121):** l-bracket and filleted-cube now get a Fillet feature instead of arcs in the sketch, with identical geometry. 52 of 60 still match; no deviation moved by more than 5 µm.

The user's STLs on 0.54.0 (numbers from `tools/user_runs.py`, CSV outside the repository):

| STL | Volume | STL vertices beyond 0.05 mm | p95 STL→rebuilt | Regions | Time | Notes |
|---|---|---|---|---|---|---|
| Cable holder | +0.009% | 0% | 0.002 mm | 0 | 1.7 s | within tolerance |
| HYDRO_5 | −0.00001% | 0% | 0.005 mm | 0 | 8.6 s | within tolerance |
| perno stond | +2.46% | 63% | 0.73 mm | 3 | 9 s | |
| Dyson V7 mount | +2.77% | 13% | 0.61 mm | 23 | 17 → 27 s | its 2 fillet radii refused, kept as arcs |
| 18 DP | +5.90% | 42% | 0.78 mm | 31 | 100 → 141 s | its 3 fillet radii refused, kept as arcs |
| second_box | −0.23% / +1.26% | 67-69% | 0.81-0.83 mm | 35-37 | 230-330 s | varies between runs; 16 trims refused by the kernel in copies |

The regions show where to work next. On 18 DP the largest are "mixed" bands around (121-148, 80-129, 0-33) and an "extra" block at x 161-169 (3.45 mm). Dyson's largest misses 9.55 mm at (-0.7, -14.3, 11.1). perno stond has three: 177 mm² extra along y 55-84 at z 6-8, and two smaller.

## Rounds and arcs on the several-sides route (2026-12-03)

Decisions 122-125. **53 of 60 golden parts match**: filleted-cube now matches (0.68 → 0.0099 mm), its rounded edge an Edge Round feature instead of two outline trims. No other golden part changed; the set runs in 204 s against 219 s.

| STL | Before | Now |
|---|---|---|
| perno stond | +2.46%, 63% of vertices beyond tolerance, 8.7 s | +2.30%, 59%, one R2.2 edge round, 9.1 s |
| Dyson V7 mount | +2.77%, 2 fillet radii refused, 27 s | +2.76%, no refusals (its semicircular end is one arc), 16.8 s |
| 18 DP | +5.90%, 141 s with fillet retries | +5.90%, 103 s (retries stop after the main side) |
| second_box | 232-331 s; one run failed with rounds | −0.23%, 251 s; pockets go through `timeline.add` |
| HYDRO_5, cable holder | within tolerance | unchanged |

Still open: 18 DP's R1/R2 fillets are refused because the same corner is read differently slab by slab; second_box's cap edges are mostly off because of refused trims, not rounds (one note now lists them).

## Golden measurements v2 and fillets per corner (2026-12-03)

Decisions 126-127. REPORT.md now opens with the set's numbers (WP0.4); this is the baseline:

| Measure | Baseline |
|---|---|
| Match | 53 of 60 |
| Tree similarity (mean Jaccard of feature kinds) | 0.662; 19 of 59 trees the same mix |
| Named dimensions recovered (mean per part) | 42.0% |
| Sketches at 0 degrees of freedom | 88 of 88 |
| Flex test passing | 164 of 168 (97.6%) |
| Slab fallback | 1 (rail-frame) |
| Share of STL beyond tolerance, p95 (plugin's check, mean) | 1.20%, 0.030 mm |

The lowest trees (0.20-0.43: keyed-shaft, grooved-standoff, sloped-block, enclosure-lid,
clamp-block, t-slot-block) are chamfers drawn into the sketch, one hole and a pattern where the
design has two holes, and a shell built as pockets: the next gains in design intent.

Refused fillets are now retried corner by corner and kept as arcs only at the corners
SolidCraft refuses, on every route. No golden changed. 18 DP is unchanged: all 5 of its
rounded corners are refused because the fillet is larger than the faces beside it.

**WP0.6 (decision 128):** the base extrude is now a run in one piece. rail-frame matches
through the feature tree (0.0235 mm by slabs → 0.0098 mm), so no golden uses the slab fallback
any more; arch-rack comes closer (2.99 → 1.20 mm). Its second build then needed just over the
fuel a plugin may use (10^11). Trial checks are cheaper now, the STL's search tree is built
once with long facets split, and cap edges look only at nearby vertices: arch-rack fits again,
with under 25% to spare. The numbers above were measured before this change; REPORT.md has the
current ones (92 of 92 sketches at 0 dof, flex 168 of 172, slab fallback 0).

## Fuel (2026-12-03)

Decision 130. The fuel each run needs, from `tools/fuel_budget.py` (budgets 10^10 to 10^12; the
plugin asks for 10^11, SolidCraft's default ceiling):

| Fuel needed | Golden parts | User STLs |
|---|---|---|
| ≤ 1 × 10^10 | 50 | HYDRO_5, cable holder |
| ≤ 2.5 × 10^10 | 7 | 18 DP, second_box |
| ≤ 5 × 10^10 | enclosure-lid | perno stond, Dyson, 20mm |
| ≤ 1 × 10^11 | arch-rack (needs more than 0.75 × 10^11) | none |

Nothing needs more than 10^11, so a larger request would change no result. 20mm now builds
(244 s, +2.75% volume, 18 extrudes, 14 outline trims, 12 pockets); it was refused before.

## Next steps, by expected gain

1. **Rounds on one edge of a slab's outline** (enclosure-lid's 49.65 → 50 with R 3), and snapped trims that don't lose small differences (decision 111).
2. **Trims read across their slab** (keyed-pulley, and keyways in bores generally).
3. **Corner blends where three rounds or chamfers meet**: the two cube parts, and common on real parts.
4. **Measuring rounds on arc edges, safely**: round-top-plate and rounded-slot. This needs a measurement that can't misread a round as a chamfer, since a wrong one ends the run until #24815 is fixed.
5. **Drafted round walls**: an extrude with taper, read from cone faces (drafted-boss).
