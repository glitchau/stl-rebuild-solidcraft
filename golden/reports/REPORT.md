# Golden parts: rebuilt against the original

108 parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.01 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

## Gates (DESIGN.md §7)

| Gate | Measure | Target | Result |
|---|---|---|---|
| G1 | No retired feature kinds (slab, section, trim, addition) | None, ever | **fails**: 83 of 103 parts |
| G2 | Face-kind agreement: the original's area made by a compatible kind of feature (decision 218) | 0.85 | 0.897 over 103 parts; 86 at 0.85 or more |
| G3 | Features at most 1.5 times the original's | Every part | 98 of 103 |
| G4 | Geometry: no gap and a match, or with gaps no extra material | Every part | 88 of 103 |
| G5 | Named key dimensions recovered | 70% | 65.2% |
| G6 | Sketches fully defined | All | 103 of 103 parts |
| G7 | Flex test passes | All | 98 of 103 parts |
| G8 | Questions a run would ask (decision 220) | None | 0 |

Parts with gaps: 4; failed runs: 0.

## Gates by tier

| Tier | Parts | What | Run | Shape match | G1 (designer tree) | G2 face kinds | G4 geometry | G5 named sizes | Features, original → rebuilt (mean) |
|---|---|---|---|---|---|---|---|---|---|
| A | 1–60 | small parts | 58 | 56 | 51 | 0.947 | 56 | 69.4% | 3.7 → 3.0 |
| B | 61–80 | blends | 20 | 19 | 18 | 0.980 | 19 | 85.6% | 3.5 → 3.2 |
| C | 81–96 | feature types | 13 | 10 | 11 | 0.907 | 10 | 63.0% | 3.5 → 4.2 |
| D | 97–108 | hydroponic system, complex parts | 12 | 1 | 3 | 0.509 | 3 | 13.1% | 9.7 → 10.0 |

## On hold: waiting for SolidCraft fixes

These parts fail because of a SolidCraft bug, which the plugin does not work around (decision 217). They are
left out of the gates above until a release fixes the bug; `python -I golden/run.py --held` runs them again.

| Part | SolidCraft issue | Since | Why | Last result |
|---|---|---|---|---|
| open-box | tangency-labs/solidcraft#28744 | 2026-12-10 | Its shell is kept as made on the timeline (decision 221). Until a release has #28744's fix (merged 9 Dec, after 0.59.0), the shell's face pick stays a fixed point, so the flex test fails when a size moves the face. The shape matches. | match |
| rect-tube | tangency-labs/solidcraft#28744 | 2026-12-10 | Its shell is kept as made on the timeline (decision 221). Until a release has #28744's fix (merged 9 Dec, after 0.59.0), the shell's face pick stays a fixed point, so the flex test fails when a size moves the face. The shape matches. | match |
| shelled-box | tangency-labs/solidcraft#28744 | 2026-12-10 | Its shell is kept as made on the timeline (decision 221). Until a release has #28744's fix (merged 9 Dec, after 0.59.0), the shell's face pick stays a fixed point, so the flex test fails when a size moves the face. The shape matches. | match |
| shelled-box-ribs | tangency-labs/solidcraft#28744 | 2026-12-10 | Its shell is kept as made on the timeline (decision 221). Until a release has #28744's fix (merged 9 Dec, after 0.59.0), the shell's face pick stays a fixed point, so the flex test fails when a size moves the face. The shape matches. | match |
| shelled-box-bosses | tangency-labs/solidcraft#28744 | 2026-12-10 | Its shell is kept as made on the timeline (decision 221). Until a release has #28744's fix (merged 9 Dec, after 0.59.0), the shell's face pick stays a fixed point, so the flex test fails when a size moves the face. The shape matches. | match |

## The set in numbers

| Measure | Value |
|---|---|
| Match | 86 of 108 |
| Tree similarity (mean Jaccard of feature kinds) | 0.740 |
| Trees the same mix of kinds | 50 of 103 |
| Named dimensions recovered (mean per part) | 65.2% |
| Sketches at 0 degrees of freedom | 138 of 138 (100.0%) |
| Flex test (+10% per parameter) passing | 521 of 528 (98.7%) |
| Slab fallback used | 0 |
| Share of STL vertices beyond tolerance (mean, plugin's check) | 5.652% |
| Share of STL surface beyond tolerance (mean; worst) | 4.245%; 87.099% |
| p95 deviation (mean, plugin's check) | 0.7164 mm |

G2: the share of the original's area made by a feature kind compatible with the rebuilt one (golden/face_kinds.py). Dof 0: sketches fully
constrained. Beyond: the share of the STL's vertices beyond tolerance in the plugin's check;
Area: the share of its surface beyond tolerance, over every residual region.

| Part | G1 | G2 face kinds | G3 | G4 | Gaps | Shape match | Plugin's verdict | Max deviation | Volume | Features (original → rebuilt) | Dimensions recovered | Dof 0 | Flex | Area | Time |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| mount-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0000% | 1 extrude, 1 fillet, 2 hole, 1 pattern → 1 extrude, 2 hole, 1 pattern, 1 fillet | 6/7 | 1/1 | 8/8 | 0.00% | 4.3 s |
| l-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | -0.0000% | 1 extrude, 1 fillet, 4 hole → 1 extrude, 2 hole, 1 fillet | 7/7 | 1/1 | 8/8 | 0.00% | 2.7 s |
| flanged-bushing | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 1 revolve, 1 chamfer, 1 hole, 1 pattern → 1 revolve, 1 hole, 1 pattern, 1 chamfer | 3/7 | 0/0 | 6/6 | 0.00% | 3.1 s |
| v-pulley | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve → 1 revolve | 0/6 | 0/0 | 0/0 | 0.00% | 2.5 s |
| stepped-shaft | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 1 revolve, 2 chamfer, 1 fillet → 1 revolve, 1 fillet, 1 chamfer | 4/8 | 0/0 | 8/8 | 0.00% | 3.1 s |
| pillow-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 1 extrude, 3 hole → 1 extrude, 2 hole | 3/8 | 1/1 | 3/3 | 0.00% | 2.2 s |
| clamp-block | yes | 0.84 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 2 extrude, 2 hole, 1 chamfer → 1 extrude, 1 hole, 1 chamfer | 5/9 | 1/1 | 5/5 | 0.00% | 2.8 s |
| hex-standoff | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 1 extrude, 1 hole, 2 chamfer → 1 extrude, 1 hole, 1 chamfer | 3/4 | 1/1 | 3/3 | 0.00% | 1.9 s |
| slotted-link | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0085 mm | -0.0000% | 2 extrude, 2 hole → 1 extrude, 1 cut, 1 hole | 6/6 | 2/2 | 6/6 | 0.00% | 2.4 s |
| enclosure-lid | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole → 2 extrude, 1 fillet, 1 shell, 1 hole | 7/7 | 2/2 | 9/9 | 0.00% | 4.5 s |
| u-channel | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0085 mm | -0.0000% | 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern → 1 extrude, 2 cut, 1 hole, 1 pattern, 1 fillet | 9/9 | 3/3 | 12/12 | 0.00% | 7.7 s |
| ribbed-tray | **no** | 0.98 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 4 extrude, 1 cut → 7 extrude | 2/6 | 7/7 | 7/7 | 0.00% | 2.5 s |
| rail-frame | **no** | 0.96 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 3 extrude, 3 rail, 1 window → 3 extrude | 1/8 | 3/3 | 3/3 | 0.00% | 8.8 s |
| arch-rack | **no** | 0.87 | yes | **no** | 0 | differs | outside tolerance | 1.2047 mm | +0.0740% | 3 extrude, 6 post, 3 rail → 5 extrude, 1 outline trim | 0/7 | 5/5 | 4/5 | 0.53% | 55.2 s |
| star-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | -0.0000% | 1 extrude, 1 hole → 1 extrude, 1 hole | 2/4 | 1/1 | 2/2 | 0.00% | 1.6 s |
| keyhole-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0088 mm | -0.0000% | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 cut, 1 fillet | 5/6 | 2/2 | 4/4 | 0.00% | 2.0 s |
| countersunk-strip | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 countersunk hole, 1 pattern → 1 extrude, 1 hole, 1 pattern | 6/6 | 1/1 | 6/6 | 0.00% | 3.2 s |
| pocket-island | yes | 0.96 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 pocket, 1 boss → 1 extrude, 1 cut | 4/5 | 2/2 | 6/6 | 0.00% | 1.7 s |
| stepped-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude → 1 extrude | 3/3 | 1/1 | 7/7 | 0.00% | 1.3 s |
| t-slot-block | yes | 0.74 | yes | yes | 0 | **match** | within tolerance | 0.0083 mm | -0.0000% | 1 extrude, 1 cut, 2 hole → 1 extrude, 1 hole | 6/6 | 1/1 | 11/11 | 0.00% | 2.2 s |
| dovetail-slide | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 hole → 1 extrude, 1 hole | 2/5 | 1/1 | 2/2 | 0.00% | 1.8 s |
| gusset-angle | **no** | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude → 3 extrude | 2/4 | 3/3 | 3/3 | 0.00% | 1.6 s |
| cross-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0000% | 1 extrude, 1 fillet, 1 hole, 1 pattern → 1 extrude, 1 hole, 1 pattern, 1 fillet | 4/5 | 1/1 | 9/9 | 0.00% | 3.1 s |
| washer | yes | 0.04 | yes | yes | 0 | **match** | within tolerance | 0.0092 mm | +0.0000% | 1 revolve, 1 chamfer → 1 extrude, 1 hole, 1 chamfer | 4/4 | 1/1 | 4/4 | 0.00% | 2.0 s |
| flatted-spacer | yes | 0.76 | yes | yes | 0 | **match** | within tolerance | 0.0090 mm | +0.0000% | 1 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 3/4 | 1/1 | 4/4 | 0.00% | 2.1 s |
| domed-knob | yes | 0.93 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0000% | 1 revolve, 1 hole → 1 revolve | 0/5 | 0/0 | 0/0 | 0.00% | 3.0 s |
| keyed-pulley | **no** | 1.00 | yes | **no** | 0 | differs | outside tolerance | 0.6000 mm | +0.0097% | 1 revolve, 1 cut → 1 revolve, 1 outline trim | 0/6 | 1/1 | 0/0 | 0.00% | 5.3 s |
| keyed-shaft | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 extrude, 1 pocket, 2 chamfer → 1 extrude, 1 cut, 1 chamfer | 6/6 | 2/2 | 6/6 | 0.00% | 2.9 s |
| hex-bolt-blank | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | +0.0000% | 2 extrude, 1 chamfer → 2 extrude, 1 chamfer | 4/5 | 2/2 | 4/4 | 0.00% | 2.0 s |
| flanged-pipe | yes | 0.78 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 3 extrude, 3 hole, 2 pattern → 1 revolve, 1 hole, 1 pattern | 4/6 | 0/0 | 6/6 | 0.00% | 4.2 s |
| funnel | **no** | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0100 mm | -0.0000% | 1 revolve → 1 revolve | 0/5 | 1/1 | 0/0 | 0.00% | 76.9 s |
| round-end-pin | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve → 1 revolve | 0/4 | 0/0 | 0/0 | 0.00% | 2.5 s |
| drafted-boss | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude, 1 hole → 2 extrude, 1 hole | 6/6 | 2/2 | 7/7 | 0.00% | 2.5 s |
| chamfered-cube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 2/2 | 1/1 | 4/4 | 0.00% | 1.5 s |
| filleted-cube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/2 | 1/1 | 4/4 | 0.00% | 3.3 s |
| hinge-leaf | yes | 1.00 | yes | yes | 1 | **match** | within tolerance | 0.0099 mm | -0.0000% | 2 extrude, 1 cut, 1 hole → 3 extrude, 1 cut, 1 hole | 4/6 | 4/4 | 9/9 | 0.00% | 4.8 s |
| bearing-housing | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 2 extrude, 3 hole → 1 extrude, 2 hole | 4/7 | 1/1 | 3/3 | 0.00% | 2.2 s |
| lattice-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 pocket, 1 pattern → 1 extrude, 1 cut, 1 pattern | 4/4 | 2/2 | 7/7 | 0.00% | 1.8 s |
| slotted-disc | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | +0.0000% | 1 extrude, 1 cut, 1 pattern, 1 hole → 1 extrude, 1 cut, 1 pattern, 1 hole | 5/5 | 2/2 | 5/5 | 0.00% | 3.5 s |
| cable-clip | yes | 0.78 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 4/7 | 1/1 | 2/2 | 0.00% | 2.0 s |
| corner-bracket | yes | 0.61 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 3 extrude, 3 hole → 1 extrude, 1 cut, 3 hole | 2/3 | 2/2 | 9/9 | 0.00% | 2.3 s |
| cross-drilled | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 2 hole → 1 extrude, 2 hole | 3/3 | 1/1 | 4/4 | 0.00% | 3.7 s |
| wedge | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 hole → 1 extrude, 1 hole | 3/5 | 1/1 | 3/3 | 0.00% | 1.6 s |
| grooved-standoff | yes | 0.82 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 revolve, 2 chamfer, 2 hole → 1 revolve, 1 chamfer | 3/6 | 0/0 | 8/8 | 0.00% | 3.4 s |
| u-handle | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 fillet, 2 hole → 1 extrude, 1 hole, 1 fillet | 4/6 | 1/1 | 11/11 | 0.00% | 2.4 s |
| snap-hook | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude → 1 extrude | 1/5 | 1/1 | 1/1 | 0.00% | 1.3 s |
| heat-sink | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude, 1 pattern → 1 extrude | 5/6 | 1/1 | 12/12 | 0.00% | 1.9 s |
| sloped-block | **no** | 0.85 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer, 1 pocket → 3 extrude | 0/5 | 3/3 | 3/3 | 0.00% | 1.5 s |
| round-top-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0075 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 5/5 | 1/1 | 3/5 | 0.00% | 2.8 s |
| chamfer-top-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 4/4 | 1/1 | 4/4 | 0.00% | 1.4 s |
| filleted-boss | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 2 fillet → 2 extrude, 2 fillet | 6/6 | 2/2 | 7/7 | 0.00% | 2.6 s |
| chamfered-holes | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 hole, 1 pattern, 1 chamfer → 1 extrude, 1 hole, 1 pattern, 1 chamfer | 5/5 | 1/1 | 7/7 | 0.00% | 3.1 s |
| two-distance-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 1.3 s |
| filleted-pocket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 pocket, 2 fillet → 1 extrude, 1 cut, 2 fillet | 6/6 | 2/2 | 8/8 | 0.00% | 5.0 s |
| round-and-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 1.6 s |
| bent-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 5/5 | 1/1 | 7/7 | 0.00% | 2.0 s |
| rounded-slot | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0063 mm | -0.0000% | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 cut, 1 fillet | 6/6 | 2/2 | 6/6 | 0.00% | 2.4 s |
| round-puck | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 4/4 | 1/1 | 4/4 | 0.00% | 3.1 s |
| block-round-then-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0006 mm | -0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 2.4 s |
| block-chamfer-then-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 1 chamfer, 1 fillet → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 2.2 s |
| block-all-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 4/4 | 1/1 | 4/4 | 0.00% | 3.6 s |
| block-all-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 4/4 | 1/1 | 4/4 | 0.00% | 1.6 s |
| block-three-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0008 mm | +0.0000% | 1 extrude, 2 fillet, 1 chamfer → 1 extrude, 2 fillet, 1 chamfer | 6/6 | 1/1 | 6/6 | 0.00% | 3.5 s |
| block-setback-corners | **no** | 0.90 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 edge round | 3/5 | 1/1 | 3/3 | 0.00% | 755.5 s |
| block-variable-round | yes | 0.96 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 5/5 | 1/1 | 5/5 | 0.00% | 2.1 s |
| pocket-floor-and-rim | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0008 mm | -0.0000% | 1 extrude, 1 pocket, 2 fillet, 1 chamfer → 1 extrude, 1 cut, 2 fillet, 1 chamfer | 9/9 | 2/2 | 7/9 | 0.00% | 11.3 s |
| boss-fillet-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0093 mm | -0.0000% | 2 extrude, 1 fillet, 1 chamfer → 2 extrude, 1 fillet, 1 chamfer | 6/6 | 2/2 | 7/7 | 0.00% | 2.4 s |
| turned-pin-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0084 mm | +0.0000% | 1 revolve, 2 chamfer, 2 fillet → 1 revolve, 2 fillet, 1 chamfer | 6/9 | 0/0 | 10/10 | 0.00% | 5.1 s |
| l-bracket-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 extrude, 2 fillet, 2 hole, 1 chamfer → 1 extrude, 1 hole, 2 fillet, 1 chamfer | 8/8 | 1/1 | 9/9 | 0.00% | 3.0 s |
| slot-round-and-chamfer | yes | 1.00 | yes | yes | 1 | **match** | within tolerance | 0.0097 mm | +0.0000% | 1 extrude, 1 cut, 1 fillet, 1 chamfer → 1 extrude, 1 cut, 1 fillet, 1 chamfer | 6/7 | 2/2 | 7/7 | 0.00% | 2.8 s |
| star-plate-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0059 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 3/5 | 1/1 | 3/3 | 0.00% | 4.3 s |
| angle-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0081 mm | +0.0025% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 1.3 s |
| hex-cone-chamfer | **no** | 0.98 | yes | **no** | 0 | differs | outside tolerance | 0.7760 mm | +0.1847% | 1 extrude, 1 revolve → 1 extrude | 1/3 | 1/1 | 1/1 | 0.70% | 1.9 s |
| ridge-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0019 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/5 | 1/1 | 2/2 | 0.00% | 1.5 s |
| t-slot-inside-rounds | yes | 0.76 | yes | yes | 0 | **match** | within tolerance | 0.0059 mm | +0.0000% | 1 extrude, 2 cut, 1 fillet → 1 extrude, 1 fillet | 4/6 | 1/1 | 10/10 | 0.00% | 2.2 s |
| patterned-filleted-bosses | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 1 fillet, 1 pattern → 2 extrude, 1 pattern, 1 fillet | 8/8 | 2/2 | 8/8 | 0.00% | 3.3 s |
| alternating-top-edges | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 2.0 s |
| cover-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0083 mm | +0.0000% | 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer → 1 extrude, 1 hole, 1 pattern, 2 fillet, 2 chamfer | 9/9 | 1/1 | 10/10 | 0.00% | 14.8 s |
| drafted-block-foot-fillet | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | +0.0000% | 2 extrude, 1 draft, 1 fillet → 2 extrude, 1 fillet | 8/8 | 2/2 | 8/8 | 0.00% | 2.2 s |
| drafted-pocket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 pocket, 1 draft → 1 extrude, 1 cut | 7/7 | 2/2 | 7/7 | 0.00% | 1.4 s |
| hole-stacks | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 5 hole → 1 extrude, 5 hole | 8/8 | 1/1 | 12/12 | 0.00% | 5.6 s |
| tapped-hole-m6 | **no** | 0.94 | **no** | **no** | 0 | differs | outside tolerance | 2.1286 mm | +0.0940% | 1 extrude, 1 tapped hole → 16 extrude | 0/2 | 0/0 | 0/0 | 4.68% | 17.7 s |
| threaded-rod-m10 | **no** | 0.12 | **no** | **no** | 0 | differs | outside tolerance | 4.1834 mm | -49.9848% | 1 extrude, 1 thread → 8 extrude | 0/2 | 0/0 | 0/0 | 87.10% | 60.1 s |
| partial-bolt-circle | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0093 mm | +0.0000% | 1 extrude, 1 hole, 1 pattern → 1 extrude, 1 hole, 1 pattern | 4/6 | 1/1 | 4/4 | 0.00% | 2.5 s |
| slot-row | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 1 extrude, 3 cut, 1 pattern → 1 extrude, 1 cut, 1 pattern | 6/7 | 2/2 | 6/6 | 0.00% | 3.0 s |
| mirrored-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 1 hole, 1 mirror → 1 extrude, 1 hole | 4/6 | 1/1 | 7/7 | 0.00% | 2.0 s |
| flange-oring-groove | yes | 0.86 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 3 extrude, 2 hole, 1 pattern → 1 revolve, 1 hole, 1 pattern | 3/9 | 0/0 | 6/6 | 0.00% | 4.2 s |
| shaft-circlip-groove | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve, 1 chamfer → 1 revolve, 1 chamfer | 3/6 | 0/0 | 6/6 | 0.00% | 2.6 s |
| bore-keyway-chamfered | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 hole, 1 cut, 1 chamfer → 1 extrude, 1 cut, 1 chamfer | 3/6 | 2/2 | 3/3 | 0.00% | 2.5 s |
| side-step | yes | 0.88 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 cut, 1 hole → 1 extrude, 1 hole | 6/6 | 1/1 | 6/6 | 0.00% | 1.7 s |
| boss-on-slope | yes | 1.00 | yes | **no** | 0 | differs | outside tolerance | 5.9920 mm | -0.0000% | 2 extrude → 2 extrude | 4/6 | 2/2 | 3/3 | 0.00% | 2.8 s |
| tower-segment-ports | **no** | 0.20 | yes | **no** | 0 | differs | outside tolerance | 11.3123 mm | -13.0224% | 3 revolve, 1 extrude, 3 pattern, 1 shell, 1 cut, 1 chamfer → 15 extrude | 0/17 | 0/0 | 0/0 | 49.53% | 28.4 s |
| three-way-hub | yes | 0.16 | yes | yes | 9 | differs | outside tolerance | 50.6153 mm | -46.3036% | 4 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer → 2 revolve, 3 pattern, 2 cut, 1 chamfer | 2/19 | 2/2 | 4/4 | 67.85% | 30.4 s |
| funnel-spoked | **no** | 0.95 | yes | **no** | 0 | differs | outside tolerance | 3.4789 mm | +5.3725% | 3 revolve, 1 extrude, 3 pattern, 1 chamfer → 1 revolve, 1 bridge (section across the axis), 1 chamfer, 1 lug (partial revolve), 1 circular pattern, 1 outline trim | 2/23 | 1/1 | 2/2 | 0.73% | 46.8 s |
| strainer-perforated | yes | 1.00 | yes | yes | 3 | differs | outside tolerance | 1.5094 mm | -1.3981% | 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer → 3 revolve, 4 pattern, 2 cut, 1 hole, 1 chamfer | 4/26 | 2/2 | 6/6 | 1.61% | 112.8 s |
| end-cap-drain | **no** | 0.93 | yes | **no** | 0 | differs | outside tolerance | 1.5225 mm | +2.3930% | 2 revolve, 1 chamfer, 1 extrude, 3 pattern, 1 hole, 1 cut → 1 revolve, 1 chamfer, 1 hole, 1 circular pattern, 1 side extrude | 4/24 | 1/1 | 2/2 | 5.39% | 107.9 s |
| elbow-90-bayonet | **no** | 0.01 | **no** | **no** | 0 | differs | outside tolerance | 27.4517 mm | +26.7730% | 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer → 18 extrude | 0/14 | 0/0 | 0/0 | 71.70% | 18.6 s |
| reducer-coupler | **no** | 0.95 | yes | **no** | 0 | differs | outside tolerance | 1.5234 mm | -1.2812% | 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer → 1 revolve, 2 fillet, 1 chamfer, 1 lug (partial revolve), 2 circular pattern, 1 slot (partial revolve cut) | 5/21 | 1/1 | 4/4 | 3.03% | 65.1 s |
| pump-impeller | yes | 0.36 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 1 revolve, 1 extrude, 2 pattern, 1 hole, 1 cut, 1 chamfer → 3 extrude, 2 pattern, 1 cut, 1 hole, 1 chamfer | 6/12 | 4/4 | 6/7 | 0.00% | 6.0 s |
| bulkhead-fitting | **no** | 0.24 | **no** | **no** | 0 | differs | outside tolerance | 5.2168 mm | -47.4170% | 1 extrude, 2 revolve, 1 hole, 1 thread, 1 chamfer → 10 extrude | 0/12 | 0/0 | 0/0 | 56.68% | 34.9 s |
| gland-nut | **no** | 0.31 | **no** | **no** | 0 | differs | outside tolerance | 0.9231 mm | -6.2296% | 1 extrude, 2 revolve, 1 tapped hole, 1 cut, 1 pattern, 1 chamfer → 16 extrude | 0/10 | 0/0 | 0/0 | 35.08% | 24.6 s |
| net-cup | **no** | 0.90 | yes | **no** | 0 | differs | outside tolerance | 2.0017 mm | +24.0282% | 1 revolve, 1 fillet, 1 chamfer, 2 cut, 2 pattern, 1 hole → 1 revolve, 1 fillet, 1 chamfer | 2/15 | 1/1 | 2/2 | 0.00% | 101.5 s |
| sensor-lid | **no** | 0.10 | yes | **no** | 0 | differs | outside tolerance | 30.2609 mm | +2.0275% | 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern → 4 extrude, 1 counterbored hole, 5 outline trim, 1 pocket, 4 hole (not made), 1 edge round | 5/26 | 4/4 | 7/8 | 52.67% | 70.6 s |

## Each part

### mount-plate

plate with rounded corners, 2x2 bolt-hole pattern and a centre bore.

- STL: 10190 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12357 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0089 mm (at [39.853, 20.279, 1.713]), rebuilt → original 0.0089 mm (at [39.838, 20.286, 4.395])
- Volume 29363.59 → 29363.59 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 6 plane; rebuilt 9 cylinder, 6 plane
- Features: original 1 extrude, 1 fillet, 2 hole, 1 pattern; rebuilt Base, Hole 1, Holes 2, Holes 2 pattern, Fillet 1
- Dimensions: plate_length 90 → base_length; plate_width 60 → base_width; plate_thickness 6 → base_height; corner_radius 6 → base_height; bolt_hole_diameter 5.5 → hole_2_diameter; bolt_inset 8 → **not found**; bore_diameter 22 → hole_1_diameter
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### l-bracket

L bracket with an inside bend fillet and two holes in each leg.

- STL: 11978 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8588 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0080 mm (at [12.71, 0.509, 30.468]), rebuilt → original 0.0078 mm (at [27.394, 30.059, 0.273])
- Volume 17567.93 → 17567.93 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cylinder, 8 plane; rebuilt 5 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 4 hole; rebuilt Base, Holes 1, Holes 2, Fillet 1
- Dimensions: bracket_width 40 → base_height_3; base_length 50 → base_length; upright_height 45 → base_height; bracket_thickness 5 → base_length_2; bend_radius 4 → fillet_1_radius; base_hole_diameter 6.5 → hole_1_diameter; upright_hole_diameter 5.5 → hole_2_diameter
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### flanged-bushing

turned bushing with a flange, chamfered bore and four flange holes.

- STL: 22474 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6162 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-18.916, 3.308, -1.179]), rebuilt → original 0.0095 mm (at [14.786, 2.137, 0.4])
- Volume 12460.87 → 12460.87 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 7 cylinder, 3 plane; rebuilt 1 cone, 7 cylinder, 3 plane
- Features: original 1 revolve, 1 chamfer, 1 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Chamfer 1
- Dimensions: flange_diameter 44 → **not found**; flange_thickness 5 → base_length_2; body_diameter 24 → **not found**; body_length 20 → **not found**; bore_diameter 14 → **not found**; flange_hole_diameter 4.5 → hole_1_diameter; bore_chamfer 1 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### v-pulley

turned V pulley with a 40 degree groove, a hub on one side and a bore.

- STL: 18274 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8200 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-16.25, 1.747, 18.991]), rebuilt → original 0.0000 mm (at [-16.25, 1.747, 18.991])
- Volume 21219.29 → 21219.29 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 3 plane; rebuilt 2 cone, 5 cylinder, 3 plane
- Features: original 1 revolve; rebuilt Base
- Dimensions: pulley_diameter 50 → **not found**; rim_width 14 → **not found**; hub_diameter 20 → **not found**; hub_length 8 → **not found**; bore_diameter 8 → **not found**; groove_depth 8 → **not found**
- Notes: the designer tree is within tolerance

### stepped-shaft

turned shaft with three diameters, chamfered ends and a shoulder fillet.

- STL: 19190 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5371 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [-5.274, 7.661, 8.496]), rebuilt → original 0.0084 mm (at [-6.43, 26.02, -7.659])
- Volume 20271.80 → 20271.80 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 1 other, 4 plane; rebuilt 2 cone, 3 cylinder, 1 other, 4 plane
- Features: original 1 revolve, 2 chamfer, 1 fillet; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: d1 20 → **not found**; l1 30 → base_height_3; d2 16 → **not found**; l2 40 → **not found**; d3 12 → **not found**; l3 25 → base_height_2; end_chamfer 1 → chamfer_1_distance; shoulder_radius 1.5 → fillet_1_radius
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### pillow-block

base with two bolt holes and a round-topped tower with a horizontal bore.

- STL: 14146 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12423 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [7.438, 23.85, 30.945]), rebuilt → original 0.0097 mm (at [35.25, 14.987, 8.981])
- Volume 51541.38 → 51541.38 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 1 extrude, 3 hole; rebuilt Base, Hole 1, Holes 2
- Dimensions: base_length 80 → **not found**; base_depth 30 → base_height; base_height 10 → **not found**; tower_width 36 → **not found**; bore_height 28 → **not found**; bore_diameter 16 → hole_1_diameter; bolt_hole_diameter 8.5 → hole_2_diameter; bolt_spacing 62 → **not found**
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### clamp-block

block with a shaft bore, a slot that splits it and a counterbored clamp screw across the slot.

- STL: 22246 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11718 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [2.747, 15.011, 34.75]), rebuilt → original 0.0098 mm (at [41.548, 13.612, 34.374])
- Volume 54303.10 → 54303.10 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 2 extrude, 2 hole, 1 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: block_length 50 → **not found**; block_depth 30 → base_height; block_height 40 → **not found**; bore_diameter 12 → **not found**; slot_width 2 → **not found**; screw_diameter 5.5 → hole_1_diameter; counterbore_diameter 10 → hole_1_counterbore_diameter; counterbore_depth 5 → hole_1_counterbore_depth; edge_chamfer 1 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### hex-standoff

hexagonal standoff, 10 mm across flats, with a through hole and chamfered ends.

- STL: 12792 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1098 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [-1.406, -1.56, 19.592]), rebuilt → original 0.0095 mm (at [-2.07, 0.353, 14.253])
- Volume 1453.47 → 1453.47 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 10 plane; rebuilt 1 cylinder, 10 plane
- Features: original 1 extrude, 1 hole, 2 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: across_flats 10 → **not found**; standoff_length 20 → base_height; hole_diameter 4.2 → hole_1_diameter; end_chamfer 0.5 → chamfer_1_distance
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### slotted-link

rounded-end link bar with a hole at each end and an adjustment slot.

- STL: 6462 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5322 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0079 mm (at [83.063, 9.519, 5.5]), rebuilt → original 0.0085 mm (at [76.418, -1.781, 3.0])
- Volume 9632.12 → 9632.12 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 6 plane; rebuilt 6 cylinder, 6 plane
- Features: original 2 extrude, 2 hole; rebuilt Base, Cut 1, Holes 1
- Dimensions: link_centres 80 → base_length; link_width 20 → base_width; link_thickness 6 → base_height; end_hole_diameter 8 → hole_1_diameter; slot_width 6 → base_height; slot_length 30 → cut_1_length
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### enclosure-lid

shelled lid, 2 mm walls, filleted top edges, two screw bosses inside.

- STL: 19010 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 15659 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [12.256, 27.676, 12.157]), rebuilt → original 0.0095 mm (at [13.385, 24.11, 0.843])
- Volume 15316.22 → 15316.22 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 15 plane; rebuilt 6 cylinder, 15 plane
- Features: original 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole; rebuilt Base, Fillet 1, Shell, Boss 1, Holes 1
- Dimensions: lid_length 80 → base_length; lid_width 50 → base_width; lid_height 15 → base_height; wall_thickness 2 → wall_thickness; top_radius 3 → fillet_1_radius; boss_diameter 7 → boss_1_diameter; boss_hole_diameter 2.5 → hole_1_diameter
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### u-channel

U channel with rounded wall tops, a long slot through both walls and four base holes.

- STL: 19686 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 37838 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0085 mm (at [39.083, 101.81, 15.607]), rebuilt → original 0.0085 mm (at [36.917, 18.19, 15.607])
- Volume 68460.97 → 68460.97 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 14 plane; rebuilt 12 cylinder, 14 plane
- Features: original 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern; rebuilt Base, Cut 1, Cut 2, Holes 1, Holes 1 pattern, Fillet 1
- Dimensions: channel_width 80 → base_length; channel_length 120 → base_height_3; base_thickness 4 → base_length_2; wall_thickness 4 → base_length_2; wall_height 40 → base_height; top_radius 1.5 → fillet_1_radius; slot_width 6 → cut_1_width; slot_length 80 → base_length; base_hole_diameter 4 → base_length_2
- Flex test: 12/12 ok
- Notes: the designer tree is within tolerance

### ribbed-tray

base plate with three cross ribs, each with a V notch cut from the top.

- STL: 1054 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 28086 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [25.906, 52.0, 20.184]), rebuilt → original 0.0000 mm (at [25.906, 52.0, 20.184])
- Volume 51960.00 → 51960.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 27 plane; rebuilt 27 plane
- Features: original 4 extrude, 1 cut; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Extrude 5, Extrude 6, Extrude 7
- Dimensions: tray_length 100 → **not found**; tray_width 60 → **not found**; base_thickness 4 → base_height; rib_thickness 4 → base_height; rib_height 30 → **not found**; notch_depth 18 → **not found**
- Flex test: 7/7 ok
- Notes: built by the routes (turned, extrusions, sides, sections): 0% of the STL's surface off both ways, against the designer tree's 73.83%

### rail-frame

base plate and two walls with windows, joined by three round rails across their tops.

- STL: 28780 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 29515 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [10.337, 78.039, 37.729]), rebuilt → original 0.0098 mm (at [7.254, 77.018, 39.676])
- Volume 56990.09 → 56990.09 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 32 plane; rebuilt 3 cylinder, 32 plane
- Features: original 3 extrude, 3 rail, 1 window; rebuilt Base, Extrude 2, Extrude 3
- Dimensions: frame_width 60 → **not found**; frame_length 100 → **not found**; base_thickness 5 → **not found**; wall_thickness 4 → base_height; wall_height 40 → **not found**; rail_diameter 6 → **not found**; window_length 20 → **not found**; window_height 18 → **not found**
- Flex test: 3/3 ok
- Notes: built by the routes (turned, extrusions, sides, sections): 0.45% of the STL's surface off both ways, against the designer tree's 4.79%

### arch-rack

U channel with three arches of round bars (posts and a top rail) standing on its walls.

- STL: 79466 triangles
- Plugin:     extra        6.30 mm2, max 0.809 mm at [-39.19117, 17.950911, 58.628181], box [-39.91745, 17.116964, 57.713634]..[-37.829521, 19.301077, 59.834785]
- Deviation: original → rebuilt 0.8444 mm (at [-39.149, 52.091, 59.061]), rebuilt → original 1.2047 mm (at [-40.0, 77.061, 59.37])
- Volume 64046.74 → 64094.13 mm³ (+0.0740%), area +0.3801%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 28 plane; rebuilt 23 cylinder, 106 plane
- Features: original 3 extrude, 6 post, 3 rail; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Extrude 5, Z trim 1
- Dimensions: channel_width 80 → **not found**; channel_length 100 → **not found**; base_thickness 4 → **not found**; wall_thickness 6 → **not found**; wall_height 20 → **not found**; bar_diameter 6 → **not found**; arch_height 60 → **not found**
- Flex test: 4/5 ok (failed: extrude_2_height +10%)
- Notes: built from the X side first / Z addition 1 was left out: none of its sketch's 43 region(s) is one to add (largest: 28.204 mm2 at [-36.999701678177146,49.99957338211773]; 28.204 mm2 at [-36.999699954760885,19.999574006368377]; 28.204 mm2 at [-36.999700088692165,79.99957430843584]) / Z addition 2 was left out: none of its sketch's 21 region(s) is one to add (largest: 434.358 mm2 at [-0.0002839801843317668,49.99942387469312]; 434.358 mm2 at [-0.000284217577944211,19.999424388336696]; 434.358 mm2 at [-0.00028398036396901387,79.99942401097769]) / Z trim 2 was left out: none of its sketch's 21 region(s) is one to cut (largest: 434.358 mm2 at [-0.0002839801843317668,49.99942387469312]; 434.358 mm2 at [-0.000284217577944211,19.999424388336696]; 434.358 mm2 at [-0.00028398036396901387,79.99942401097769]) / 1 outline trim(s) from the Z side / 72 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [-34.0, 77.030502, 58.527288], [-34.0, 47.030502, 58.527288], [-34.0, 17.030502, 58.527288], [34.0, 22.965387, 58.51344], [34.0, 52.965387, 58.51344], …) / the R3 round on 12 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at (40.000, 17.060, 58.741): one blend runs inside the band another takes off a face they share / still off the STL: 0.53% of its surface (172 mm²) is beyond the tolerance, in 197 region(s); the largest: material the STL doesn't have over 6.7 mm², up to 0.825 mm off, around (39.0, 22.0, 58.8); material the STL doesn't have over 6.7 mm², up to 0.825 mm off, around (39.0, 52.0, 58.8); material the STL doesn't have over 6.7 mm², up to 0.825 mm off, around (39.0, 82.0, 58.8) / built by the routes (turned, extrusions, sides, sections): 0.53% of the STL's surface off both ways, against the designer tree's 30.3%

### star-plate

six-pointed star plate with a centre hole.

- STL: 1928 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7015 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0089 mm (at [-4.258, 2.622, 0.79]), rebuilt → original 0.0070 mm (at [-3.647, 3.421, 0.594])
- Volume 15368.76 → 15368.76 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 14 plane; rebuilt 1 cylinder, 14 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole 1
- Dimensions: star_thickness 6 → base_height; outer_radius 40 → **not found**; inner_radius 22 → **not found**; hole_diameter 10 → hole_1_diameter
- Flex test: 2/2 ok
- Notes: the designer tree is within tolerance

### keyhole-plate

plate with a keyhole opening (a round hole running into a slot) and rounded corners.

- STL: 5432 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5736 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0070 mm (at [34.969, 13.523, 1.142]), rebuilt → original 0.0088 mm (at [34.981, 13.568, 1.221])
- Volume 11209.12 → 11209.12 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 8 plane; rebuilt 6 cylinder, 8 plane
- Features: original 1 extrude, 1 cut, 1 fillet; rebuilt Base, Cut 1, Fillet 1
- Dimensions: plate_length 60 → base_length; plate_width 40 → base_width; plate_thickness 5 → base_height; head_diameter 10 → **not found**; slot_width 5 → base_height; corner_radius 4 → fillet_1_radius
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### countersunk-strip

strip with three countersunk holes in a row.

- STL: 7126 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5043 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [76.942, 11.129, 1.188]), rebuilt → original 0.0000 mm (at [76.942, 11.129, 1.188])
- Volume 10370.58 → 10370.58 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 3 cylinder, 6 plane; rebuilt 3 cone, 3 cylinder, 6 plane
- Features: original 1 extrude, 1 countersunk hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern
- Dimensions: strip_length 90 → base_length; strip_width 20 → base_width; strip_thickness 6 → base_height; hole_diameter 4.5 → hole_1_diameter; countersink_diameter 9 → hole_1_countersink_diameter; hole_pitch 30 → hole_1_spacing
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### pocket-island

block with a rectangular pocket and a round island boss standing in it.

- STL: 2966 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 14248 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0093 mm (at [29.344, 29.125, 20.0]), rebuilt → original 0.0098 mm (at [28.003, 25.188, 14.096])
- Volume 53847.26 → 53847.26 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 12 plane; rebuilt 1 cylinder, 12 plane
- Features: original 1 extrude, 1 pocket, 1 boss; rebuilt Base, Pocket 1
- Dimensions: block_length 70 → base_length; block_width 50 → base_width; block_height 20 → base_height; pocket_depth 12 → pocket_1_depth; island_diameter 14 → **not found**
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### stepped-block

block with three steps down its length.

- STL: 142 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7800 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [33.333, 0.0, 3.333]), rebuilt → original 0.0000 mm (at [18.0, 0.0, 11.667])
- Volume 36000.00 → 36000.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 plane; rebuilt 10 plane
- Features: original 1 extrude; rebuilt Base
- Dimensions: block_width 30 → base_height; step_length 20 → base_length_2; step_rise 10 → base_height_2
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### t-slot-block

block with a T slot running its length and two blind holes from the top.

- STL: 6150 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 17508 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0073 mm (at [8.745, 7.725, 22.674]), rebuilt → original 0.0083 mm (at [8.715, 2.289, 23.454])
- Volume 79961.42 → 79961.42 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 16 plane; rebuilt 2 cylinder, 16 plane
- Features: original 1 extrude, 1 cut, 2 hole; rebuilt Base, Holes 1
- Dimensions: block_length 80 → base_height_4; block_width 40 → base_length; block_height 30 → base_height; slot_width 8 → base_height_2; slot_head_width 16 → base_length_4; hole_diameter 6 → hole_1_diameter
- Flex test: 11/11 ok
- Notes: the designer tree is within tolerance

### dovetail-slide

dovetail-section bar with two through holes.

- STL: 6088 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8701 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [62.145, 21.273, 1.37]), rebuilt → original 0.0000 mm (at [62.145, 21.273, 1.37])
- Volume 32168.76 → 32168.76 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 6 plane; rebuilt 2 cylinder, 6 plane
- Features: original 1 extrude, 2 hole; rebuilt Base, Holes 1
- Dimensions: slide_length 80 → base_height; base_width 40 → **not found**; top_width 28 → **not found**; slide_height 12 → **not found**; hole_diameter 5 → hole_1_diameter
- Flex test: 2/2 ok
- Notes: the designer tree is within tolerance

### gusset-angle

L angle stiffened by a triangular gusset in the middle.

- STL: 278 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11162 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [19.407, 0.0, 21.872]), rebuilt → original 0.0000 mm (at [19.407, 0.0, 21.872])
- Volume 24750.00 → 24750.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 11 plane; rebuilt 11 plane
- Features: original 2 extrude; rebuilt Base, Extrude 2, Extrude 3
- Dimensions: angle_length 60 → **not found**; leg 40 → **not found**; thickness 5 → extrude_2_height; gusset_thickness 5 → extrude_2_height
- Flex test: 3/3 ok
- Notes: built by the routes (turned, extrusions, sides, sections): 0% of the STL's surface off both ways, against the designer tree's 9.93%

### cross-plate

plus-shaped plate with rounded inside corners and a hole in each arm.

- STL: 8370 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8667 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0089 mm (at [-1.01, -27.175, 0.55]), rebuilt → original 0.0078 mm (at [-27.631, -1.84, 0.603])
- Volume 19034.18 → 19034.18 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 14 plane; rebuilt 8 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 1 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Fillet 1
- Dimensions: arm_length 80 → **not found**; arm_width 24 → base_length_2; plate_thickness 6 → base_height; inner_radius 5 → fillet_1_radius; hole_diameter 6 → base_height
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### washer

flat washer with a chamfered outer top edge.

- STL: 4142 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1525 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [-8.998, 1.25, -12.001]), rebuilt → original 0.0084 mm (at [-6.477, 0.575, 0.551])
- Volume 1710.73 → 1710.73 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 2 cylinder, 2 plane; rebuilt 1 cone, 2 cylinder, 2 plane
- Features: original 1 revolve, 1 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: outer_diameter 30 → base_diameter; inner_diameter 13 → hole_1_diameter; washer_thickness 3 → base_height; edge_chamfer 0.5 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### flatted-spacer

round spacer with two flats across it and a bore.

- STL: 20608 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3049 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [-5.329, -8.462, 1.489]), rebuilt → original 0.0085 mm (at [-7.724, -6.351, 1.722])
- Volume 6935.81 → 6935.81 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 4 plane; rebuilt 3 cylinder, 4 plane
- Features: original 1 extrude, 2 cut, 1 hole; rebuilt Base, Hole 1
- Dimensions: spacer_diameter 20 → base_width; spacer_length 30 → base_height; across_flats 16 → **not found**; bore_diameter 8 → hole_1_diameter
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### domed-knob

turned knob with a domed top, a grip step and a blind bore underneath.

- STL: 21326 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3178 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0093 mm (at [-7.858, 1.117, -1.502]), rebuilt → original 0.0096 mm (at [7.575, 0.0, -2.574])
- Volume 11961.64 → 11961.64 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 3 plane, 1 sphere; rebuilt 3 cylinder, 3 plane, 1 sphere
- Features: original 1 revolve, 1 hole; rebuilt Base
- Dimensions: knob_diameter 30 → **not found**; grip_height 12 → **not found**; dome_radius 20 → **not found**; stem_diameter 16 → **not found**; bore_diameter 6 → **not found**
- Notes: the designer tree is within tolerance

### keyed-pulley

turned flat-belt pulley with a hub, a bore and a keyway along the bore.

- STL: 12916 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4805 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0461 mm (at [-1.5, 0.094, 4.872]), rebuilt → original 0.6000 mm (at [-0.9, 0.0, 4.918])
- Volume 15134.64 → 15136.10 mm³ (+0.0097%), area +0.8048%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 6 plane; rebuilt 3 cylinder, 8 plane
- Features: original 1 revolve, 1 cut; rebuilt Revolve, X trim 1
- Dimensions: pulley_diameter 40 → **not found**; rim_width 12 → **not found**; hub_diameter 18 → **not found**; hub_length 6 → **not found**; bore_diameter 10 → **not found**; key_width 3 → **not found**
- Notes: X addition 1 was left out: none of its sketch's 3 region(s) is one to add (largest: 204.980 mm2 at [7.063511980123303,-11.796598299596493]; 185.473 mm2 at [6.859744115694809,12.463147848604258]; 19.470 mm2 at [9.0,5.4591665115]) / 1 outline trim(s) from the X side / Z trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 517.521 mm2 at [-2.098928005657418e-12,7.180498331058644]; 19.844 mm2 at [7.310434789487999,15.000000000000004]; 19.843 mm2 at [-7.310386192016003,15.000000000000004]) / still off the STL: 0.00% of its surface (0 mm²) is beyond the tolerance, in 0 region(s); the worst point is 0.600 mm off / built by the routes (turned, extrusions, sides, sections): 0.19% of the STL's surface off both ways, against the designer tree's 1.95%

### keyed-shaft

round shaft with a keyway milled along its top and chamfered ends.

- STL: 14468 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3537 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [14.737, 6.543, 4.603]), rebuilt → original 0.0096 mm (at [59.0, 6.462, -4.716])
- Volume 11585.37 → 11585.37 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 1 cylinder, 7 plane; rebuilt 2 cone, 1 cylinder, 7 plane
- Features: original 1 extrude, 1 pocket, 2 chamfer; rebuilt Base, Pocket 1, Chamfer 1
- Dimensions: shaft_diameter 16 → base_diameter; shaft_length 60 → base_height; key_width 5 → pocket_1_width; key_depth 3 → pocket_1_depth; key_length 30 → pocket_1_length; end_chamfer 1 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### hex-bolt-blank

hex head on a round shank, the shank end chamfered.

- STL: 10064 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1835 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [4.39, 2.393, 30.206]), rebuilt → original 0.0096 mm (at [4.795, 1.416, 15.26])
- Volume 4093.50 → 4093.50 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 9 plane; rebuilt 1 cone, 1 cylinder, 9 plane
- Features: original 2 extrude, 1 chamfer; rebuilt Base, Boss 1, Chamfer 1
- Dimensions: across_flats 17 → **not found**; head_height 7 → base_height; shank_diameter 10 → boss_1_diameter; shank_length 30 → boss_1_height; end_chamfer 1 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### flanged-pipe

tube with a flange at each end, each with four bolt holes.

- STL: 35538 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 20750 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-23.742, -18.339, 0.0]), rebuilt → original 0.0099 mm (at [-1.337, -29.97, 0.0])
- Volume 39357.87 → 39357.87 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 plane; rebuilt 12 cylinder, 4 plane
- Features: original 3 extrude, 3 hole, 2 pattern; rebuilt Base, Holes 1, Holes 1 pattern
- Dimensions: pipe_diameter 30 → **not found**; bore_diameter 24 → **not found**; pipe_length 60 → base_height; flange_diameter 60 → base_height; flange_thickness 6 → base_height_2; bolt_hole_diameter 6 → base_height_2
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### funnel

thin-walled turned funnel: a cone of 2 mm wall running into a spout.

- STL: 24086 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9889 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [-3.464, 18.405, 2.0]), rebuilt → original 0.0100 mm (at [-23.771, 50.0, -18.302])
- Volume 7665.49 → 7665.49 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 2 cylinder, 2 plane; rebuilt 2 cone, 2 cylinder, 2 plane
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: mouth_diameter 60 → **not found**; spout_diameter 12 → **not found**; wall 2 → **not found**; cone_height 30 → **not found**; spout_length 20 → **not found**
- Notes: (0.91, 0.00, 0.42) addition 6 was left out: none of its sketch's 84 region(s) is one to add (largest: 136.147 mm2 at [0.01027299200566147,35.41896536386081]; 0.793 mm2 at [-1.6073693242494442,24.343038829930272]; 0.124 mm2 at [2.8242172093179776,27.07785969330573]) / side extrusion(s) from the (0.91, 0.00, 0.42) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.004 mm before, 1.125 mm after; volume +0.06% before, +2.69% after) / (0.91, 0.00, 0.42) trim 3 was left out: none of its sketch's 17 region(s) is one to cut (largest: 149.509 mm2 at [8.159542656537909,20.517853716222447]; 149.504 mm2 at [-8.158558284810157,20.51380787921976]; 43.806 mm2 at [-8.300930453457307,17.148741040137615]) / (0.91, 0.00, 0.42) trim 4 was left out: none of its sketch's 17 region(s) is one to cut (largest: 149.509 mm2 at [8.159542971225436,20.517853716526073]; 149.504 mm2 at [-8.158557969903313,20.5138078783771]; 43.806 mm2 at [-8.300930139410022,17.14874104124258]) / (0.91, 0.00, 0.42) trim 5 was tried and left out: it changes nothing / (0.91, 0.00, 0.42) trim 7 was tried and left out: it changes nothing / outline trim(s) from the (0.91, 0.00, 0.42) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.004 mm before, 0.036 mm after; volume +0.06% before, -0.16% after) / built by the routes (turned, extrusions, sides, sections): 0% of the STL's surface off both ways, against the designer tree's 79.83%

### round-end-pin

turned pin with hemispherical ends and a retaining groove.

- STL: 20262 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1614 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-0.571, 49.271, -2.528]), rebuilt → original 0.0000 mm (at [-0.571, 49.271, -2.528])
- Volume 3608.64 → 3608.64 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane, 2 sphere; rebuilt 3 cylinder, 2 plane, 2 sphere
- Features: original 1 revolve; rebuilt Base
- Dimensions: pin_diameter 10 → **not found**; pin_length 50 → **not found**; groove_width 2 → **not found**; groove_depth 1 → **not found**
- Notes: the designer tree is within tolerance

### drafted-boss

plate with a 5 degree drafted round boss and a hole through it.

- STL: 9258 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9609 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-8.96, 4.106, 6.594]), rebuilt → original 0.0000 mm (at [-8.96, 4.106, 6.594])
- Volume 21115.71 → 21115.71 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 7 plane; rebuilt 1 cone, 1 cylinder, 7 plane
- Features: original 2 extrude, 1 hole; rebuilt Base, Boss 1, Hole 1
- Dimensions: plate_size 60 → base_length; plate_thickness 5 → base_height; boss_diameter 20 → boss_1_diameter; boss_height 15 → boss_1_height; draft_angle 5 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### chamfered-cube

cube with all twelve edges chamfered.

- STL: 404 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4972 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [3.444, 29.333, 28.667]), rebuilt → original 0.0000 mm (at [3.444, 29.333, 28.667])
- Volume 26328.00 → 26328.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 18 plane; rebuilt 18 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: cube_size 30 → base_length; edge_chamfer 2 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### filleted-cube

cube with all twelve edges rounded.

- STL: 43798 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4926 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [0.883, 0.875, 5.644]), rebuilt → original 0.0098 mm (at [29.117, 5.644, 0.875])
- Volume 26340.85 → 26340.85 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 6 plane, 8 sphere; rebuilt 12 cylinder, 6 plane, 8 sphere
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: cube_size 30 → base_length; edge_radius 3 → fillet_1_radius
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### hinge-leaf

hinge leaf: a plate with a gapped knuckle along one edge and a pin hole through it.

- STL: 23140 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4444 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [14.064, -0.041, 8.0]), rebuilt → original 0.0098 mm (at [3.573, 1.478, 4.256])
- Volume 5733.54 → 5733.54 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 8 plane; rebuilt 4 cylinder, 8 plane
- Features: original 2 extrude, 1 cut, 1 hole; rebuilt Base, Step 1, Boss 1, Boss 2, Hole 1
- Dimensions: leaf_length 50 → base_length; leaf_width 30 → **not found**; leaf_thickness 3 → base_width; knuckle_diameter 8 → **not found**; pin_diameter 3 → base_width; gap_width 10 → step_1_length
- Flex test: 9/9 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree is within tolerance

### bearing-housing

base plate with a round boss lying across it, bored through, and two base holes.

- STL: 13274 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13356 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [6.118, 1.293, 20.859]), rebuilt → original 0.0099 mm (at [4.435, 9.083, 40.067])
- Volume 54440.26 → 54440.26 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 2 extrude, 3 hole; rebuilt Base, Hole 1, Holes 2
- Dimensions: base_length 80 → **not found**; base_width 30 → base_height; base_height 10 → **not found**; boss_diameter 40 → **not found**; bore_diameter 22 → hole_1_diameter; axis_height 30 → base_height; bolt_hole_diameter 8 → hole_2_diameter
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### lattice-plate

plate with a 3 x 3 grid of square windows.

- STL: 576 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11776 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [4.333, 4.333, 0.0]), rebuilt → original 0.0000 mm (at [4.333, 4.333, 0.0])
- Volume 16384.00 → 16384.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 42 plane; rebuilt 42 plane
- Features: original 1 extrude, 1 pocket, 1 pattern; rebuilt Base, Cut 1, Cut 1 pattern
- Dimensions: plate_size 80 → base_length; plate_thickness 4 → base_height; window_size 16 → cut_1_length; window_pitch 24 → cut_1_spacing
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### slotted-disc

disc with six radial slots round a centre hole.

- STL: 15590 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11303 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [-0.14, -40.0, 1.536]), rebuilt → original 0.0096 mm (at [-32.632, -23.133, 1.536])
- Volume 20839.02 → 20839.02 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 14 cylinder, 14 plane; rebuilt 14 cylinder, 14 plane
- Features: original 1 extrude, 1 cut, 1 pattern, 1 hole; rebuilt Base, Cut 1, Cut 1 pattern, Hole 1
- Dimensions: disc_diameter 80 → base_diameter; disc_thickness 5 → base_height; slot_width 6 → cut_1_width; slot_length 16 → cut_1_length; centre_hole 12 → hole_1_diameter
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### cable-clip

cable clip: a split ring standing on a flat tab with a screw hole.

- STL: 9952 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1452 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-3.556, 5.526, 14.03]), rebuilt → original 0.0093 mm (at [4.011, 3.048, 13.737])
- Volume 1198.43 → 1198.43 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 2 extrude, 2 cut, 1 hole; rebuilt Base, Hole 1
- Dimensions: clip_inner_diameter 10 → base_height; clip_outer_diameter 14 → **not found**; clip_width 10 → base_height; tab_length 30 → **not found**; tab_thickness 2 → **not found**; gap 4 → hole_1_diameter; screw_hole 4 → hole_1_diameter
- Flex test: 2/2 ok
- Notes: the designer tree is within tolerance

### corner-bracket

three square plates meeting at a corner, a hole in each.

- STL: 6544 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9657 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [26.214, 1.286, 26.016]), rebuilt → original 0.0000 mm (at [26.214, 1.286, 26.016])
- Volume 17004.71 → 17004.71 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 9 plane; rebuilt 3 cylinder, 9 plane
- Features: original 3 extrude, 3 hole; rebuilt Base, Step 1, Hole 1, Hole 2, Hole 3
- Dimensions: plate_size 40 → base_length; plate_thickness 4 → **not found**; hole_diameter 6 → hole_1_diameter
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### cross-drilled

round bar with two holes drilled across it at right angles, at different heights.

- STL: 30176 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6460 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [13.38, 6.781, 37.469]), rebuilt → original 0.0095 mm (at [-14.78, 2.561, 7.208])
- Volume 25285.46 → 25285.46 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane; rebuilt 3 cylinder, 2 plane
- Features: original 1 extrude, 2 hole; rebuilt Base, Hole 1, Hole 2
- Dimensions: bar_diameter 30 → base_diameter; bar_length 40 → base_height; cross_hole_diameter 8 → hole_1_diameter
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### wedge

wedge block with a sloped top and a hole through its base.

- STL: 3062 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7498 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [48.364, 17.161, 0.054]), rebuilt → original 0.0000 mm (at [48.364, 17.161, 0.054])
- Volume 35597.88 → 35597.88 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole 1
- Dimensions: wedge_length 60 → **not found**; wedge_width 30 → base_height; low_height 10 → **not found**; high_height 30 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### grooved-standoff

turned standoff with a relief groove, chamfered ends and a tapping hole each end.

- STL: 24774 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1640 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [0.572, 10.0, 2.021]), rebuilt → original 0.0099 mm (at [1.63, 20.0, 1.324])
- Volume 3023.66 → 3023.66 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 6 plane; rebuilt 2 cone, 5 cylinder, 6 plane
- Features: original 1 revolve, 2 chamfer, 2 hole; rebuilt Base, Chamfer 1
- Dimensions: standoff_diameter 12 → **not found**; standoff_length 30 → **not found**; groove_width 2 → base_height_2; groove_depth 1 → base_length_2; tap_hole 4.2 → **not found**; end_chamfer 0.8 → chamfer_1_distance
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### u-handle

U-shaped handle with rounded inside corners and a screw hole in each foot.

- STL: 6414 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4831 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [74.782, 6.379, 5.0]), rebuilt → original 0.0095 mm (at [74.782, 5.621, 5.0])
- Volume 9107.56 → 9107.56 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 2 hole; rebuilt Base, Holes 1, Fillet 1
- Dimensions: handle_span 80 → **not found**; handle_height 30 → **not found**; bar_thickness 6 → base_length_2; handle_width 12 → base_length_4; inner_radius 4 → fillet_1_radius; screw_hole 4.5 → hole_1_diameter
- Flex test: 11/11 ok
- Notes: the designer tree is within tolerance

### snap-hook

snap-fit hook: a thin cantilever on a base with a sloped catch at its tip.

- STL: 134 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1357 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [8.667, 1.333, 37.333]), rebuilt → original 0.0000 mm (at [8.667, 1.333, 37.333])
- Volume 1536.00 → 1536.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 plane; rebuilt 12 plane
- Features: original 1 extrude; rebuilt Base
- Dimensions: base_length 20 → **not found**; beam_length 30 → **not found**; beam_thickness 2 → **not found**; hook_depth 2 → **not found**; hook_width 8 → base_height
- Flex test: 1/1 ok
- Notes: the designer tree is within tolerance

### heat-sink

heat sink: a base plate with eight thin fins.

- STL: 1842 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 18160 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [3.99, 13.273, 0.0]), rebuilt → original 0.0000 mm (at [6.0, 10.902, 10.248])
- Volume 20800.00 → 20800.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 38 plane; rebuilt 38 plane
- Features: original 2 extrude, 1 pattern; rebuilt Base
- Dimensions: base_length 50 → base_length; base_width 40 → base_height_3; base_thickness 4 → base_length_11; fin_thickness 2 → base_length_2; fin_height 20 → base_height; fin_pitch 6 → **not found**
- Flex test: 12/12 ok
- Notes: the designer tree is within tolerance

### sloped-block

block with a large 45 degree chamfer along one top edge and a pocket in one side.

- STL: 142 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 10594 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [28.74, 31.542, 0.0]), rebuilt → original 0.0000 mm (at [14.627, 25.335, 0.0])
- Volume 66480.00 → 66480.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 plane; rebuilt 12 plane
- Features: original 1 extrude, 1 chamfer, 1 pocket; rebuilt Base, Extrude 2, Extrude 3
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 30 → **not found**; slope 12 → **not found**; pocket_depth 6 → **not found**
- Flex test: 3/3 ok
- Notes: built by the routes (turned, extrusions, sides, sections): 0% of the STL's surface off both ways, against the designer tree's 5.15%

### round-top-plate

plate with rounded corners and its whole top edge rounded.

- STL: 16742 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9646 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0075 mm (at [0.832, 45.552, 5.555]), rebuilt → original 0.0075 mm (at [79.168, 4.448, 5.555])
- Volume 31351.51 → 31351.51 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 6 plane; rebuilt 8 cylinder, 4 other, 6 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: plate_length 80 → base_length; plate_width 50 → base_width; plate_thickness 8 → base_height; corner_radius 8 → base_height; top_radius 2 → fillet_2_radius
- Flex test: 3/5 ok (failed: base_length +10%, base_width +10%)
- Notes: the designer tree is within tolerance

### chamfer-top-block

block with all four top edges chamfered, the vertical edges left sharp.

- STL: 302 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8559 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [10.5, 39.333, 18.667]), rebuilt → original 0.0000 mm (at [10.5, 39.333, 18.667])
- Volume 47610.67 → 47610.67 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 plane; rebuilt 10 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; top_chamfer 2 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### filleted-boss

plate with a round boss, a concave fillet round its foot and its top edge rounded.

- STL: 9728 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9464 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [4.991, -8.666, 17.277]), rebuilt → original 0.0093 mm (at [7.812, -6.243, 10.072])
- Volume 26412.55 → 26412.55 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 2 other, 7 plane; rebuilt 1 cylinder, 2 other, 7 plane
- Features: original 2 extrude, 2 fillet; rebuilt Base, Boss 1, Fillet 1, Fillet 2
- Dimensions: plate_size 60 → base_length; plate_thickness 6 → base_height; boss_diameter 20 → boss_1_diameter; boss_height 15 → boss_1_height; foot_radius 3 → fillet_1_radius; top_radius 1.5 → fillet_2_radius
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### chamfered-holes

plate with four holes, each with its top edge chamfered.

- STL: 15008 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7709 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [58.551, 29.833, 0.851]), rebuilt → original 0.0000 mm (at [58.551, 29.833, 0.851])
- Volume 20737.05 → 20737.05 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 4 cylinder, 6 plane; rebuilt 4 cone, 4 cylinder, 6 plane
- Features: original 1 extrude, 1 hole, 1 pattern, 1 chamfer; rebuilt Base, Holes 1, Holes 1 pattern, Chamfer 1
- Dimensions: plate_length 70 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; hole_diameter 8 → base_height; hole_chamfer 1 → chamfer_1_distance
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### two-distance-chamfer

block with one edge chamfered unequally: 6 mm one way, 3 mm the other.

- STL: 120 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6867 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [23.861, 7.71, 0.0]), rebuilt → original 0.0000 mm (at [23.861, 7.71, 0.0])
- Volume 37050.00 → 37050.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 7 plane; rebuilt 7 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: block_length 50 → base_length; block_width 30 → base_width; block_height 25 → base_height; chamfer_a 6 → chamfer_1_distance; chamfer_b 3 → chamfer_1_distance2
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### filleted-pocket

block with a pocket whose vertical corners are rounded and whose floor edges are filleted.

- STL: 12204 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13166 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [57.294, 39.012, 12.172]), rebuilt → original 0.0000 mm (at [57.294, 39.012, 12.172])
- Volume 55435.12 → 55435.12 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 11 plane; rebuilt 8 cylinder, 4 other, 11 plane
- Features: original 1 extrude, 1 pocket, 2 fillet; rebuilt Base, Pocket 1, Fillet 1, Fillet 2
- Dimensions: block_length 70 → base_length; block_width 50 → base_width; block_height 20 → base_height; pocket_depth 10 → pocket_1_depth; corner_radius 6 → fillet_1_radius; floor_radius 2 → fillet_2_radius
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### round-and-chamfer

block with one top edge rounded and the next one chamfered.

- STL: 4676 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9149 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [0.928, 3.064, 29.606]), rebuilt → original 0.0000 mm (at [0.928, 3.064, 29.606])
- Volume 59331.75 → 59331.75 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: block_length 50 → base_length; block_width 40 → base_width; block_height 30 → base_height; edge_radius 5 → fillet_1_radius; edge_chamfer 4 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### bent-bracket

L bracket bent like sheet: inside bend R4, outside bend R8.

- STL: 5622 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5233 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [11.759, 4.0, 31.007]), rebuilt → original 0.0000 mm (at [11.759, 4.0, 31.007])
- Volume 8810.97 → 8810.97 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 8 plane; rebuilt 2 cylinder, 8 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: bracket_width 30 → base_height_3; leg 40 → base_length; thickness 4 → base_length_2; inside_radius 4 → base_length_2; outside_radius 8 → fillet_2_radius
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### rounded-slot

plate with a through slot whose top edges are rounded.

- STL: 8958 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7276 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0063 mm (at [50.0, 14.994, 6.635]), rebuilt → original 0.0051 mm (at [15.202, 18.594, 2.276])
- Volume 19326.52 → 19326.52 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 2 other, 8 plane; rebuilt 4 cylinder, 2 other, 8 plane
- Features: original 1 extrude, 1 cut, 1 fillet; rebuilt Base, Cut 1, Fillet 1
- Dimensions: plate_length 70 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_length 40 → base_width; slot_width 10 → cut_1_width; slot_edge_radius 1.5 → fillet_1_radius
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### round-puck

round puck with its top edge rounded and its bottom edge chamfered.

- STL: 19002 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4118 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [16.357, 11.508, 2.812]), rebuilt → original 0.0098 mm (at [-0.012, 20.0, 3.092])
- Volume 18477.14 → 18477.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 1 other, 2 plane; rebuilt 1 cone, 1 cylinder, 1 other, 2 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: puck_diameter 40 → base_diameter; puck_height 15 → base_height; top_radius 3 → fillet_1_radius; bottom_chamfer 1.5 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### block-round-then-chamfer

block with its vertical edges rounded R5, then its top outline chamfered 2 round the rounds.

- STL: 8532 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8356 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0006 mm (at [59.163, 37.769, 14.275]), rebuilt → original 0.0005 mm (at [0.83, 2.241, 14.267])
- Volume 47196.34 → 47196.34 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 4 cylinder, 10 plane; rebuilt 4 cone, 4 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; corner_radius 5 → fillet_1_radius; top_chamfer 2 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### block-chamfer-then-round

block with its top edges chamfered 2, then its vertical edges rounded R5 (B1 in the other order).

- STL: 7542 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8368 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [2.472, 0.686, 16.891]), rebuilt → original 0.0094 mm (at [59.314, 2.472, 16.891])
- Volume 47214.71 → 47214.71 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 10 plane; rebuilt 4 cylinder, 10 plane
- Features: original 1 extrude, 1 chamfer, 1 fillet; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; corner_radius 5 → fillet_1_radius; top_chamfer 2 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### block-all-round

block with every edge rounded R3, rolling-ball spheres at the corners.

- STL: 45234 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4726 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [39.161, 28.074, 18.778]), rebuilt → original 0.0000 mm (at [39.161, 28.074, 18.778])
- Volume 23340.85 → 23340.85 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 6 plane, 8 sphere; rebuilt 12 cylinder, 6 plane, 8 sphere
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 40 → base_length; block_width 30 → base_width; block_height 20 → base_height; edge_radius 3 → fillet_1_radius
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### block-all-chamfer

block with every edge chamfered 2, a small triangle at each corner.

- STL: 508 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4772 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [39.333, 4.889, 18.667]), rebuilt → original 0.0000 mm (at [39.333, 4.889, 18.667])
- Volume 23328.00 → 23328.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 18 plane; rebuilt 18 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: block_length 40 → base_length; block_width 30 → base_width; block_height 20 → base_height; edge_chamfer 2 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### block-three-blends

block with vertical edges R6, its top outline rounded R3 and its bottom outline chamfered 1.5.

- STL: 16320 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8113 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0008 mm (at [54.529, 38.607, 0.14]), rebuilt → original 0.0007 mm (at [54.662, 38.598, 0.149])
- Volume 46813.81 → 46813.81 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 8 cylinder, 4 other, 10 plane; rebuilt 4 cone, 8 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 chamfer; rebuilt Base, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; corner_radius 6 → fillet_1_radius; top_radius 3 → fillet_2_radius; bottom_chamfer 1.5 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### block-setback-corners

block with every edge rounded R3 and its corners set back 6 with curvature-continuous patches.

- STL: 43620 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4714 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [19.718, 29.062, 0.821]), rebuilt → original 0.0080 mm (at [38.887, 1.352, 1.743])
- Volume 23320.35 → 23320.35 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 8 other, 6 plane; rebuilt 12 cylinder, 8 other, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Blend round 1
- Dimensions: block_length 40 → **not found**; block_width 30 → **not found**; block_height 20 → base_height; edge_radius 3 → blend_round_1_radius; setback 6 → blend_round_1_setback
- Flex test: 3/3 ok
- Notes: built by the routes (turned, extrusions, sides, sections): 0.11% of the STL's surface off both ways, against the designer tree's 2.78%

### block-variable-round

block with one top edge rounded with a radius running from 2 to 6.

- STL: 3726 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8688 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [16.793, 1.594, 19.598]), rebuilt → original 0.0000 mm (at [16.793, 1.594, 19.598])
- Volume 47777.14 → 47777.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 other, 6 plane; rebuilt 1 other, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; start_radius 2 → fillet_1_radius; end_radius 6 → fillet_1_radius2
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### pocket-floor-and-rim

plate with a rounded-rectangle pocket, its floor edges filleted R2 and its rim chamfered 1.

- STL: 8402 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12998 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0008 mm (at [20.002, 40.074, 6.125]), rebuilt → original 0.0008 mm (at [20.005, 40.186, 6.125])
- Volume 40972.40 → 40972.40 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 8 cylinder, 4 other, 15 plane; rebuilt 4 cone, 8 cylinder, 4 other, 15 plane
- Features: original 1 extrude, 1 pocket, 2 fillet, 1 chamfer; rebuilt Base, Pocket 1, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: plate_length 80 → base_length; plate_width 60 → base_width; plate_thickness 10 → base_height; pocket_length 40 → pocket_1_length; pocket_width 30 → pocket_1_width; pocket_depth 6 → pocket_1_depth; corner_radius 5 → fillet_1_radius; floor_radius 2 → fillet_2_radius; rim_chamfer 1 → chamfer_1_distance
- Flex test: 7/9 ok (failed: pocket_1_length +10%, pocket_1_width +10%)
- Notes: the designer tree is within tolerance

### boss-fillet-chamfer

plate with a round boss, a fillet R3 at its foot and its top edge chamfered 1.

- STL: 5490 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9278 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [2.75, 9.614, 15.609]), rebuilt → original 0.0093 mm (at [-2.77, 9.609, 10.209])
- Volume 25469.03 → 25469.03 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 1 other, 7 plane; rebuilt 1 cone, 1 cylinder, 1 other, 7 plane
- Features: original 2 extrude, 1 fillet, 1 chamfer; rebuilt Base, Boss 1, Fillet 1, Chamfer 1
- Dimensions: plate_size 60 → base_length; plate_thickness 6 → base_height; boss_diameter 20 → boss_1_diameter; boss_height 12 → boss_1_height; foot_radius 3 → fillet_1_radius; top_chamfer 1 → chamfer_1_distance
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### turned-pin-blends

turned pin: a Ø12 shank and Ø18 head, both ends chamfered 1, the shoulder filleted R1, a groove with R0.5 corners.

- STL: 23746 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 2544 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0078 mm (at [-4.999, 16.121, -0.111]), rebuilt → original 0.0084 mm (at [-0.963, 44.464, -8.948])
- Volume 6931.72 → 6931.72 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 5 plane; rebuilt 2 cone, 4 cylinder, 3 other, 5 plane
- Features: original 1 revolve, 2 chamfer, 2 fillet; rebuilt Base, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: shank_diameter 12 → **not found**; head_diameter 18 → **not found**; shank_length 40 → **not found**; head_length 10 → base_height_3; groove_depth 1 → base_length_2; groove_width 3 → base_length_3; end_chamfer 1 → base_length_2; shoulder_radius 1 → base_length_2; groove_radius 0.5 → fillet_2_radius
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### l-bracket-blends

L bracket with its inside bend filleted R4 and outside rounded R8, two holes in the base chamfered 0.5.

- STL: 9214 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9924 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [1.702, 18.138, 3.068]), rebuilt → original 0.0097 mm (at [3.068, 21.862, 1.702])
- Volume 24203.70 → 24203.70 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 8 plane; rebuilt 2 cone, 4 cylinder, 8 plane
- Features: original 2 extrude, 2 fillet, 2 hole, 1 chamfer; rebuilt Base, Holes 1, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: base_length 60 → base_length; bracket_width 40 → base_height_3; thickness 6 → base_length_2; upright_height 50 → base_height; inside_radius 4 → fillet_2_radius; outside_radius 8 → fillet_1_radius; hole_diameter 6 → base_length_2; hole_chamfer 0.5 → chamfer_1_distance
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### slot-round-and-chamfer

plate with a through slot, the slot's top edge rounded R1.5 and its bottom edge chamfered 0.5.

- STL: 7418 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7401 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [21.27, 21.445, 3.5]), rebuilt → original 0.0097 mm (at [46.837, 16.447, 6.5])
- Volume 20677.14 → 20677.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 10 plane; rebuilt 2 cone, 4 cylinder, 2 other, 10 plane
- Features: original 1 extrude, 1 cut, 1 fillet, 1 chamfer; rebuilt Base, Cut 1, Fillet 1, Chamfer 1
- Dimensions: plate_length 70 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_length 28 → **not found**; slot_width 8 → base_height; slot_round 1.5 → fillet_1_radius; slot_chamfer 0.5 → chamfer_1_distance
- Flex test: 7/7 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree is within tolerance

### star-plate-blends

five-point star plate, its vertical corners R2 (convex and concave) and its top edge R1 all round.

- STL: 20608 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3973 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0059 mm (at [-14.465, -4.887, 6.255]), rebuilt → original 0.0059 mm (at [-14.465, -4.887, 0.745])
- Volume 10402.24 → 10402.24 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 20 cylinder, 10 other, 12 plane; rebuilt 20 cylinder, 10 other, 12 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: outer_radius 30 → **not found**; inner_radius 15 → **not found**; plate_thickness 8 → base_height; corner_radius 2 → fillet_1_radius; top_radius 1 → fillet_2_radius
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### angle-chamfer

block with one top edge chamfered 4 mm at 30 degrees.

- STL: 146 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6906 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0054 mm (at [16.667, 1.333, 23.46]), rebuilt → original 0.0081 mm (at [0.0, 0.0, 22.7])
- Volume 37269.06 → 37270.00 mm³ (+0.0025%), area +0.0040%, bounding box within 0.0000 mm
- Faces: original 7 plane; rebuilt 7 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: block_length 50 → base_length; block_width 30 → base_width; block_height 25 → base_height; chamfer_distance 4 → chamfer_1_distance; chamfer_angle 30 → base_width
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### hex-cone-chamfer

hex prism 20 across flats whose top corners are turned off by a 30 degree cone, as a nut's are.

- STL: 5848 triangles
- Plugin:     extra        1.94 mm2, max 0.447 mm at [-5.609889, -9.19769, 14.553418], box [-6.350412, -9.77001, 14.394348]..[-3.326459, -8.329392, 14.825283]
- Deviation: original → rebuilt 0.5216 mm (at [-10.9, 0.0, 14.478]), rebuilt → original 0.7760 mm (at [-11.55, 0.0, 15.0])
- Volume 5187.47 → 5197.05 mm³ (+0.1847%), area +0.9585%, bounding box within 0.0030 mm
- Faces: original 6 cone, 8 plane; rebuilt 8 plane
- Features: original 1 extrude, 1 revolve; rebuilt Base
- Dimensions: across_flats 20 → **not found**; prism_height 15 → base_height; chamfer_angle 30 → **not found**
- Flex test: 1/1 ok
- Notes: still off the STL: 0.70% of its surface (12 mm²) is beyond the tolerance, in 10 region(s); the largest: material the STL doesn't have over 2.1 mm², up to 0.447 mm off, around (10.5, 0.0, 14.7); material the STL doesn't have over 2.0 mm², up to 0.448 mm off, around (-10.5, 0.0, 14.7); material the STL doesn't have over 2.0 mm², up to 0.447 mm off, around (5.2, -9.2, 14.7) / built by the routes (turned, extrusions, sides, sections): 1.41% of the STL's surface off both ways, against the designer tree's 100%

### ridge-round

prism with a roof-shaped section (slopes of 30 degrees), its 120 degree ridge rounded R2.

- STL: 3380 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6560 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0019 mm (at [20.378, 21.202, 48.727]), rebuilt → original 0.0010 mm (at [20.543, 21.157, 48.669])
- Volume 31536.25 → 31536.25 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: prism_length 50 → base_height; prism_width 40 → **not found**; wall_height 10 → **not found**; roof_slope 30 → **not found**; ridge_radius 2 → fillet_1_radius
- Flex test: 2/2 ok
- Notes: the designer tree is within tolerance

### t-slot-inside-rounds

block with a T-slot along it, the four inside corners of the slot's head filleted R1.

- STL: 12906 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12813 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0059 mm (at [16.657, 0.551, 10.067]), rebuilt → original 0.0059 mm (at [16.067, 39.449, 10.657])
- Volume 56034.34 → 56034.34 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 2 cut, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_height_4; block_height 30 → base_height; neck_width 12 → **not found**; head_width 28 → **not found**; inside_radius 1 → fillet_1_radius
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### patterned-filleted-bosses

plate with four round bosses, each with a foot fillet R1, the boss and its fillet patterned 2 x 2.

- STL: 14876 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12232 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [62.596, 19.384, 7.389]), rebuilt → original 0.0094 mm (at [12.024, 10.982, 12.833])
- Volume 31341.45 → 31341.45 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 4 other, 10 plane; rebuilt 4 cylinder, 4 other, 10 plane
- Features: original 2 extrude, 1 fillet, 1 pattern; rebuilt Base, Boss 1, Boss 1 pattern, Fillet 1
- Dimensions: plate_length 80 → base_length; plate_width 60 → base_width; plate_thickness 6 → base_height; boss_diameter 10 → boss_1_diameter; boss_height 8 → boss_1_height; foot_radius 1 → fillet_1_radius; pitch_x 50 → boss_1_spacing; pitch_y 30 → boss_1_spacing_2
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### alternating-top-edges

block whose two long top edges are rounded R3 and two short top edges chamfered 3.

- STL: 5550 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8493 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0080 mm (at [56.851, 37.816, 19.887]), rebuilt → original 0.0080 mm (at [3.149, 2.184, 19.887])
- Volume 47426.23 → 47426.23 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 8 plane; rebuilt 2 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; edge_radius 3 → fillet_1_radius; edge_chamfer 3 → fillet_1_radius
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### cover-block

Part F1's cover: block with vertical edges R6, top outline chamfered 1.5, bottom outline R1, four M6 clearance holes chamfered 0.5.

- STL: 36962 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13963 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0079 mm (at [39.575, 21.217, 7.445]), rebuilt → original 0.0083 mm (at [-39.801, 18.135, 0.401])
- Volume 76303.44 → 76303.44 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cone, 12 cylinder, 4 other, 10 plane; rebuilt 8 cone, 12 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer; rebuilt Base, Holes 1, Holes 1 pattern, Fillet 1, Chamfer 1, Fillet 2, Chamfer 2
- Dimensions: plate_length 80 → base_length; plate_width 50 → base_width; plate_height 20 → base_height; corner_radius 6 → fillet_1_radius; hole_pitch_x 60 → hole_1_spacing; hole_pitch_y 30 → hole_1_spacing2; top_chamfer 1.5 → chamfer_2_distance; bottom_round 1 → fillet_2_radius; hole_chamfer 0.5 → chamfer_1_distance
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### drafted-block-foot-fillet

plate with a block on it, the block's sides drafted 2 degrees and its foot filleted R2.

- STL: 8174 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13911 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0078 mm (at [65.836, 23.109, 5.327]), rebuilt → original 0.0080 mm (at [14.461, 44.32, 5.565])
- Volume 53024.72 → 53024.72 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 11 plane; rebuilt 4 cylinder, 11 plane
- Features: original 2 extrude, 1 draft, 1 fillet; rebuilt Base, Boss 1, Fillet 1
- Dimensions: plate_length 80 → base_length; plate_width 60 → base_width; plate_thickness 5 → base_height; block_length 50 → boss_1_length; block_width 30 → boss_1_width; block_height 20 → boss_1_height; draft_angle 2 → boss_1_draft_angle; foot_radius 2 → boss_1_draft_angle
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### drafted-pocket

plate with a rectangular pocket whose walls are drafted 3 degrees, narrowing to its floor.

- STL: 98 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 16766 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [26.876, 44.79, 16.0]), rebuilt → original 0.0000 mm (at [26.876, 44.79, 16.0])
- Volume 82121.94 → 82121.94 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 11 plane; rebuilt 11 plane
- Features: original 1 extrude, 1 pocket, 1 draft; rebuilt Base, Pocket 1
- Dimensions: plate_length 80 → base_length; plate_width 60 → base_width; plate_thickness 20 → base_height; pocket_length 40 → pocket_1_length; pocket_width 30 → pocket_1_width; pocket_depth 12 → pocket_1_depth; draft_angle 3 → pocket_1_draft_angle
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### hole-stacks

plate with a row of hole stacks: M6 socket-head counterbore, M6 countersink, a drilled blind hole with a 118 degree tip, a spot face, an M6 clearance hole.

- STL: 18978 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13552 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [68.808, 17.594, 1.299]), rebuilt → original 0.0000 mm (at [68.808, 17.594, 1.299])
- Volume 56395.03 → 56395.03 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 7 cylinder, 8 plane; rebuilt 2 cone, 7 cylinder, 8 plane
- Features: original 1 extrude, 5 hole; rebuilt Base, Hole 1, Hole 2, Hole 3, Hole 4, Hole 5
- Dimensions: plate_length 100 → base_length; plate_width 40 → base_width; plate_thickness 15 → base_height; drill_diameter 8 → hole_1_diameter; drill_depth 10 → hole_4_depth; spot_diameter 16 → hole_1_counterbore_diameter; spot_depth 1 → hole_1_counterbore_depth; spot_hole_diameter 8 → hole_1_diameter
- Flex test: 12/12 ok
- Notes: the designer tree is within tolerance

### tapped-hole-m6

plate 40 x 40 x 12 with a modelled M6 tapped hole through its middle.

- STL: 17300 triangles
- Plugin:     mixed      252.94 mm2, max 0.628 mm at [21.90373, 17.681419, 0.671988], box [17.0, 17.0, 0.050075]..[23.0, 23.0, 12.0]
- Deviation: original → rebuilt 0.6368 mm (at [22.189, 17.949, 0.651]), rebuilt → original 2.1286 mm (at [19.768, 20.232, 0.75])
- Volume 18924.51 → 18942.29 mm³ (+0.0940%), area -0.4705%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 50 other, 6 plane; rebuilt 15 cylinder, 35 plane
- Features: original 1 extrude, 1 tapped hole; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: plate_size 40 → **not found**; plate_thickness 12 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 0.0, 1.0], covers 95.2% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 95.2% of the surface; this version needs 70%) / a partial build: 16 section extrude(s) along [0.0000, 0.0000, 1.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / still off the STL: 4.68% of its surface (253 mm²) is beyond the tolerance, in 1 region(s); the largest: a surface out of place over 252.9 mm², up to 0.628 mm off, around (20.0, 19.9, 6.1) / built by the routes (turned, extrusions, sides, sections): 4.68% of the STL's surface off both ways, against the designer tree's 6.06%

### threaded-rod-m10

rod 10 mm across and 30 long with a modelled M10 thread along it.

- STL: 44246 triangles
- Plugin:     missing   1332.49 mm2, max 1.898 mm at [2.222028, -4.446687, 0.0], box [-4.999992, -4.999883, 0.0]..[4.999982, 4.999999, 30.0]
- Deviation: original → rebuilt 1.9044 mm (at [1.913, -4.619, 0.0]), rebuilt → original 4.1834 mm (at [0.001, 0.0, 9.375])
- Volume 1954.25 → 977.42 mm³ (-49.9848%), area -3.7348%, bounding box within 1.8750 mm
- Faces: original 2 cylinder, 2 other, 2 plane; rebuilt 33 cylinder, 60 plane
- Features: original 1 extrude, 1 thread; rebuilt ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: rod_diameter 10 → **not found**; rod_length 30 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 0.0, 1.0], covers 16.2% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 16.2% of the surface; this version needs 70%) / a partial build: 8 section extrude(s) along [0.0000, 0.0000, 1.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / slab 1 was left out: its section has no region to extrude / slab 3 was left out: its section has no region to extrude / slab 5 was left out: its section has no region to extrude / slab 7 was left out: its section has no region to extrude / slab 9 was left out: its section has no region to extrude / slab 11 was left out: its section has no region to extrude / slab 13 was left out: its section has no region to extrude / slab 15 was left out: its section has no region to extrude / still off the STL: 87.10% of its surface (1332 mm²) is beyond the tolerance, in 1 region(s); the largest: material the rebuild lacks over 1332.5 mm², up to 1.898 mm off, around (0.0, -0.1, 14.7) / built by the routes (turned, extrusions, sides, sections): 90.37% of the STL's surface off both ways, against the designer tree's 100%

### partial-bolt-circle

disc 100 across and 10 thick with five 8 mm holes over 120 degrees of an 80 mm bolt circle.

- STL: 13306 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 19598 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [40.315, -29.575, 4.84]), rebuilt → original 0.0093 mm (at [-13.176, -48.233, 2.356])
- Volume 76026.54 → 76026.54 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 2 plane; rebuilt 6 cylinder, 2 plane
- Features: original 1 extrude, 1 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern
- Dimensions: disc_diameter 100 → base_diameter; disc_thickness 10 → base_height; hole_diameter 8 → hole_1_diameter; bolt_circle_diameter 80 → **not found**; hole_count 5 → **not found**; spread_angle 120 → hole_1_angle
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### slot-row

plate 120 x 40 x 8 with a row of six 6 x 16 slots at 15 mm pitch.

- STL: 12826 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12966 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [67.453, 13.273, 7.213]), rebuilt → original 0.0098 mm (at [66.751, 12.564, 4.0])
- Volume 34162.83 → 34162.83 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 18 plane; rebuilt 12 cylinder, 18 plane
- Features: original 1 extrude, 3 cut, 1 pattern; rebuilt Base, Cut 1, Cut 1 pattern
- Dimensions: plate_length 120 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_width 6 → cut_1_width; slot_length 16 → **not found**; slot_count 6 → cut_1_width; slot_pitch 15 → cut_1_spacing
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### mirrored-bracket

bracket mirrored about its middle: a 100 x 40 x 6 base, a 6 mm upright 40 tall in the middle, a hole in each end.

- STL: 3704 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13461 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-36.119, 16.16, 3.0]), rebuilt → original 0.0094 mm (at [-33.881, 16.16, 3.0])
- Volume 32996.81 → 32996.81 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 10 plane; rebuilt 2 cylinder, 10 plane
- Features: original 2 extrude, 1 hole, 1 mirror; rebuilt Base, Holes 1
- Dimensions: half_length 50 → **not found**; bracket_width 40 → base_height; base_thickness 6 → base_length_2; upright_half_thickness 3 → **not found**; upright_height 40 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### flange-oring-groove

flange 80 across and 12 thick, a 30 mm bore, an O-ring groove 44 to 52 across and 2.5 deep in its face, six 9 mm holes on a 66 mm circle.

- STL: 23812 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 14810 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [30.16, -26.275, 2.546]), rebuilt → original 0.0095 mm (at [20.732, -30.108, 6.803])
- Volume 45747.87 → 45747.87 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 cylinder, 4 plane; rebuilt 10 cylinder, 4 plane
- Features: original 3 extrude, 2 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern
- Dimensions: flange_diameter 80 → **not found**; flange_thickness 12 → base_height; bore_diameter 30 → **not found**; groove_inner_diameter 44 → **not found**; groove_outer_diameter 52 → **not found**; groove_depth 2.5 → base_height_2; hole_diameter 9 → hole_1_diameter; bolt_circle_diameter 66 → **not found**; hole_count 6 → **not found**
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### shaft-circlip-groove

turned shaft 20 across and 60 long, a circlip groove 1.3 wide down to 19 across at 45 mm, both ends chamfered 1.

- STL: 15478 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4378 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-8.435, 59.833, -3.585]), rebuilt → original 0.0000 mm (at [-8.435, 59.833, -3.585])
- Volume 18749.00 → 18749.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 4 plane; rebuilt 2 cone, 3 cylinder, 4 plane
- Features: original 1 revolve, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: shaft_diameter 20 → **not found**; shaft_length 60 → base_height; groove_diameter 19 → **not found**; groove_width 1.3 → base_height_2; groove_position 45 → **not found**; end_chamfer 1 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### bore-keyway-chamfered

hub 50 across and 30 long, a 20 mm bore with a 6 mm keyway 2.8 deep, the bore's ends chamfered 1.

- STL: 15886 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9986 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [5.449, -24.399, 27.158]), rebuilt → original 0.0095 mm (at [-5.931, 8.051, 26.552])
- Volume 48889.87 → 48889.87 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 2 cylinder, 5 plane; rebuilt 2 cone, 2 cylinder, 5 plane
- Features: original 1 extrude, 1 hole, 1 cut, 1 chamfer; rebuilt Base, Cut 1, Chamfer 1
- Dimensions: hub_diameter 50 → base_diameter; hub_length 30 → base_height; bore_diameter 20 → **not found**; key_width 6 → **not found**; key_depth 2.8 → **not found**; bore_chamfer 1 → chamfer_1_distance
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### side-step

block 60 x 40 x 30 with a 10 x 12 step along its top back edge and an 8 mm hole in the step's floor.

- STL: 4644 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 10912 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [32.925, 37.722, 0.875]), rebuilt → original 0.0000 mm (at [32.925, 37.722, 0.875])
- Volume 63895.22 → 63895.22 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 8 plane; rebuilt 1 cylinder, 8 plane
- Features: original 1 extrude, 1 cut, 1 hole; rebuilt Base, Hole 1
- Dimensions: block_length 60 → base_height_3; block_width 40 → base_length; block_height 30 → base_height; step_width 10 → base_length_2; step_depth 12 → base_height_2; hole_diameter 8 → hole_1_diameter
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### boss-on-slope

wedge 60 long, 40 wide, 40 tall falling to 20, with a 12 mm boss 8 tall standing square to its slope.

- STL: 2928 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11231 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [28.535, 24.497, 38.165]), rebuilt → original 5.9920 mm (at [30.001, 20.0, 30.003])
- Volume 72904.78 → 72904.78 mm³ (-0.0000%), area +2.0139%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 8 plane
- Features: original 2 extrude; rebuilt Base, Boss 1
- Dimensions: wedge_length 60 → **not found**; wedge_width 40 → base_height; high_end 40 → base_height; low_end 20 → **not found**; boss_diameter 12 → boss_1_diameter; boss_height 8 → boss_1_height
- Flex test: 3/3 ok
- Notes: the designer tree was kept: 0% of the STL's surface off both ways, against the routes' 0%

### tower-segment-ports

TS-60 tower segment 150 long with four 40 mm planting ports at 45 degrees, shelled 2.5 mm, three bayonet lugs in its socket, three L-grooves on its spigot, rims chamfered.

- STL: 43552 triangles
- Plugin:     missing   1315.77 mm2, max 4.262 mm at [30.0, 128.451782, 0.0], box [-29.999716, 125.101486, -29.996477]..[30.0, 131.823761, 29.994179]
- Deviation: original → rebuilt 11.3123 mm (at [-0.596163, 112.47126, 47.736889]), rebuilt → original 3.5616 mm (at [-1.772431, 88.780001, 29.002518])
- Volume 107807.11 → 93768.06 mm³ (-13.0224%), area -2.7689%, bounding box within 0.8803 mm
- Faces: original 7 cone, 18 cylinder, 36 plane; rebuilt 310 cylinder, 333 plane
- Features: original 3 revolve, 1 extrude, 3 pattern, 1 shell, 1 cut, 1 chamfer; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; tube_length 150 → **not found**; port_diameter 40 → **not found**; port_angle 45 → **not found**; port_count 4 → **not found**; port_length 85 → **not found**; port_height 40 → **not found**; rim_chamfer 1 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 1.0, 0.0], covers 45.2% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 71.7% of the surface; this version needs 70%) / a partial build: 15 section extrude(s) along [0.0000, 1.0000, 0.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / slab 2 (5.300 to 9.700 mm) was left out: SolidCraft refused to join it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::api_brep::boolean: stage_failed: merging the other operand into the primary failed: the result of two solids has an edge where more than two) / slab 14 (106.353 to 115.140 mm) was left out: SolidCraft refused to join it (body `tower-segment-ports`: the operation failed: SMLib boolean: SMLib's check refuses the result: 1 failed tests:
SmFace::Test #36 Face Near missing Seam: Face Surface Seam has suspicious Edge near s) / slab 16 (123.927 to 132.713 mm) was left out: SolidCraft refused to join it (body `tower-segment-ports`: the operation failed: SMLib boolean: SMLib's check refuses the result: 1 failed tests:
SmFace::Test #36 Face Near missing Seam: Face Surface Seam has suspicious Edge near s) / slab 18 (141.500 to 145.500 mm) was left out: SolidCraft refused to join it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::topology_intersector::p1::certified_vertex_gaps: imprinting on a face failed: a merged vertex needs tolerance 0.00008948271844143268 to cove) / still off the STL: 49.53% of its surface (43973 mm²) is beyond the tolerance, in 42 region(s); the largest: a surface out of place over 9202.4 mm², up to 11.255 mm off, around (44.3, 81.2, -0.2); a surface out of place over 9042.0 mm², up to 11.310 mm off, around (-44.6, 81.5, 0.2); a surface out of place over 9020.7 mm², up to 11.312 mm off, around (0.1, 81.5, 44.4) / built by the routes (turned, extrusions, sides, sections): 58.44% of the STL's surface off both ways, against the designer tree's 60.12%

### three-way-hub

TS-60 hub 110 long with three 50 mm branches at 45 degrees and 120 apart, shelled 2.5 mm, an O-ring groove near each branch end, three bayonet lugs in its socket and three L-grooves on its spigot.

- STL: 34836 triangles
- Plugin:     missing    122.28 mm2, max 1.500 mm at [-25.550781, 0.0, -9.614968], box [-26.150711, 0.0, -21.530962]..[-14.307281, 5.3, -7.837746]
- Deviation: original → rebuilt 50.6153 mm (at [40.425, 71.669, 69.741]), rebuilt → original 22.2738 mm (at [15.18, 55.085, 25.87])
- Volume 90289.59 → 48482.26 mm³ (-46.3036%), area -47.4662%, bounding box within 50.6101 mm
- Faces: original 6 cone, 22 cylinder, 41 plane; rebuilt 3 cone, 10 cylinder, 26 plane
- Features: original 4 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer; rebuilt Base, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Step 2, Step 2 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; hub_length 110 → **not found**; branch_diameter 50 → **not found**; branch_angle 45 → **not found**; branch_count 3 → **not found**; branch_length 90 → **not found**; branch_height 25 → **not found**; groove_width 3 → **not found**; groove_depth 1.2 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: Hole 1 was left out: there is no face to start on at [-63.639575, 88.639646, 1.1e-5] / Hole 2 was left out: there is no face to start on at [5.590174, 36.180363, -9.682469] / Hole 3 was left out: there is no face to start on at [31.819797, 88.639646, 55.113483] / 9 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree was kept: 100% of the STL's surface off both ways, against the routes' 100%

### funnel-spoked

TS-60 socket over a 40-degree funnel cone and a spout, a drip hub held in the spout by four spokes with 45-degree sides, three overflow windows in the socket, three bayonet lugs, the rims chamfered.

- STL: 26024 triangles
- Plugin:     missing     11.81 mm2, max 1.000 mm at [10.089212, 10.0, -3.0], box [5.5, 10.0, -3.0]..[11.427732, 11.288352, -1.711648]
- Deviation: original → rebuilt 1.2494 mm (at [4.992, 42.0, 28.313]), rebuilt → original 3.4789 mm (at [-27.106, 45.521, -4.606])
- Volume 19599.55 → 20652.53 mm³ (+5.3725%), area +2.3814%, bounding box within 0.0000 mm
- Faces: original 4 cone, 9 cylinder, 47 plane; rebuilt 4 cone, 9 cylinder, 32 plane
- Features: original 3 revolve, 1 extrude, 3 pattern, 1 chamfer; rebuilt Revolve, Bridge 1, Chamfer 1, Lug, Lug pattern, (0.19, 0.00, 0.98) trim 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_angle; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; socket_length 20 → **not found**; cone_angle 40 → **not found**; spout_diameter 29 → **not found**; spout_bore 24 → **not found**; hub_diameter 12 → **not found**; hub_bore 6 → **not found**; spoke_count 4 → **not found**; spoke_width 6 → **not found**; spoke_height 2 → **not found**; window_angle 40 → **not found**; window_count 3 → **not found**; window_height 7 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Flex test: 2/2 ok
- Notes: (0.81, 0.00, -0.58) addition 1 was left out: none of its sketch's 5 region(s) is one to add (largest: 431.487 mm2 at [1.0328145709837528,28.448672525357807]; 301.295 mm2 at [0.04120197554232702,38.83490176296434]; 54.045 mm2 at [0.16874900653870734,25.114784406604414]) / (0.81, 0.00, -0.58) addition 5 was left out: none of its sketch's 3 region(s) is one to add (largest: 412.245 mm2 at [-0.9431307169308298,49.37906460678486]; 69.396 mm2 at [5.592982498644668,44.50110051017242]; 0.015 mm2 at [8.684829234247958,59.65532667467792]) / side extrusion(s) from the (0.81, 0.00, -0.58) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.083 mm before, 0.373 mm after; volume +5.44% before, +5.83% after) / (0.81, 0.00, -0.58) trim 4 was left out: none of its sketch's 7 region(s) is one to cut (largest: 738.569 mm2 at [-1.0155404095857887,40.853983817633505]; 411.656 mm2 at [-0.004030464520120353,31.092270451327092]; 125.085 mm2 at [-15.284612015759944,27.648016644527136]) / outline trim(s) from the (0.81, 0.00, -0.58) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.083 mm before, 0.085 mm after; volume +5.44% before, +4.86% after) / (0.19, 0.00, 0.98) addition 1 was left out: none of its sketch's 18 region(s) is one to add (largest: 481.072 mm2 at [-0.01916785804911628,48.68290666473526]; 1.028 mm2 at [10.717428436826534,45.49999999799131]; 0.185 mm2 at [5.167557704084718,37.51751605833303]) / side extrusion(s) from the (0.19, 0.00, 0.98) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.083 mm before, 0.278 mm after; volume +5.44% before, +5.66% after) / (0.19, 0.00, 0.98) trim 2 was left out: none of its sketch's 9 region(s) is one to cut (largest: 704.188 mm2 at [-0.2597961886437903,32.78212607928193]; 172.661 mm2 at [18.765875711448366,33.50864338311344]; 166.231 mm2 at [-18.52565264051522,32.724861236894675]) / 1 outline trim(s) from the (0.19, 0.00, 0.98) side / still off the STL: 0.73% of its surface (122 mm²) is beyond the tolerance, in 14 region(s); the largest: a surface out of place over 15.0 mm², up to 1.000 mm off, around (-2.4, 10.5, -8.8); material the rebuild lacks over 14.0 mm², up to 1.000 mm off, around (2.5, 10.4, -8.0); material the rebuild lacks over 13.8 mm², up to 1.000 mm off, around (-8.7, 10.4, -2.5) / built by the routes (turned, extrusions, sides, sections): 5.91% of the STL's surface off both ways, against the designer tree's 9.28%

### strainer-perforated

TS-60 strainer section 50 long: a 2 mm floor with a collar, 37 holes of 3.5 mm in a centre hole and rings of 6, 12 and 18, four 30-degree windows, three bayonet lugs, three L-grooves on the spigot.

- STL: 46304 triangles
- Plugin:     missing    127.63 mm2, max 1.500 mm at [-21.839212, 1.325, -16.381052], box [-26.209944, 0.0, -21.530962]..[-14.307281, 5.3, -7.637336]
- Deviation: original → rebuilt 1.5094 mm (at [-21.009, 3.616, -17.433]), rebuilt → original 1.0089 mm (at [-24.019, 3.534, -9.42])
- Volume 25526.88 → 25169.99 mm³ (-1.3981%), area -0.5406%, bounding box within 0.0000 mm
- Faces: original 3 cone, 50 cylinder, 52 plane; rebuilt 3 cone, 50 cylinder, 46 plane
- Features: original 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer; rebuilt Base, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Step 2, Step 2 pattern, Holes 1, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; section_length 50 → **not found**; floor_thickness 2 → **not found**; floor_height 20 → **not found**; collar_diameter 36 → **not found**; collar_height 8 → **not found**; hole_diameter 3.5 → hole_1_diameter; ring_1_diameter 11 → **not found**; ring_1_count 6 → **not found**; ring_2_diameter 22 → **not found**; ring_2_count 12 → **not found**; ring_3_diameter 43 → **not found**; ring_3_count 18 → **not found**; window_angle 30 → lug_1_angle; window_count 4 → **not found**; window_height 10 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: 3 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree was kept: 1.95% of the STL's surface off both ways, against the routes' 11.01%

### end-cap-drain

TS-60 end cap: spigot with three L-grooves, a 66 mm flange with twelve grip ribs, a closed top with a two-step hose barb drain on its axis and four 3 mm vent holes, the spigot end and barb tip chamfered.

- STL: 23778 triangles
- Plugin:     mixed       20.08 mm2, max 1.514 mm at [-29.377876, 14.0, 18.116026], box [-30.377876, 14.0, 16.383974]..[-29.377876, 20.0, 18.116026]
- Deviation: original → rebuilt 1.5225 mm (at [1.0, 14.0, -34.5]), rebuilt → original 1.5075 mm (at [-25.604, 7.156, -9.471])
- Volume 25684.27 → 26298.89 mm³ (+2.3930%), area -2.4867%, bounding box within 1.5000 mm
- Faces: original 7 cone, 13 cylinder, 73 plane; rebuilt 5 cone, 10 cylinder, 19 plane
- Features: original 2 revolve, 1 chamfer, 1 extrude, 3 pattern, 1 hole, 1 cut; rebuilt Revolve, Chamfer 1, Hole1, Hole 1 pattern, (-0.50, 0.00, 0.87) addition 2
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → hole_1_diameter; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; flange_diameter 66 → **not found**; flange_height 9 → **not found**; top_thickness 3 → hole_1_diameter; barb_diameter 15 → **not found**; barb_base_diameter 12 → **not found**; barb_bore 7 → **not found**; barb_length 22 → **not found**; rib_count 12 → **not found**; rib_width 2 → **not found**; rib_height 6 → **not found**; vent_diameter 3 → hole_1_diameter; vent_count 4 → **not found**; vent_circle 30 → **not found**; edge_chamfer 0.8 → chamfer_1_distance
- Flex test: 2/2 ok
- Notes: (-0.50, 0.00, 0.87) addition 1 was left out: none of its sketch's 14 region(s) is one to add (largest: 438.855 mm2 at [-0.3951060767256331,15.390718156877812]; 12.906 mm2 at [13.58618670331176,7.491609504258131]; 0.268 mm2 at [9.80854317749968,9.99846457639856]) / (-0.50, 0.00, 0.87) addition 3 was left out: none of its sketch's 26 region(s) is one to add (largest: 439.219 mm2 at [0.40055118373568566,20.85782765183093]; 6.792 mm2 at [-25.866079702039432,7.487333775928912]; 0.505 mm2 at [-0.6554188539310679,26.502171489642265]) / (-0.50, 0.00, 0.87) addition 4 was left out: none of its sketch's 10 region(s) is one to add (largest: 319.439 mm2 at [-0.00030261520694702386,18.40883898379088]; 0.098 mm2 at [-18.13398869157996,17.81735910401986]; 0.085 mm2 at [18.174557699730677,17.52292955895197]) / 1 side extrusion(s) from the (-0.50, 0.00, 0.87) side / (-0.50, 0.00, 0.87) trim 6 was tried and left out: it changes nothing / (-0.50, 0.00, 0.87) trim 7 was left out: none of its sketch's 10 region(s) is one to cut (largest: 319.439 mm2 at [-0.0003026340832230736,18.408838983799377]; 0.098 mm2 at [-18.13398871073531,17.817359101908757]; 0.085 mm2 at [18.17455768073155,17.52292955895599]) / outline trim(s) from the (-0.50, 0.00, 0.87) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.117 mm before, 0.124 mm after; volume +2.42% before, +2.25% after) / X addition 1 was left out: none of its sketch's 18 region(s) is one to add (largest: 560.082 mm2 at [14.207399571004045,0.3124552479582502]; 17.547 mm2 at [7.488541206984563,-9.99947840590539]; 0.122 mm2 at [7.996093665250908,11.991591721866795]) / X addition 4 was left out: none of its sketch's 26 region(s) is one to add (largest: 439.388 mm2 at [20.85690840283422,-0.4030066548550249]; 6.799 mm2 at [7.478787388530783,25.86585192419012]; 0.305 mm2 at [34.744590271405194,1.9295447062457745]) / X addition 5 was left out: none of its sketch's 4 region(s) is one to add (largest: 319.215 mm2 at [18.404817097448817,-0.0006535161293650704]; 0.101 mm2 at [21.98328816222287,16.266326921391833]; 0.018 mm2 at [21.616331785389512,-16.96949364107197]) / side extrusion(s) from the X side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.117 mm before, 0.158 mm after; volume +2.42% before, +2.48% after) / X trim 2 was tried and left out: it changes nothing / X trim 7 was tried and left out: it changes nothing / outline trim(s) from the X side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.117 mm before, 0.123 mm after; volume +2.42% before, +2.13% after) / openings from the X side (pocket, pocket, pocket, pocket, pocket, pocket, pocket, pocket, pocket, pocket, pocket, pocket, pocket, pocket, pocket) were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.117 mm before, 0.134 mm after) / still off the STL: 5.39% of its surface (856 mm²) is beyond the tolerance, in 13 region(s); the largest: material the STL doesn't have over 218.5 mm², up to 1.246 mm off, around (-14.7, 5.9, -20.6); material the STL doesn't have over 218.5 mm², up to 1.246 mm off, around (-10.5, 5.9, 23.1); material the STL doesn't have over 218.2 mm², up to 1.264 mm off, around (25.2, 5.9, -2.4) / built by the routes (turned, extrusions, sides, sections): 7.41% of the STL's surface off both ways, against the designer tree's 49.76%

### elbow-90-bayonet

TS-60 90-degree elbow, bend radius 60: the bend a partial revolve of the tube's ring, a 35 mm socket on the outlet with three bayonet lugs, a spigot with three L-grooves on the inlet, the socket mouth chamfered.

- STL: 48110 triangles
- Plugin:     extra       22.62 mm2, max 0.082 mm at [-27.5, 0.0, 0.0], box [-27.5, 0.0, -5.003984]..[-27.040897, 2.31142, 4.554077]
- Deviation: original → rebuilt 12.3859 mm (at [95.0, 30.0, 0.0]), rebuilt → original 27.4517 mm (at [5.745, 25.714, -0.017])
- Volume 65202.49 → 82659.12 mm³ (+26.7730%), area +13.7575%, bounding box within 0.2680 mm
- Faces: original 2 cone, 10 cylinder, 2 other, 33 plane; rebuilt 79 cylinder, 386 plane
- Features: original 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; bend_radius 60 → **not found**; bend_angle 90 → **not found**; socket_length 35 → **not found**; rim_chamfer 1 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 1.0, 0.0], covers 11.9% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 16.8% of the surface; this version needs 70%) / a partial build: 18 section extrude(s) along [0.0000, 1.0000, 0.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / still off the STL: 71.70% of its surface (38632 mm²) is beyond the tolerance, in 49 region(s); the largest: a surface out of place over 38328.8 mm², up to 12.190 mm off, around (39.3, 43.0, -0.1); a surface out of place over 51.5 mm², up to 0.169 mm off, around (-11.4, 10.0, 26.9); a surface out of place over 49.8 mm², up to 0.311 mm off, around (-15.6, 7.8, -22.0) / built by the routes (turned, extrusions, sides, sections): 95.96% of the STL's surface off both ways, against the designer tree's 100%

### reducer-coupler

TS-60 socket to TS-40 spigot reducer: a 45-degree cone with filleted corners, eight grip ribs on the socket, three bayonet lugs, three L-grooves on the 34.6 mm spigot, the mouth chamfered.

- STL: 31702 triangles
- Plugin:     missing     62.24 mm2, max 1.516 mm at [-21.566757, 45.0, -22.98097], box [-22.98097, 45.0, -22.98097]..[-21.566757, 65.0, -21.566757]
- Deviation: original → rebuilt 1.5234 mm (at [-31.5, 50.0, -1.0]), rebuilt → original 1.0085 mm (at [-16.121, 8.526, -6.278])
- Volume 29817.26 → 29435.26 mm³ (-1.2812%), area -2.3106%, bounding box within 1.5000 mm
- Faces: original 5 cone, 12 cylinder, 2 other, 66 plane; rebuilt 5 cone, 12 cylinder, 2 other, 23 plane
- Features: original 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer; rebuilt Revolve, Fillet 1, Fillet 2, Chamfer 1, Lug, Lug pattern, Lug slot, Lug slot pattern
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_angle; lug_count 3 → fillet_1_radius; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; small_diameter 40 → **not found**; small_spigot_diameter 34.6 → **not found**; small_wall 2.3 → **not found**; length 70 → **not found**; cone_angle 45 → **not found**; outer_fillet 5 → fillet_2_radius; inner_fillet 3 → fillet_1_radius; rib_count 8 → **not found**; rib_width 2 → **not found**; rib_length 20 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: side extrusion(s) from the X side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.043 mm before, 0.665 mm after; volume -1.21% before, +13.68% after) / X trim 3 was tried and left out: it changes nothing / X trim 4 was left out: none of its sketch's 5 region(s) is one to cut (largest: 990.737 mm2 at [26.584979153543472,0.050459126150194385]; 206.610 mm2 at [36.54106117620896,22.692850026535044]; 206.555 mm2 at [36.55112158206866,-22.6950850203195]) / X trim 6 was left out: none of its sketch's 8 region(s) is one to cut (largest: 281.628 mm2 at [27.72637861889538,16.78723862811056]; 281.617 mm2 at [27.727268106129504,-16.78722199421141]; 206.421 mm2 at [34.364068893897766,-22.719423129872457]) / X trim 7 was left out: none of its sketch's 7 region(s) is one to cut (largest: 671.566 mm2 at [50.48794041406713,0.010326922526516551]; 442.967 mm2 at [43.91939498381366,-0.010858379308129124]; 317.644 mm2 at [37.517379285957595,0.052146367519037534]) / outline trim(s) from the X side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.043 mm before, 0.045 mm after; volume -1.21% before, -1.25% after) / Z addition 1 was left out: none of its sketch's 17 region(s) is one to add (largest: 773.799 mm2 at [0.006235600385704395,51.86582011732995]; 1.198 mm2 at [-3.681526766517368,33.441099858708206]; 0.887 mm2 at [1.9671405421787027,69.68042032012727]) / Z addition 2 was left out: none of its sketch's 17 region(s) is one to add (largest: 773.799 mm2 at [0.006235600385704395,51.86582011732995]; 1.198 mm2 at [-3.681526766517368,33.441099858708206]; 0.887 mm2 at [1.9671405421787027,69.68042032012727]) / side extrusion(s) from the Z side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.043 mm before, 0.464 mm after; volume -1.21% before, +12.88% after) / Z trim 1 was left out: none of its sketch's 6 region(s) is one to cut (largest: 849.430 mm2 at [0.07443034879481124,48.06225794547367]; 773.943 mm2 at [0.005498370761026731,51.8662976532189]; 39.319 mm2 at [-21.566757201999977,54.99999999999996]) / Z trim 2 was tried and left out: it changes nothing / Z trim 5 was left out: none of its sketch's 24 region(s) is one to cut (largest: 197.147 mm2 at [-23.670840111155822,34.53632145594203]; 193.797 mm2 at [24.120403312236732,36.94075440737346]; 30.946 mm2 at [-30.726345391047705,54.9935440578753]) / Z trim 6 was left out: none of its sketch's 6 region(s) is one to cut (largest: 216.725 mm2 at [17.496735421225075,27.89156321698629]; 215.003 mm2 at [-17.92825813542724,29.688758262992955]; 210.913 mm2 at [22.87277135023864,35.005523167791964]) / Z trim 8 was left out: none of its sketch's 13 region(s) is one to cut (largest: 492.180 mm2 at [0.14276543142849094,51.00643463195786]; 468.644 mm2 at [-0.33631909688454076,46.223156096795336]; 165.241 mm2 at [0.4559581958960368,46.0800203520964]) / outline trim(s) from the Z side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.043 mm before, 0.046 mm after; volume -1.21% before, -1.24% after) / openings from the Z side (pocket) were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.043 mm before, 0.043 mm after) / still off the STL: 3.03% of its surface (715 mm²) is beyond the tolerance, in 17 region(s); the largest: material the rebuild lacks over 62.2 mm², up to 1.516 mm off, around (0.0, 55.0, 31.5); material the rebuild lacks over 62.2 mm², up to 1.516 mm off, around (-31.5, 55.0, 0.0); material the rebuild lacks over 62.2 mm², up to 1.516 mm off, around (0.0, 55.0, -31.5) / built by the routes (turned, extrusions, sides, sections): 4.62% of the STL's surface off both ways, against the designer tree's 55.81%

### pump-impeller

open pump impeller: a 70 mm backplate with a 16 mm hub, six curved vanes 2 mm thick and 9 tall, six 4 mm balance holes, a 6 mm D bore through, the hub chamfered.

- STL: 20780 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13003 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [-1.844, 13.717, 7.785]), rebuilt → original 0.0098 mm (at [0.068, 12.529, 8.0])
- Volume 16880.66 → 16880.66 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 21 cylinder, 22 plane; rebuilt 1 cone, 21 cylinder, 22 plane
- Features: original 1 revolve, 1 extrude, 2 pattern, 1 hole, 1 cut, 1 chamfer; rebuilt Base, Boss 1, Boss 2, Boss 2 pattern, Cut 1, Holes 1, Holes 1 pattern, Chamfer 1
- Dimensions: plate_diameter 70 → base_diameter; plate_thickness 3 → base_height; hub_diameter 16 → boss_1_diameter; hub_height 15 → **not found**; vane_count 6 → **not found**; vane_thickness 2 → **not found**; vane_height 9 → boss_2_height; balance_hole_diameter 4 → hole_1_diameter; balance_hole_circle 36 → **not found**; bore_diameter 6 → **not found**; bore_flat 2.2 → **not found**; hub_chamfer 0.8 → chamfer_1_distance
- Flex test: 6/7 ok (failed: boss_1_height +10%)
- Notes: the designer tree is within tolerance

### bulkhead-fitting

bulkhead fitting: 36 mm hex flange 6 thick, a 24 mm shank 24 long with a modelled M24x1.5 thread, a two-step 18 mm hose barb below, a 10 mm bore through, an O-ring groove 3 wide and 1 deep in the flange's face.

- STL: 56016 triangles
- Plugin:     missing    132.00 mm2, max 1.507 mm at [14.81102, 5.0, -2.331848], box [-15.011726, 5.0, -15.011726]..[15.592758, 5.0, 15.011726]
- Deviation: original → rebuilt 5.2168 mm (at [4.411, 0.0, 14.324]), rebuilt → original 3.2911 mm (at [-7.782, 5.0, 2.841])
- Volume 16907.17 → 8890.29 mm³ (-47.4170%), area -18.3484%, bounding box within 0.0000 mm
- Faces: original 3 cone, 6 cylinder, 2 other, 14 plane; rebuilt 19 cylinder, 32 plane
- Features: original 1 extrude, 2 revolve, 1 hole, 1 thread, 1 chamfer; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: hex_across_flats 36 → **not found**; flange_thickness 6 → **not found**; shank_diameter 24 → **not found**; shank_length 24 → **not found**; thread_pitch 1.5 → **not found**; barb_diameter 18 → **not found**; barb_length 25 → **not found**; bore_diameter 10 → **not found**; groove_inner_diameter 27 → **not found**; groove_width 3 → **not found**; groove_depth 1 → **not found**; bore_chamfer 0.5 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 1.0, 0.0], covers 68.1% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 68.1% of the surface; this version needs 70%) / a partial build: 10 section extrude(s) along [0.0000, 1.0000, 0.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / slab 4 (-16.000 to -13.000 mm) was left out: SolidCraft refused to join it (body `bulkhead-fitting`: the operation failed: SMLib boolean: SMLib's check refuses the result: 2 failed tests:
SmFace::Test #33 Face has Coincident Edges: Face has Coincident Edges. [owner SmFace]
Sm) / slab 6 (0.000 to 5.000 mm) was left out: SolidCraft refused to join it (body `bulkhead-fitting`: the operation failed: SMLib boolean: SMLib's check refuses the result: 3 failed tests:
SmEdgeuse::Test #11 Bad UVTrimCurve: Edgeuse->UVTrimCurve has zero length (offset=2.0878) / slab 9 (9.429 to 12.857 mm) was left out: SolidCraft refused to join it (SMLib boolean: operation: SMLib's result is not a closed solid) / slab 11 (16.286 to 19.714 mm) was left out: SolidCraft refused to join it (body `bulkhead-fitting`: the operation failed: SMLib boolean: SMLib's check refuses the result: 1 failed tests:
SmFace::Test #33 Face has Coincident Edges: Face has Coincident Edges. [owner SmFace]
) / still off the STL: 56.68% of its surface (5067 mm²) is beyond the tolerance, in 9 region(s); the largest: material the rebuild lacks over 2451.4 mm², up to 1.765 mm off, around (-0.2, 18.0, -0.0); material the rebuild lacks over 1474.6 mm², up to 5.125 mm off, around (0.5, 1.0, 0.1); a surface out of place over 591.4 mm², up to 1.767 mm off, around (0.1, -18.7, -0.0) / built by the routes (turned, extrusions, sides, sections): 59.12% of the STL's surface off both ways, against the designer tree's 73.39%

### gland-nut

gland nut for the bulkhead: 36 mm hex 12 thick, a 33 mm collar 3 high with six spanner notches, a modelled M24x1.5 tapped hole through, the hex's corners chamfered 30 degrees on both faces.

- STL: 33982 triangles
- Plugin:     missing      6.08 mm2, max 0.083 mm at [-9.623998, 14.5, -12.781966], box [-15.887147, 14.5, -12.781966]..[-9.623998, 14.5, -1.896991]
- Deviation: original → rebuilt 0.9231 mm (at [4.992983, 0.0, -17.293644]), rebuilt → original 0.9231 mm (at [1.861142, 0.923077, -17.414766])
- Volume 9518.71 → 8925.73 mm³ (-6.2296%), area -2.9818%, bounding box within 0.9231 mm
- Faces: original 18 cone, 3 cylinder, 42 other, 33 plane; rebuilt 61 cylinder, 142 plane
- Features: original 1 extrude, 2 revolve, 1 tapped hole, 1 cut, 1 pattern, 1 chamfer; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: hex_across_flats 36 → **not found**; nut_thickness 12 → **not found**; collar_diameter 33 → **not found**; collar_height 3 → **not found**; thread_pitch 1.5 → **not found**; corner_chamfer_angle 30 → **not found**; notch_count 6 → **not found**; notch_width 3 → **not found**; notch_depth 2.5 → **not found**; collar_chamfer 1 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 1.0, 0.0], covers 64.6% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 67.9% of the surface; this version needs 70%) / a partial build: 16 section extrude(s) along [0.0000, 1.0000, 0.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / slab 1 was left out: its section has no region to extrude / still off the STL: 35.08% of its surface (1713 mm²) is beyond the tolerance, in 75 region(s); the largest: a surface out of place over 1631.8 mm², up to 0.923 mm off, around (0.1, 5.1, -0.0); a surface out of place over 9.0 mm², up to 0.262 mm off, around (16.6, 11.2, 9.7); material the rebuild lacks over 6.1 mm², up to 0.083 mm off, around (13.5, 14.5, 7.6) / built by the routes (turned, extrusions, sides, sections): 43.46% of the STL's surface off both ways, against the designer tree's 100%

### net-cup

hydroponic net cup 60 tall: a tapered 1.6 mm wall from 44 to 60 mm across, a 66 mm rim flange, twelve 4 mm wall slots, six 3 mm radial floor slots, an 8 mm centre hole, the flange's foot filleted R1.5 and its edge chamfered.

- STL: 22278 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 20737 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.8020 mm (at [28.018, 50.0, -2.0]), rebuilt → original 2.0017 mm (at [0.0, 10.333, 23.422])
- Volume 15013.77 → 18621.30 mm³ (+24.0282%), area +11.7150%, bounding box within 0.0000 mm
- Faces: original 3 cone, 2 cylinder, 1 other, 76 plane; rebuilt 7 cone, 2 cylinder, 1 other, 4 plane
- Features: original 1 revolve, 1 fillet, 1 chamfer, 2 cut, 2 pattern, 1 hole; rebuilt Revolve, Fillet 1, Chamfer 1
- Dimensions: cup_height 60 → **not found**; bottom_diameter 44 → **not found**; top_diameter 60 → **not found**; wall_thickness 1.6 → **not found**; flange_diameter 66 → **not found**; flange_thickness 2 → **not found**; wall_slot_width 4 → **not found**; wall_slot_count 12 → **not found**; wall_slot_length 42 → **not found**; floor_slot_width 3 → **not found**; floor_slot_count 6 → **not found**; floor_slot_length 12 → **not found**; centre_hole_diameter 8 → **not found**; foot_fillet 1.5 → fillet_1_radius; edge_chamfer 0.6 → chamfer_1_distance
- Flex test: 2/2 ok
- Notes: material inside the bore (lugs) was found, but no section through the axis at 1 of its sectors showed its profile / Z addition 5 was left out: none of its sketch's 19 region(s) is one to add (largest: 68.022 mm2 at [-25.1790470181701,29.01338849652302]; 67.946 mm2 at [25.174526999729643,28.991290814208963]; 22.093 mm2 at [29.47579434763407,56.03566472055186]) / side extrusion(s) from the Z side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.166 mm before, 1.336 mm after; volume +24.03% before, +54.25% after) / Z trim 1 was tried and left out: it changes nothing / Z trim 2 was tried and left out: SolidCraft refused it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::merge::p2::make_faceuse: stage_failed: merging the other operand into the primary failed: the vertex related to the other edge use's vertex is not an end of the primary edge, though that edge was made or related between the vertices related to the other edge's ends) / Z trim 3 was tried and left out: SolidCraft refused it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::merge::p2::make_faceuse: the radial sector search at a common edge found no face use of the other operand; caused by topology::edge: no radial sector lies between the faces) / Z trim 5 was tried and left out: it changes nothing / outline trim(s) from the Z side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.166 mm before, 0.215 mm after; volume +24.03% before, +23.06% after) / X addition 4 was left out: none of its sketch's 13 region(s) is one to add (largest: 120.398 mm2 at [27.4620472979085,-23.96068587332317]; 119.975 mm2 at [27.439252925160886,23.952074687321904]; 16.984 mm2 at [0.7996720229836961,0.0]) / X addition 5 was left out: none of its sketch's 11 region(s) is one to add (largest: 68.078 mm2 at [29.01813597559083,-25.16791529068657]; 67.790 mm2 at [28.96802504902126,25.15759854514289]; 39.487 mm2 at [1.8378979799127635,15.248077085952584]) / X addition 7 was tried and left out: it changes nothing / X addition 11 was tried and left out: SolidCraft refused it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::merge::p2::make_faceuse: stage_failed: merging the other operand into the primary failed: the vertex related to the other edge use's vertex is not an end of the primary edge, though that edge was made or related between the vertices related to the other edge's ends) / side extrusion(s) from the X side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.166 mm before, 1.027 mm after; volume +24.03% before, +40.73% after) / X trim 4 was tried and left out: SolidCraft refused it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::api_brep::boolean: stage_failed: classifying the operands into the result failed: the result of two solids keeps faces that bound no material: every region of it is void, so its volume is 0 though faces are left) / X trim 5 was left out: none of its sketch's 11 region(s) is one to cut (largest: 123.730 mm2 at [26.750302214905908,-23.55682682718571]; 123.727 mm2 at [26.752376481386374,23.55692434718731]; 19.214 mm2 at [0.7996845212934999,-2.65930068734458e-12]) / X trim 10 was tried and left out: SolidCraft refused it (SMLib boolean: operation: solidcore: SmApiBoolean: topology::proto_topology::p3::split_intersecting_proto_edges: two proto edges overlap along less than their definitions can split) / X trim 12 was tried and left out: it changes nothing / outline trim(s) from the X side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.166 mm before, 0.208 mm after; volume +24.03% before, +18.53% after) / still off the STL: 0.00% of its surface (0 mm²) is beyond the tolerance, in 0 region(s); the worst point is 2.002 mm off / built by the routes (turned, extrusions, sides, sections): 11.61% of the STL's surface off both ways, against the designer tree's 21.28%

### sensor-lid

TS-60 sensor lid: a 64 mm head 26 tall closed on top, two flats 58 apart, an 18 mm side port boss with an 8 mm hole counterbored 12, a 24 mm top boss with a modelled M16x1.5 tapped hole, a round-ended mounting ear with a 5 mm hole, three L-grooves on the spigot, the head's top edge chamfered.

- STL: 34928 triangles
- Plugin:     extra      102.17 mm2, max 2.615 mm at [33.568253, 20.636755, 6.364676], box [30.737263, 18.055643, 0.999235]..[38.938408, 25.82259, 8.922651]
- Deviation: original → rebuilt 30.2609 mm (at [-51.0, 18.0, -0.0]), rebuilt → original 11.3417 mm (at [-27.282, 0.0, 27.282])
- Volume 31328.04 → 31963.22 mm³ (+2.0275%), area +11.3980%, bounding box within 23.7177 mm
- Faces: original 3 cone, 18 cylinder, 38 other, 31 plane; rebuilt 41 cylinder, 273 plane
- Features: original 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Hole1, Y trim 2, Y trim 4, Y trim 5, Y trim 6, Y trim 7, Y pocket 1, hole (not made), hole (not made), hole (not made), hole (not made), Round 5
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → extrude_4_height; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; head_diameter 64 → **not found**; head_height 26 → **not found**; top_thickness 3 → extrude_4_height; flat_distance 58 → **not found**; port_diameter 18 → **not found**; port_length 14 → **not found**; port_height 27 → **not found**; port_hole_diameter 8 → hole_1_diameter; port_counterbore_diameter 12 → hole_1_cb_diameter; port_counterbore_depth 3 → extrude_4_height; top_boss_diameter 24 → **not found**; top_boss_height 10 → **not found**; ear_width 14 → **not found**; ear_thickness 4 → **not found**; ear_hole_diameter 5 → **not found**; top_chamfer 1.5 → **not found**
- Flex test: 7/8 ok (failed: round_5_radius +10%)
- Notes: built from the Y side first, the part could not be made: a curve to draw has a point that is not a number / built from the X side first / side extrusion(s) from the Y side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 5.050 mm before, 4.654 mm after; volume +38.74% before, +39.57% after) / Y trim 1 was tried and left out: SolidCraft refused it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::api_brep::boolean: stage_failed: classifying the operands into the result failed: the result of two solids keeps faces that bound no material: every region of it is void, so its volume is 0 though faces are left) / Y trim 3 was tried and left out: SolidCraft refused it (body `sensor-lid`: the operation failed: SMLib boolean: SMLib's check refuses the result: 4 failed tests:
SmFace::Test #33 Face has Coincident Edges: Face has Coincident Edges. [owner SmFace]
SmFace::Test #34 Face has partially Coincident Edges: Face has partially Coincident Edges. [owner SmFace]
SmFace::Test #33 Face has Coincident Edges: Face has Coincident Edges. [owner SmFace]
SmFace::Test #34 Face has partially Coincident Edges: Face has partially Coincident Edges. [owner SmFace]
) / 5 outline trim(s) from the Y side / 5 feature(s) from the Y side / 253 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [25.8, 27.6, -28.976173], [-27.282279, 27.6, 28.981], [-27.282279, 18.1, 28.881371], [25.8, 18.1, 28.881371], [-27.282279, 0.0, 20.522872], …) / the R18.75 round on 1 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow / the R16.5 round on 1 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow / the R27.25 round on 1 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at (-27.282, 2.650, 27.282): the blend would break through a wall into the hollow behind it; it builds at a radius of 4.588878 mm / the R27 round on 1 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at (-27.282, 2.650, -27.284): the blend would break through a wall into the hollow behind it; it builds at a radius of 4.590628 mm / the R20 round on 2 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow / the R23.25 round on 1 edge(s) could not be made: SMLib fillet: operation: the blend failed (status 1001): unsupported: the end of a rail's run past a face's boundary lies on the lines of two of the face's side edges / still off the STL: 52.67% of its surface (12688 mm²) is beyond the tolerance, in 20 region(s); the largest: a surface out of place over 10813.4 mm², up to 30.243 mm off, around (-7.2, 15.5, 0.5); material the rebuild lacks over 1292.6 mm², up to 7.155 mm off, around (-0.2, 43.9, 0.4); material the STL doesn't have over 231.3 mm², up to 3.089 mm off, around (35.0, 33.4, 0.5) / built by the routes (turned, extrusions, sides, sections): 87.12% of the STL's surface off both ways, against the designer tree's 100%

