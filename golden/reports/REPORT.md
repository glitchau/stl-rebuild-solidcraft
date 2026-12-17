# Golden parts: rebuilt against the original

110 parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.01 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

## Gates (DESIGN.md §7)

| Gate | Measure | Target | Result |
|---|---|---|---|
| G1 | No retired feature kinds (slab, section, trim, addition) | None, ever | **fails**: 95 of 109 parts |
| G2 | Face-kind agreement: the original's area made by a compatible kind of feature (decision 218) | 0.85 | 0.926 over 109 parts; 94 at 0.85 or more |
| G3 | Features at most 1.5 times the original's | Every part | 104 of 109 |
| G4 | Geometry: no gap and a match, or with gaps no extra material | Every part | 97 of 109 |
| G5 | Named key dimensions recovered | 70% | 68.8% |
| G6 | Sketches fully defined | All | 109 of 109 parts |
| G7 | Flex test passes | All | 106 of 109 parts |
| G8 | Questions a run would ask (decision 220) | None | 0 |
| G9 | Sketch dimensions with more than 2 decimal places in mm (decision 230) | None | 672 of 1935, in 16 of 109 parts |

Parts with gaps: 7; failed runs: 1.

## Gates by tier

| Tier | Parts | What | Run | Shape match | G1 (designer tree) | G2 face kinds | G4 geometry | G5 named sizes | Features, original → rebuilt (mean) | G9 long dimensions |
|---|---|---|---|---|---|---|---|---|---|---|
| A | 1–60 | small parts | 60 | 58 | 54 | 0.951 | 58 | 72.1% | 3.6 → 3.0 | 39 of 695 |
| B | 61–80 | blends | 20 | 19 | 18 | 0.980 | 19 | 85.6% | 3.5 → 3.2 | 18 of 101 |
| C | 81–96 | feature types | 16 | 13 | 14 | 0.925 | 13 | 69.9% | 4.2 → 4.5 | 0 of 79 |
| D | 97–108 | hydroponic system, complex parts | 12 (1 failed) | 1 | 7 | 0.679 | 5 | 22.2% | 9.7 → 11.1 | 615 of 1053 |
| E | 109–110 | repeated features in several patterns | 2 | 2 | 2 | 0.998 | 2 | 47.2% | 8.0 → 7.5 | 0 of 7 |

## The set in numbers

| Measure | Value |
|---|---|
| Match | 93 of 110 |
| Tree similarity (mean Jaccard of feature kinds) | 0.775 |
| Trees the same mix of kinds | 55 of 109 |
| Named dimensions recovered (mean per part) | 68.8% |
| Sketches at 0 degrees of freedom | 160 of 160 (100.0%) |
| Flex test (+10% per parameter) passing | 599 of 602 (99.5%) |
| Slab fallback used | 0 |
| Share of STL vertices beyond tolerance (mean, plugin's check) | 3.974% |
| Share of STL surface beyond tolerance (mean; worst) | 2.558%; 87.095% |
| p95 deviation (mean, plugin's check) | 0.4805 mm |

G2: the share of the original's area made by a feature kind compatible with the rebuilt one (golden/face_kinds.py). Dof 0: sketches fully
constrained. Beyond: the share of the STL's vertices beyond tolerance in the plugin's check;
Area: the share of its surface beyond tolerance, over every residual region. Long dimensions: the sketch
dimensions with more than 2 decimal places in mm, of all of them (tools/long_dims.py).

| Part | G1 | G2 face kinds | G3 | G4 | Gaps | Shape match | Plugin's verdict | Max deviation | Volume | Features (original → rebuilt) | Dimensions recovered | Dof 0 | Long dimensions | Flex | Area | Time |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| mount-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0000% | 1 extrude, 1 fillet, 2 hole, 1 pattern → 1 extrude, 2 hole, 1 pattern, 1 fillet | 6/7 | 1/1 | 0/2 | 8/8 | 0.00% | 8.7 s |
| l-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | -0.0000% | 1 extrude, 1 fillet, 4 hole → 1 extrude, 2 hole, 1 fillet | 7/7 | 1/1 | 0/12 | 8/8 | 0.00% | 7.6 s |
| flanged-bushing | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 1 revolve, 1 chamfer, 1 hole, 1 pattern → 1 revolve, 1 hole, 1 pattern, 1 chamfer | 3/7 | 0/0 | 0/6 | 6/6 | 0.00% | 8.1 s |
| v-pulley | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0093% | 1 revolve → 1 revolve | 0/6 | 0/0 | 1/12 | 0/0 | 0.00% | 7.2 s |
| stepped-shaft | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0068 mm | -0.0000% | 1 revolve, 2 chamfer, 1 fillet → 1 revolve, 1 fillet, 1 chamfer | 4/8 | 0/0 | 0/6 | 8/8 | 0.00% | 7.2 s |
| pillow-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 1 extrude, 3 hole → 1 extrude, 2 hole | 3/8 | 1/1 | 0/12 | 3/3 | 0.00% | 6.1 s |
| clamp-block | yes | 0.84 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 2 extrude, 2 hole, 1 chamfer → 1 extrude, 1 hole, 1 chamfer | 5/9 | 1/1 | 0/8 | 5/5 | 0.00% | 7.1 s |
| hex-standoff | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0964% | 1 extrude, 1 hole, 2 chamfer → 1 extrude, 1 hole, 1 chamfer | 3/4 | 1/1 | 2/10 | 3/3 | 0.00% | 5.9 s |
| slotted-link | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0085 mm | +0.0000% | 2 extrude, 2 hole → 1 extrude, 1 cut, 1 hole | 6/6 | 2/2 | 0/6 | 6/6 | 0.00% | 6.9 s |
| enclosure-lid | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole → 2 extrude, 1 fillet, 1 shell, 1 hole | 7/7 | 2/2 | 0/8 | 9/9 | 0.00% | 9.5 s |
| u-channel | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0087 mm | -0.0000% | 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern → 1 extrude, 2 cut, 1 hole, 1 pattern, 1 fillet | 9/9 | 3/3 | 0/16 | 12/12 | 0.00% | 12.6 s |
| ribbed-tray | **no** | 0.98 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 4 extrude, 1 cut → 7 extrude | 2/6 | 7/7 | 0/29 | 7/7 | 0.00% | 8.3 s |
| rail-frame | **no** | 0.96 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 3 extrude, 3 rail, 1 window → 3 extrude | 1/8 | 3/3 | 0/55 | 3/3 | 0.00% | 16.3 s |
| arch-rack | **no** | 0.87 | yes | **no** | 0 | differs | outside tolerance | 1.2273 mm | +0.2926% | 3 extrude, 6 post, 3 rail → 5 extrude, 1 side extrude, 1 outline trim | 0/7 | 5/5 | 27/172 | 5/5 | 1.28% | 244.7 s |
| star-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0002% | 1 extrude, 1 hole → 1 extrude, 1 hole | 2/4 | 1/1 | 0/24 | 2/2 | 0.00% | 4.3 s |
| keyhole-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0088 mm | -0.0000% | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 cut, 1 fillet | 5/6 | 2/2 | 0/8 | 4/4 | 0.00% | 4.6 s |
| countersunk-strip | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 countersunk hole, 1 pattern → 1 extrude, 1 hole, 1 pattern | 6/6 | 1/1 | 0/2 | 6/6 | 0.00% | 7.6 s |
| pocket-island | yes | 0.96 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 pocket, 1 boss → 1 extrude, 1 cut | 4/5 | 2/2 | 0/9 | 6/6 | 0.00% | 4.1 s |
| stepped-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude → 1 extrude | 3/3 | 1/1 | 0/6 | 7/7 | 0.00% | 3.0 s |
| t-slot-block | yes | 0.74 | yes | yes | 0 | **match** | within tolerance | 0.0083 mm | -0.0000% | 1 extrude, 1 cut, 2 hole → 1 extrude, 1 hole | 6/6 | 1/1 | 0/14 | 11/11 | 0.00% | 5.1 s |
| dovetail-slide | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 hole → 1 extrude, 1 hole | 2/5 | 1/1 | 0/10 | 2/2 | 0.00% | 4.3 s |
| gusset-angle | **no** | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude → 3 extrude | 2/4 | 3/3 | 0/10 | 3/3 | 0.00% | 4.0 s |
| cross-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0000% | 1 extrude, 1 fillet, 1 hole, 1 pattern → 1 extrude, 1 hole, 1 pattern, 1 fillet | 4/5 | 1/1 | 0/12 | 9/9 | 0.00% | 7.5 s |
| washer | yes | 0.04 | yes | yes | 0 | **match** | within tolerance | 0.0092 mm | -0.0000% | 1 revolve, 1 chamfer → 1 extrude, 1 hole, 1 chamfer | 4/4 | 1/1 | 0/1 | 4/4 | 0.00% | 5.0 s |
| flatted-spacer | yes | 0.76 | yes | yes | 0 | **match** | within tolerance | 0.0090 mm | +0.0000% | 1 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 3/4 | 1/1 | 0/4 | 4/4 | 0.00% | 5.1 s |
| domed-knob | yes | 0.93 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0073% | 1 revolve, 1 hole → 1 revolve | 0/5 | 0/0 | 1/9 | 0/0 | 0.00% | 7.4 s |
| keyed-pulley | **no** | 1.00 | yes | **no** | 0 | differs | outside tolerance | 0.6092 mm | +0.0099% | 1 revolve, 1 cut → 1 revolve, 1 outline trim | 0/6 | 1/1 | 2/19 | 0/0 | 0.00% | 10.7 s |
| keyed-shaft | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 extrude, 1 pocket, 2 chamfer → 1 extrude, 1 cut, 1 chamfer | 6/6 | 2/2 | 0/4 | 6/6 | 0.00% | 7.3 s |
| hex-bolt-blank | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | +0.0073% | 2 extrude, 1 chamfer → 2 extrude, 1 chamfer | 4/5 | 2/2 | 3/11 | 4/4 | 0.00% | 4.6 s |
| flanged-pipe | yes | 0.78 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 3 extrude, 3 hole, 2 pattern → 1 revolve, 1 hole, 1 pattern | 4/6 | 0/0 | 0/8 | 6/6 | 0.00% | 8.9 s |
| funnel | **no** | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0100 mm | -0.0000% | 1 revolve → 1 revolve | 0/5 | 1/1 | 0/8 | 0/0 | 0.00% | 254.3 s |
| round-end-pin | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve → 1 revolve | 0/4 | 0/0 | 0/8 | 0/0 | 0.00% | 6.0 s |
| open-box | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0088 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell → 1 extrude, 1 fillet, 1 shell | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 5.0 s |
| drafted-boss | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude, 1 hole → 2 extrude, 1 hole | 6/6 | 2/2 | 0/3 | 7/7 | 0.00% | 6.0 s |
| chamfered-cube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 2/2 | 1/1 | 0/2 | 4/4 | 0.00% | 3.8 s |
| filleted-cube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/2 | 1/1 | 0/2 | 4/4 | 0.00% | 14.5 s |
| hinge-leaf | yes | 1.00 | yes | yes | 1 | **match** | within tolerance | 0.0099 mm | -0.0000% | 2 extrude, 1 cut, 1 hole → 3 extrude, 1 cut, 1 hole | 4/6 | 4/4 | 2/14 | 9/9 | 0.00% | 17.8 s |
| bearing-housing | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 2 extrude, 3 hole → 1 extrude, 2 hole | 4/7 | 1/1 | 0/12 | 3/3 | 0.00% | 12.1 s |
| lattice-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 pocket, 1 pattern → 1 extrude, 1 cut, 1 pattern | 4/4 | 2/2 | 0/6 | 7/7 | 0.00% | 4.8 s |
| slotted-disc | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0000% | 1 extrude, 1 cut, 1 pattern, 1 hole → 1 extrude, 1 cut, 1 pattern, 1 hole | 5/5 | 2/2 | 0/5 | 5/5 | 0.00% | 29.9 s |
| cable-clip | yes | 0.78 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 4/7 | 1/1 | 1/12 | 2/2 | 0.00% | 12.6 s |
| corner-bracket | yes | 0.61 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 3 extrude, 3 hole → 1 extrude, 1 cut, 3 hole | 2/3 | 2/2 | 0/6 | 9/9 | 0.00% | 24.5 s |
| cross-drilled | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 1 extrude, 2 hole → 1 extrude, 2 hole | 3/3 | 1/1 | 0/1 | 4/4 | 0.00% | 37.3 s |
| wedge | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0078 mm | +0.0000% | 1 extrude, 1 hole → 1 extrude, 1 hole | 3/5 | 1/1 | 0/3 | 3/3 | 0.00% | 12.1 s |
| rect-tube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell → 1 extrude, 1 fillet, 1 shell | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 5.6 s |
| grooved-standoff | yes | 0.82 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 revolve, 2 chamfer, 2 hole → 1 revolve, 1 chamfer | 3/6 | 0/0 | 0/11 | 8/8 | 0.00% | 30.3 s |
| u-handle | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 fillet, 2 hole → 1 extrude, 1 hole, 1 fillet | 4/6 | 1/1 | 0/14 | 10/11 | 0.00% | 24.7 s |
| snap-hook | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude → 1 extrude | 1/5 | 1/1 | 0/9 | 1/1 | 0.00% | 12.3 s |
| heat-sink | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude, 1 pattern → 1 extrude | 5/6 | 1/1 | 0/34 | 12/12 | 0.00% | 19.7 s |
| sloped-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer, 1 pocket → 1 extrude, 1 cut, 1 chamfer | 5/5 | 2/2 | 0/6 | 7/7 | 0.00% | 20.9 s |
| round-top-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0075 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 27.7 s |
| chamfer-top-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 4/4 | 1/1 | 0/2 | 4/4 | 0.00% | 17.9 s |
| filleted-boss | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 2 fillet → 2 extrude, 2 fillet | 6/6 | 2/2 | 0/3 | 7/7 | 0.00% | 25.5 s |
| chamfered-holes | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 hole, 1 pattern, 1 chamfer → 1 extrude, 1 hole, 1 pattern, 1 chamfer | 5/5 | 1/1 | 0/2 | 7/7 | 0.00% | 30.9 s |
| two-distance-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 13.5 s |
| filleted-pocket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 pocket, 2 fillet → 1 extrude, 1 cut, 2 fillet | 6/6 | 2/2 | 0/6 | 8/8 | 0.00% | 29.4 s |
| round-and-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 18.4 s |
| bent-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 5/5 | 1/1 | 0/4 | 7/7 | 0.00% | 22.3 s |
| rounded-slot | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0062 mm | +0.0000% | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 cut, 1 fillet | 6/6 | 2/2 | 0/6 | 6/6 | 0.00% | 25.4 s |
| round-puck | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 4/4 | 1/1 | 0/1 | 4/4 | 0.00% | 35.2 s |
| block-round-then-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0006 mm | -0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 24.4 s |
| block-chamfer-then-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 1 chamfer, 1 fillet → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 24.5 s |
| block-all-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 4/4 | 1/1 | 0/2 | 4/4 | 0.00% | 40.1 s |
| block-all-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 4/4 | 1/1 | 0/2 | 4/4 | 0.00% | 16.8 s |
| block-three-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0008 mm | +0.0000% | 1 extrude, 2 fillet, 1 chamfer → 1 extrude, 2 fillet, 1 chamfer | 6/6 | 1/1 | 0/2 | 6/6 | 0.00% | 34.3 s |
| block-setback-corners | **no** | 0.90 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 edge round | 3/5 | 1/1 | 0/2 | 3/3 | 0.00% | 149.7 s |
| block-variable-round | yes | 0.96 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 22.5 s |
| pocket-floor-and-rim | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0008 mm | -0.0000% | 1 extrude, 1 pocket, 2 fillet, 1 chamfer → 1 extrude, 1 cut, 2 fillet, 1 chamfer | 9/9 | 2/2 | 0/6 | 9/9 | 0.00% | 37.9 s |
| boss-fillet-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0093 mm | -0.0000% | 2 extrude, 1 fillet, 1 chamfer → 2 extrude, 1 fillet, 1 chamfer | 6/6 | 2/2 | 0/3 | 7/7 | 0.00% | 26.2 s |
| turned-pin-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0084 mm | +0.0000% | 1 revolve, 2 chamfer, 2 fillet → 1 revolve, 2 fillet, 1 chamfer | 6/9 | 0/0 | 0/8 | 10/10 | 0.00% | 41.0 s |
| l-bracket-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 extrude, 2 fillet, 2 hole, 1 chamfer → 1 extrude, 1 hole, 2 fillet, 1 chamfer | 8/8 | 1/1 | 0/8 | 9/9 | 0.00% | 32.5 s |
| slot-round-and-chamfer | yes | 1.00 | yes | yes | 1 | **match** | within tolerance | 0.0097 mm | +0.0000% | 1 extrude, 1 cut, 1 fillet, 1 chamfer → 1 extrude, 1 cut, 1 fillet, 1 chamfer | 6/7 | 2/2 | 0/6 | 7/7 | 0.00% | 29.7 s |
| star-plate-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0111 mm | -0.0025% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 3/5 | 1/1 | 14/20 | 3/3 | 0.00% | 38.7 s |
| angle-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0081 mm | +0.0025% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 21.4 s |
| hex-cone-chamfer | **no** | 0.98 | yes | **no** | 0 | differs | outside tolerance | 0.7760 mm | +0.1847% | 1 extrude, 1 revolve → 1 extrude | 1/3 | 1/1 | 4/10 | 1/1 | 0.67% | 19.4 s |
| ridge-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0092 mm | -0.0254% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/5 | 1/1 | 0/5 | 2/2 | 0.00% | 18.4 s |
| t-slot-inside-rounds | yes | 0.76 | yes | yes | 0 | **match** | within tolerance | 0.0059 mm | +0.0000% | 1 extrude, 2 cut, 1 fillet → 1 extrude, 1 fillet | 4/6 | 1/1 | 0/10 | 10/10 | 0.00% | 32.9 s |
| patterned-filleted-bosses | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 1 fillet, 1 pattern → 2 extrude, 1 pattern, 1 fillet | 8/8 | 2/2 | 0/5 | 8/8 | 0.00% | 34.1 s |
| alternating-top-edges | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 25.7 s |
| cover-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0083 mm | +0.0000% | 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer → 1 extrude, 1 hole, 1 pattern, 2 fillet, 2 chamfer | 9/9 | 1/1 | 0/2 | 10/10 | 0.00% | 75.1 s |
| drafted-block-foot-fillet | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0086 mm | +0.0000% | 2 extrude, 1 draft, 1 fillet → 2 extrude, 1 fillet | 8/8 | 2/2 | 0/6 | 8/8 | 0.00% | 20.9 s |
| drafted-pocket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 pocket, 1 draft → 1 extrude, 1 cut | 7/7 | 2/2 | 0/6 | 7/7 | 0.00% | 19.7 s |
| shelled-box | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0076 mm | +0.0000% | 1 extrude, 2 fillet, 1 shell → 1 extrude, 2 fillet, 1 shell | 6/6 | 1/1 | 0/2 | 6/6 | 0.00% | 7.5 s |
| shelled-box-ribs | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0038 mm | -0.0000% | 3 extrude, 2 fillet, 1 shell → 2 extrude, 2 fillet, 1 shell | 8/8 | 2/2 | 0/10 | 9/9 | 0.00% | 8.1 s |
| shelled-box-bosses | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 5 extrude, 2 fillet, 1 shell, 4 hole → 2 extrude, 2 fillet, 1 shell, 2 pattern, 1 hole | 10/10 | 2/2 | 0/5 | 12/12 | 0.00% | 11.4 s |
| hole-stacks | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 5 hole → 1 extrude, 5 hole | 8/8 | 1/1 | 0/2 | 12/12 | 0.00% | 44.4 s |
| tapped-hole-m6 | **no** | 0.94 | **no** | **no** | 0 | differs | outside tolerance | 2.1286 mm | +0.0940% | 1 extrude, 1 tapped hole → 16 extrude | 0/2 | 0/0 | 0/0 | 0/0 | 4.68% | 52.5 s |
| threaded-rod-m10 | **no** | 0.12 | **no** | **no** | 0 | differs | outside tolerance | 4.1834 mm | -49.9848% | 1 extrude, 1 thread → 8 extrude | 0/2 | 0/0 | 0/0 | 0/0 | 87.10% | 84.7 s |
| partial-bolt-circle | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 hole, 1 pattern → 1 extrude, 1 hole, 1 pattern | 4/6 | 1/1 | 0/1 | 4/4 | 0.00% | 27.9 s |
| slot-row | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 1 extrude, 3 cut, 1 pattern → 1 extrude, 1 cut, 1 pattern | 6/7 | 2/2 | 0/6 | 6/6 | 0.00% | 35.1 s |
| mirrored-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 1 hole, 1 mirror → 1 extrude, 1 hole | 4/6 | 1/1 | 0/12 | 7/7 | 0.00% | 23.8 s |
| flange-oring-groove | yes | 0.86 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 3 extrude, 2 hole, 1 pattern → 1 revolve, 1 hole, 1 pattern | 3/9 | 0/0 | 0/8 | 6/6 | 0.00% | 48.2 s |
| shaft-circlip-groove | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve, 1 chamfer → 1 revolve, 1 chamfer | 3/6 | 0/0 | 0/6 | 6/6 | 0.00% | 27.5 s |
| bore-keyway-chamfered | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 hole, 1 cut, 1 chamfer → 1 extrude, 1 cut, 1 chamfer | 3/6 | 2/2 | 0/5 | 3/3 | 0.00% | 26.0 s |
| side-step | yes | 0.88 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 cut, 1 hole → 1 extrude, 1 hole | 6/6 | 1/1 | 0/4 | 6/6 | 0.00% | 31.8 s |
| boss-on-slope | yes | 1.00 | yes | **no** | 0 | differs | outside tolerance | 5.9889 mm | -0.0000% | 2 extrude → 2 extrude | 4/6 | 2/2 | 0/6 | 3/3 | 0.00% | 30.1 s |
| tower-segment-ports | yes | 1.00 | yes | yes | 5 | differs | outside tolerance | 3.5343 mm | +0.7565% | 3 revolve, 1 extrude, 3 pattern, 1 shell, 1 cut, 1 chamfer → 2 revolve, 1 extrude, 3 pattern, 1 shell, 2 cut, 1 chamfer | 5/17 | 3/3 | 0/24 | 6/7 | 0.44% | 88.3 s |
| three-way-hub | yes | 0.97 | yes | **no** | 3 | differs | outside tolerance | 1.5092 mm | +3.9970% | 4 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer → 3 revolve, 4 pattern, 1 shell, 2 cut, 1 chamfer | 9/19 | 2/2 | 1/28 | 9/10 | 3.79% | 115.8 s |
| funnel-spoked | **no** | 0.95 | yes | **no** | 0 | differs | outside tolerance | 3.5000 mm | +4.8815% | 3 revolve, 1 extrude, 3 pattern, 1 chamfer → 1 revolve, 1 bridge (section across the axis), 1 chamfer, 1 lug (partial revolve), 1 circular pattern, 4 outline trim | 2/23 | 1/1 | 511/575 | 2/2 | 0.73% | 101.9 s |
| strainer-perforated | yes | 1.00 | yes | yes | 3 | differs | outside tolerance | 1.5086 mm | -1.3982% | 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer → 3 revolve, 7 pattern, 2 cut, 3 hole, 1 chamfer | 4/26 | 2/2 | 1/38 | 6/6 | 1.62% | 150.8 s |
| end-cap-drain | | | | | | **failed** | end-cap-drain: FAILED error: step 1 (plugin.run): STL Rebuild: command sketch.fit_curves_to_section failed: invalid para | | | | | | | | | 55.2 s |
| elbow-90-bayonet | yes | 0.64 | yes | yes | 6 | differs | outside tolerance | 35.0000 mm | -34.7257% | 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer → 1 revolve, 4 cut, 2 pattern | 1/14 | 4/4 | 11/30 | 5/5 | 35.36% | 60.5 s |
| reducer-coupler | yes | 1.00 | **no** | **no** | 0 | differs | outside tolerance | 1.0090 mm | -0.4961% | 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer → 2 revolve, 8 extrude, 3 pattern, 2 cut, 2 fillet, 1 chamfer | 7/21 | 10/10 | 0/53 | 12/12 | 0.91% | 168.5 s |
| pump-impeller | yes | 0.36 | yes | yes | 0 | **match** | within tolerance | 0.0141 mm | -0.0002% | 1 revolve, 1 extrude, 2 pattern, 1 hole, 1 cut, 1 chamfer → 3 extrude, 2 pattern, 1 cut, 1 hole, 1 chamfer | 6/12 | 4/4 | 0/12 | 7/7 | 0.00% | 12.6 s |
| bulkhead-fitting | **no** | 0.24 | **no** | **no** | 0 | differs | outside tolerance | 5.1177 mm | -37.7602% | 1 extrude, 2 revolve, 1 hole, 1 thread, 1 chamfer → 12 extrude | 0/12 | 0/0 | 0/0 | 0/0 | 52.67% | 55.2 s |
| gland-nut | **no** | 0.31 | **no** | **no** | 0 | differs | outside tolerance | 0.9876 mm | -6.2296% | 1 extrude, 2 revolve, 1 tapped hole, 1 cut, 1 pattern, 1 chamfer → 16 extrude | 0/10 | 0/0 | 0/0 | 0/0 | 35.13% | 39.3 s |
| net-cup | yes | 0.91 | yes | yes | 27 | differs | outside tolerance | 2.0018 mm | +21.7419% | 1 revolve, 1 fillet, 1 chamfer, 2 cut, 2 pattern, 1 hole → 1 revolve, 1 cut, 1 pattern, 1 fillet, 1 chamfer | 5/15 | 1/1 | 4/22 | 4/4 | 0.00% | 168.7 s |
| sensor-lid | **no** | 0.08 | yes | **no** | 0 | differs | outside tolerance | 30.2671 mm | +8.2220% | 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern → 4 extrude, 1 counterbored hole, 5 outline trim | 5/26 | 4/4 | 87/271 | 7/7 | 54.50% | 68.6 s |
| disc-hole-rings | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0000% | 1 extrude, 4 hole, 3 pattern → 1 extrude, 4 hole, 3 pattern | 3/6 | 1/1 | 0/1 | 3/3 | 0.00% | 18.4 s |
| dish-hole-rings | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0100 mm | +0.0000% | 1 revolve, 4 hole, 3 pattern → 1 revolve, 3 hole, 3 pattern | 4/9 | 0/0 | 0/6 | 5/5 | 0.00% | 28.4 s |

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

- STL: 22480 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6162 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-18.916, 3.308, -1.179]), rebuilt → original 0.0095 mm (at [14.786, 2.137, 0.4])
- Volume 12460.87 → 12460.87 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 7 cylinder, 3 plane; rebuilt 1 cone, 7 cylinder, 3 plane
- Features: original 1 revolve, 1 chamfer, 1 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Chamfer 1
- Dimensions: flange_diameter 44 → **not found**; flange_thickness 5 → base_length_2; body_diameter 24 → **not found**; body_length 20 → **not found**; bore_diameter 14 → **not found**; flange_hole_diameter 4.5 → hole_1_diameter; bore_chamfer 1 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### v-pulley

turned V pulley with a 40 degree groove, a hub on one side and a bore.

- STL: 18274 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8200 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0093 mm (at [-3.434, 4.579, -2.051]), rebuilt → original 0.0096 mm (at [-8.185, 17.599, -5.746])
- Volume 21219.29 → 21217.31 mm³ (-0.0093%), area +0.0030%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 3 plane; rebuilt 2 cone, 5 cylinder, 3 plane
- Features: original 1 revolve; rebuilt Base
- Dimensions: pulley_diameter 50 → **not found**; rim_width 14 → **not found**; hub_diameter 20 → **not found**; hub_length 8 → **not found**; bore_diameter 8 → **not found**; groove_depth 8 → **not found**
- Long dimensions: Base sketch length 8.513503688
- Notes: the designer tree is within tolerance

### stepped-shaft

turned shaft with three diameters, chamfered ends and a shoulder fillet.

- STL: 19196 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5371 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0068 mm (at [-1.221, -0.0, -8.917]), rebuilt → original 0.0063 mm (at [-8.991, 0.0, 0.401])
- Volume 20271.80 → 20271.80 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 1 other, 4 plane; rebuilt 2 cone, 3 cylinder, 1 other, 4 plane
- Features: original 1 revolve, 2 chamfer, 1 fillet; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: d1 20 → **not found**; l1 30 → base_height_3; d2 16 → **not found**; l2 40 → **not found**; d3 12 → **not found**; l3 25 → base_height_2; end_chamfer 1 → chamfer_1_distance; shoulder_radius 1.5 → fillet_1_radius
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### pillow-block

base with two bolt holes and a round-topped tower with a horizontal bore.

- STL: 14140 triangles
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
- Volume 54303.10 → 54303.10 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 2 extrude, 2 hole, 1 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: block_length 50 → **not found**; block_depth 30 → base_height; block_height 40 → **not found**; bore_diameter 12 → **not found**; slot_width 2 → **not found**; screw_diameter 5.5 → hole_1_diameter; counterbore_diameter 10 → hole_1_counterbore_diameter; counterbore_depth 5 → hole_1_counterbore_depth; edge_chamfer 1 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### hex-standoff

hexagonal standoff, 10 mm across flats, with a through hole and chamfered ends.

- STL: 12792 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1098 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0091 mm (at [-1.406, -1.56, 19.592]), rebuilt → original 0.0095 mm (at [-2.07, 0.353, 14.251])
- Volume 1453.47 → 1452.07 mm³ (-0.0964%), area -0.0381%, bounding box within 0.0068 mm
- Faces: original 1 cylinder, 10 plane; rebuilt 1 cylinder, 10 plane
- Features: original 1 extrude, 1 hole, 2 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: across_flats 10 → **not found**; standoff_length 20 → base_height; hole_diameter 4.2 → hole_1_diameter; end_chamfer 0.5 → chamfer_1_distance
- Long dimensions: Base sketch length 5.773502956; Base sketch length 5.773502969
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### slotted-link

rounded-end link bar with a hole at each end and an adjustment slot.

- STL: 6462 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5322 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0085 mm (at [76.418, -1.781, 3.0]), rebuilt → original 0.0068 mm (at [81.223, -3.809, 5.439])
- Volume 9632.12 → 9632.12 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 6 plane; rebuilt 6 cylinder, 6 plane
- Features: original 2 extrude, 2 hole; rebuilt Base, Cut 1, Holes 1
- Dimensions: link_centres 80 → base_length; link_width 20 → base_width; link_thickness 6 → base_height; end_hole_diameter 8 → hole_1_diameter; slot_width 6 → base_height; slot_length 30 → cut_1_length
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### enclosure-lid

shelled lid, 2 mm walls, filleted top edges, two screw bosses inside.

- STL: 19004 triangles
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
- Deviation: original → rebuilt 0.0085 mm (at [39.083, 101.81, 15.607]), rebuilt → original 0.0087 mm (at [-36.982, 102.47, 19.703])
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
- Notes: built by the routes (turned, extrusions, sides, sections): 0% of the STL's surface off both ways, against the designer tree's 6.65%

### rail-frame

base plate and two walls with windows, joined by three round rails across their tops.

- STL: 28784 triangles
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
- Plugin:     extra        6.69 mm2, max 0.825 mm at [39.175358, 82.065872, 59.027779], box [37.303154, 80.647408, 57.335129]..[39.929314, 82.984642, 59.722221]
- Deviation: original → rebuilt 0.8663 mm (at [-34.868, 47.897, 52.578]), rebuilt → original 1.2273 mm (at [-34.0, 47.031, 45.97])
- Volume 64046.74 → 64234.12 mm³ (+0.2926%), area +0.9067%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 28 plane; rebuilt 26 cylinder, 131 plane
- Features: original 3 extrude, 6 post, 3 rail; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Extrude 5, Z addition 2, Z trim 1
- Dimensions: channel_width 80 → **not found**; channel_length 100 → **not found**; base_thickness 4 → **not found**; wall_thickness 6 → **not found**; wall_height 20 → **not found**; bar_diameter 6 → **not found**; arch_height 60 → **not found**
- Long dimensions: Base sketch length 17.034502236; Base sketch length 39.996749805; Base sketch radius 2.967498008; Base sketch length 24.065003985; Base sketch length 39.996749805; Base sketch radius 2.967498008; Base sketch length 24.065003985; Base sketch length 39.996749805; and 19 more
- Flex test: 5/5 ok
- Notes: built from the X side first / Z addition 1 was left out: none of its sketch's 42 region(s) is one to add (largest: 28.210 mm2 at [-36.99972371173491,20.0]; 28.210 mm2 at [-36.99972371173491,50.0]; 28.210 mm2 at [-36.99972371173491,80.0]) / 1 side extrusion(s) from the Z side / Z trim 2 was left out: none of its sketch's 18 region(s) is one to cut (largest: 434.560 mm2 at [0.0,50.00054879317273]; 434.559 mm2 at [7.105427357601002e-15,20.000549291841764]; 434.559 mm2 at [-7.105427357601002e-15,80.00054979028087]) / 1 outline trim(s) from the Z side / 102 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [-34.0, 77.030502, 58.527288], [-34.0, 52.965498, 39.773161], [-34.0, 47.030502, 39.786646], [-34.0, 17.030502, 58.527288], [37.0, 82.94, 61.691994], …) / the R3 round on 12 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at (40.000, 17.060, 58.741): one blend runs inside the band another takes off a face they share / still off the STL: 1.28% of its surface (419 mm²) is beyond the tolerance, in 196 region(s); the largest: material the STL doesn't have over 127.5 mm², up to 0.862 mm off, around (-35.0, 48.0, 39.3); material the STL doesn't have over 126.3 mm², up to 0.858 mm off, around (-34.8, 51.8, 37.7); material the STL doesn't have over 6.7 mm², up to 0.825 mm off, around (39.0, 22.0, 58.8) / built by the routes (turned, extrusions, sides, sections): 1.28% of the STL's surface off both ways, against the designer tree's 14.39%

### star-plate

six-pointed star plate with a centre hole.

- STL: 1922 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7015 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0089 mm (at [-4.258, 2.622, 0.79]), rebuilt → original 0.0080 mm (at [1.761, 4.68, 5.46])
- Volume 15368.76 → 15368.79 mm³ (+0.0002%), area +0.0001%, bounding box within 0.0000 mm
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

- STL: 6152 triangles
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
- Volume 32168.76 → 32168.76 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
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
- Deviation: original → rebuilt 0.0089 mm (at [-1.01, -27.175, 0.55]), rebuilt → original 0.0084 mm (at [-27.685, -1.908, 0.55])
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
- Volume 1710.73 → 1710.73 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 2 cylinder, 2 plane; rebuilt 1 cone, 2 cylinder, 2 plane
- Features: original 1 revolve, 1 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: outer_diameter 30 → base_diameter; inner_diameter 13 → hole_1_diameter; washer_thickness 3 → base_height; edge_chamfer 0.5 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### flatted-spacer

round spacer with two flats across it and a bore.

- STL: 20612 triangles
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

- STL: 21352 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3178 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0093 mm (at [-7.858, 1.117, -1.502]), rebuilt → original 0.0096 mm (at [7.575, -0.0, -2.574])
- Volume 11961.64 → 11960.76 mm³ (-0.0073%), area -0.0037%, bounding box within 0.0012 mm
- Faces: original 3 cylinder, 3 plane, 1 sphere; rebuilt 3 cylinder, 3 plane, 1 sphere
- Features: original 1 revolve, 1 hole; rebuilt Base
- Dimensions: knob_diameter 30 → **not found**; grip_height 12 → **not found**; dome_radius 20 → **not found**; stem_diameter 16 → **not found**; bore_diameter 6 → **not found**
- Long dimensions: Base sketch length 11.998756555
- Notes: the designer tree is within tolerance

### keyed-pulley

turned flat-belt pulley with a hub, a bore and a keyway along the bore.

- STL: 12912 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4805 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0478 mm (at [-1.5, 0.094, 4.872]), rebuilt → original 0.6092 mm (at [-0.891, 0.0, 4.92])
- Volume 15134.64 → 15136.14 mm³ (+0.0099%), area +0.8175%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 6 plane; rebuilt 3 cylinder, 8 plane
- Features: original 1 revolve, 1 cut; rebuilt Revolve, X trim 1
- Dimensions: pulley_diameter 40 → **not found**; rim_width 12 → **not found**; hub_diameter 18 → **not found**; hub_length 6 → **not found**; bore_diameter 10 → **not found**; key_width 3 → **not found**
- Long dimensions: X trim 1 sketch length 11.028929348; X trim 1 sketch length 4.033746675
- Notes: X addition 1 was left out: none of its sketch's 3 region(s) is one to add (largest: 204.955 mm2 at [7.06278331214042,-11.7974752071766]; 185.460 mm2 at [6.858945325137498,12.463657392429631]; 19.440 mm2 at [9.000000000000002,5.46]) / 1 outline trim(s) from the X side / Z trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 517.642 mm2 at [0.0,7.180230343416961]; 19.844 mm2 at [7.310451665749999,15.0]; 19.819 mm2 at [-7.30841024825,15.0]) / still off the STL: 0.00% of its surface (0 mm²) is beyond the tolerance, in 0 region(s); the worst point is 0.609 mm off / built by the routes (turned, extrusions, sides, sections): 0.19% of the STL's surface off both ways, against the designer tree's 1.88%

### keyed-shaft

round shaft with a keyway milled along its top and chamfered ends.

- STL: 14470 triangles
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

- STL: 10060 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1835 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [4.39, 2.393, 30.206]), rebuilt → original 0.0096 mm (at [4.795, 1.416, 15.26])
- Volume 4093.50 → 4093.80 mm³ (+0.0073%), area +0.0066%, bounding box within 0.0025 mm
- Faces: original 1 cone, 1 cylinder, 9 plane; rebuilt 1 cone, 1 cylinder, 9 plane
- Features: original 2 extrude, 1 chamfer; rebuilt Base, Boss 1, Chamfer 1
- Dimensions: across_flats 17 → **not found**; head_height 7 → base_height; shank_diameter 10 → boss_1_diameter; shank_length 30 → boss_1_height; end_chamfer 1 → chamfer_1_distance
- Long dimensions: Base sketch length 9.814954854; Base sketch length 9.814954842; Base sketch length 9.81495487
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### flanged-pipe

tube with a flange at each end, each with four bolt holes.

- STL: 35592 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 20750 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-23.742, -18.339, 0.0]), rebuilt → original 0.0099 mm (at [-1.337, -29.97, 54.0])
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
- Volume 7665.49 → 7665.49 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 2 cylinder, 2 plane; rebuilt 2 cone, 2 cylinder, 2 plane
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: mouth_diameter 60 → **not found**; spout_diameter 12 → **not found**; wall 2 → **not found**; cone_height 30 → **not found**; spout_length 20 → **not found**
- Notes: (0.91, 0.00, 0.42) addition 6 was left out: none of its sketch's 83 region(s) is one to add (largest: 136.168 mm2 at [0.013361904922540193,35.42038662000917]; 0.793 mm2 at [-1.6073902593389848,24.343051505275152]; 0.124 mm2 at [2.8242527963574364,27.07787997996232]) / side extrusion(s) from the (0.91, 0.00, 0.42) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.004 mm before, 1.106 mm after; volume +0.06% before, +2.68% after) / (0.91, 0.00, 0.42) trim 3 was left out: none of its sketch's 17 region(s) is one to cut (largest: 149.525 mm2 at [8.156624135812104,20.512585728422437]; 149.484 mm2 at [-8.155920230863341,20.510057812086284]; 43.835 mm2 at [-8.311620914482003,17.165989984843932]) / (0.91, 0.00, 0.42) trim 4 was left out: none of its sketch's 17 region(s) is one to cut (largest: 149.525 mm2 at [8.156624450032686,20.51258572734485]; 149.484 mm2 at [-8.155919915100483,20.510057810117715]; 43.835 mm2 at [-8.311620600777601,17.165989986391928]) / (0.91, 0.00, 0.42) trim 5 was tried and left out: it changes nothing / (0.91, 0.00, 0.42) trim 7 was tried and left out: it changes nothing / outline trim(s) from the (0.91, 0.00, 0.42) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.004 mm before, 0.036 mm after; volume +0.06% before, -0.16% after) / built by the routes (turned, extrusions, sides, sections): 0% of the STL's surface off both ways, against the designer tree's 69.04%

### round-end-pin

turned pin with hemispherical ends and a retaining groove.

- STL: 20266 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1614 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-0.571, 49.271, -2.528]), rebuilt → original 0.0000 mm (at [-0.571, 49.271, -2.528])
- Volume 3608.64 → 3608.64 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane, 2 sphere; rebuilt 3 cylinder, 2 plane, 2 sphere
- Features: original 1 revolve; rebuilt Base
- Dimensions: pin_diameter 10 → **not found**; pin_length 50 → **not found**; groove_width 2 → **not found**; groove_depth 1 → **not found**
- Notes: the designer tree is within tolerance

### open-box

open-topped box with rounded vertical corners and 2 mm walls.

- STL: 19190 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 15388 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0075 mm (at [0.286, 4.171, 14.855]), rebuilt → original 0.0088 mm (at [0.254, 4.273, 13.747])
- Volume 15009.49 → 15009.49 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 11 plane; rebuilt 8 cylinder, 11 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Fillet 1, Shell
- Dimensions: box_length 60 → base_length; box_width 40 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; wall 2 → wall_thickness
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### drafted-boss

plate with a 5 degree drafted round boss and a hole through it.

- STL: 9238 triangles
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

- STL: 23168 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4444 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [14.064, -0.041, 8.0]), rebuilt → original 0.0098 mm (at [3.573, 1.478, 4.256])
- Volume 5733.54 → 5733.54 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 8 plane; rebuilt 4 cylinder, 8 plane
- Features: original 2 extrude, 1 cut, 1 hole; rebuilt Base, Step 1, Boss 1, Boss 2, Hole 1
- Dimensions: leaf_length 50 → base_length; leaf_width 30 → **not found**; leaf_thickness 3 → base_width; knuckle_diameter 8 → **not found**; pin_diameter 3 → base_width; gap_width 10 → step_1_length
- Long dimensions: Boss 1 sketch length 1.127016654; Boss 2 sketch length 1.127016654
- Flex test: 9/9 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree is within tolerance

### bearing-housing

base plate with a round boss lying across it, bored through, and two base holes.

- STL: 13270 triangles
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

- STL: 15604 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11303 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-39.994, 0.691, 0.0]), rebuilt → original 0.0096 mm (at [-32.632, -23.133, 1.536])
- Volume 20839.02 → 20839.02 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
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
- Long dimensions: Base sketch length 2.125628237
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

- STL: 30062 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6460 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [13.38, 6.781, 37.469]), rebuilt → original 0.0095 mm (at [-14.78, 2.561, 7.208])
- Volume 25285.46 → 25285.46 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane; rebuilt 3 cylinder, 2 plane
- Features: original 1 extrude, 2 hole; rebuilt Base, Hole 1, Hole 2
- Dimensions: bar_diameter 30 → base_diameter; bar_length 40 → base_height; cross_hole_diameter 8 → hole_1_diameter
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### wedge

wedge block with a sloped top and a hole through its base.

- STL: 3062 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7498 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0069 mm (at [46.759, 11.407, 7.716]), rebuilt → original 0.0078 mm (at [46.883, 18.529, 6.181])
- Volume 35597.88 → 35597.88 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole 1
- Dimensions: wedge_length 60 → **not found**; wedge_width 30 → base_height; low_height 10 → **not found**; high_height 30 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### rect-tube

rectangular tube with rounded corners inside and out.

- STL: 38926 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 16349 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [39.178, 2.253, 65.291]), rebuilt → original 0.0094 mm (at [39.178, 22.747, 4.709])
- Volume 23518.14 → 23518.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 10 plane; rebuilt 8 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Fillet 1, Shell
- Dimensions: tube_width 40 → base_length; tube_height 25 → base_height; tube_length 70 → base_width; wall 3 → wall_thickness; outer_radius 5 → fillet_1_radius
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### grooved-standoff

turned standoff with a relief groove, chamfered ends and a tapping hole each end.

- STL: 24768 triangles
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
- Flex test: 10/11 ok (failed: base_length +10%)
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
- Deviation: original → rebuilt 0.0000 mm (at [10.462, 31.327, 0.0]), rebuilt → original 0.0000 mm (at [5.0, 4.444, 0.0])
- Volume 66480.00 → 66480.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 plane; rebuilt 12 plane
- Features: original 1 extrude, 1 chamfer, 1 pocket; rebuilt Base, Pocket 1, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 30 → base_height; slope 12 → chamfer_1_distance; pocket_depth 6 → pocket_1_depth
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### round-top-plate

plate with rounded corners and its whole top edge rounded.

- STL: 16742 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9646 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0075 mm (at [0.832, 45.552, 5.555]), rebuilt → original 0.0075 mm (at [79.168, 4.448, 5.555])
- Volume 31351.51 → 31351.51 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 6 plane; rebuilt 8 cylinder, 4 other, 6 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: plate_length 80 → base_length; plate_width 50 → base_width; plate_thickness 8 → base_height; corner_radius 8 → base_height; top_radius 2 → fillet_2_radius
- Flex test: 5/5 ok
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

- STL: 9718 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9464 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [4.991, -8.666, 17.277]), rebuilt → original 0.0093 mm (at [-3.832, 9.247, 8.761])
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
- Deviation: original → rebuilt 0.0062 mm (at [15.003, 20.158, 2.669]), rebuilt → original 0.0050 mm (at [54.99, 19.691, 5.459])
- Volume 19326.52 → 19326.52 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 2 other, 8 plane; rebuilt 4 cylinder, 2 other, 8 plane
- Features: original 1 extrude, 1 cut, 1 fillet; rebuilt Base, Cut 1, Fillet 1
- Dimensions: plate_length 70 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_length 40 → base_width; slot_width 10 → cut_1_width; slot_edge_radius 1.5 → fillet_1_radius
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### round-puck

round puck with its top edge rounded and its bottom edge chamfered.

- STL: 19030 triangles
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
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### boss-fillet-chamfer

plate with a round boss, a fillet R3 at its foot and its top edge chamfered 1.

- STL: 5498 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9278 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [1.013, -9.958, 8.761]), rebuilt → original 0.0093 mm (at [-2.77, 9.609, 10.209])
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

- STL: 7416 triangles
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

- STL: 20576 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3973 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0111 mm (at [-13.649, -22.089, 7.377]), rebuilt → original 0.0107 mm (at [-13.599, -22.067, 7.343])
- Volume 10402.24 → 10401.98 mm³ (-0.0025%), area -0.0028%, bounding box within 0.0005 mm
- Faces: original 20 cylinder, 10 other, 12 plane; rebuilt 20 cylinder, 10 other, 12 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: outer_radius 30 → **not found**; inner_radius 15 → **not found**; plate_thickness 8 → base_height; corner_radius 2 → fillet_1_radius; top_radius 1 → fillet_2_radius
- Long dimensions: Base sketch length 19.921965208; Base sketch length 19.921965815; Base sketch length 19.921964953; Base sketch length 19.921965598; Base sketch length 19.921965019; Base sketch length 19.921965965; Base sketch distance x 17.633558352; Base sketch distance y 24.270509786; and 6 more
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

- STL: 5634 triangles
- Plugin:     extra        1.83 mm2, max 0.447 mm at [5.298078, 9.380764, 14.553418], box [4.2238, 8.329392, 14.394348]..[6.350412, 9.769122, 14.832087]
- Deviation: original → rebuilt 0.5216 mm (at [-10.9, 0.0, 14.478]), rebuilt → original 0.7760 mm (at [-11.55, 0.0, 15.0])
- Volume 5187.47 → 5197.05 mm³ (+0.1847%), area +0.9585%, bounding box within 0.0030 mm
- Faces: original 6 cone, 8 plane; rebuilt 8 plane
- Features: original 1 extrude, 1 revolve; rebuilt Base
- Dimensions: across_flats 20 → **not found**; prism_height 15 → base_height; chamfer_angle 30 → **not found**
- Long dimensions: Base sketch length 11.54850433; Base sketch length 11.547; Base sketch length 11.54850433; Base sketch length 11.547
- Flex test: 1/1 ok
- Notes: still off the STL: 0.67% of its surface (12 mm²) is beyond the tolerance, in 10 region(s); the largest: material the STL doesn't have over 2.1 mm², up to 0.447 mm off, around (10.5, 0.0, 14.7); material the STL doesn't have over 2.0 mm², up to 0.448 mm off, around (-10.5, 0.0, 14.7); material the STL doesn't have over 1.9 mm², up to 0.447 mm off, around (5.3, -9.2, 14.6) / built by the routes (turned, extrusions, sides, sections): 1.54% of the STL's surface off both ways, against the designer tree's 100%

### ridge-round

prism with a roof-shaped section (slopes of 30 degrees), its 120 degree ridge rounded R2.

- STL: 3380 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6560 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [20.378, 21.202, 48.727]), rebuilt → original 0.0083 mm (at [20.543, 21.149, 48.669])
- Volume 31536.25 → 31528.25 mm³ (-0.0254%), area -0.0107%, bounding box within 0.0076 mm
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

- STL: 36956 triangles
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
- Deviation: original → rebuilt 0.0086 mm (at [14.186, 15.654, 5.342]), rebuilt → original 0.0078 mm (at [65.318, 24.207, 5.817])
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

### shelled-box

box 80 x 50 x 30, vertical edges R6 and bottom edges R2, shelled 2 mm with its top open.

- STL: 25026 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 21850 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0050 mm (at [79.99, 44.201, 6.366]), rebuilt → original 0.0076 mm (at [79.992, 44.308, 6.406])
- Volume 21357.55 → 21357.55 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 other, 11 plane; rebuilt 12 cylinder, 4 other, 11 plane
- Features: original 1 extrude, 2 fillet, 1 shell; rebuilt Base, Fillet 1, Fillet 2, Shell
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_2_radius; wall_thickness 2 → fillet_2_radius
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### shelled-box-ribs

C3's shelled box with two 2 mm ribs across it, 20 mm tall.

- STL: 25370 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 25370 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0038 mm (at [0.709, 46.82, 8.25]), rebuilt → original 0.0037 mm (at [0.676, 46.762, 8.094])
- Volume 25037.55 → 25037.55 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 other, 19 plane; rebuilt 12 cylinder, 4 other, 19 plane
- Features: original 3 extrude, 2 fillet, 1 shell; rebuilt Base, Fillet 1, Fillet 2, Shell, Boss 1
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_2_radius; wall_thickness 2 → fillet_2_radius; rib_thickness 2 → fillet_2_radius; rib_height 20 → boss_1_height
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### shelled-box-bosses

C3's shelled box with four 8 mm screw bosses inside, 20 mm tall, each with a 3 mm hole 15 deep.

- STL: 55680 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24424 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [64.434, 39.811, 3.764]), rebuilt → original 0.0094 mm (at [14.43, 8.823, 3.396])
- Volume 24954.68 → 24954.68 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 20 cylinder, 4 other, 19 plane; rebuilt 20 cylinder, 4 other, 19 plane
- Features: original 5 extrude, 2 fillet, 1 shell, 4 hole; rebuilt Base, Fillet 1, Fillet 2, Shell, Boss 1, Boss 1 pattern, Holes 1, Holes 1 pattern
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_2_radius; wall_thickness 2 → fillet_2_radius; boss_diameter 8 → boss_1_diameter; boss_height 20 → boss_1_height; hole_diameter 3 → hole_1_diameter; hole_depth 15 → hole_1_depth
- Flex test: 12/12 ok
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

- STL: 17304 triangles
- Plugin:     mixed      252.82 mm2, max 0.628 mm at [21.90373, 17.681419, 0.671988], box [17.0, 17.0, 0.050075]..[23.0, 23.0, 12.0]
- Deviation: original → rebuilt 0.6368 mm (at [22.189, 17.949, 0.651]), rebuilt → original 2.1286 mm (at [19.768, 20.232, 0.75])
- Volume 18924.51 → 18942.29 mm³ (+0.0940%), area -0.4705%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 50 other, 6 plane; rebuilt 15 cylinder, 35 plane
- Features: original 1 extrude, 1 tapped hole; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: plate_size 40 → **not found**; plate_thickness 12 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 0.0, 1.0], covers 95.2% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 95.2% of the surface; this version needs 70%) / a partial build: 16 section extrude(s) along [0.0000, 0.0000, 1.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / still off the STL: 4.68% of its surface (253 mm²) is beyond the tolerance, in 1 region(s); the largest: a surface out of place over 252.8 mm², up to 0.628 mm off, around (20.0, 20.0, 6.1) / built by the routes (turned, extrusions, sides, sections): 4.68% of the STL's surface off both ways, against the designer tree's 6.06%

### threaded-rod-m10

rod 10 mm across and 30 long with a modelled M10 thread along it.

- STL: 44212 triangles
- Plugin:     missing   1332.42 mm2, max 1.898 mm at [2.222028, -4.446687, 0.0], box [-4.999992, -4.999883, 0.0]..[4.999982, 4.999999, 30.0]
- Deviation: original → rebuilt 1.9044 mm (at [1.913, -4.619, 0.0]), rebuilt → original 4.1834 mm (at [0.001, 0.0, 9.375])
- Volume 1954.25 → 977.42 mm³ (-49.9848%), area -3.7348%, bounding box within 1.8750 mm
- Faces: original 2 cylinder, 2 other, 2 plane; rebuilt 33 cylinder, 60 plane
- Features: original 1 extrude, 1 thread; rebuilt ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: rod_diameter 10 → **not found**; rod_length 30 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 0.0, 1.0], covers 16.2% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 16.2% of the surface; this version needs 70%) / a partial build: 8 section extrude(s) along [0.0000, 0.0000, 1.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / slab 1 was left out: its section has no region to extrude / slab 3 was left out: its section has no region to extrude / slab 5 was left out: its section has no region to extrude / slab 7 was left out: its section has no region to extrude / slab 9 was left out: its section has no region to extrude / slab 11 was left out: its section has no region to extrude / slab 13 was left out: its section has no region to extrude / slab 15 was left out: its section has no region to extrude / still off the STL: 87.10% of its surface (1332 mm²) is beyond the tolerance, in 1 region(s); the largest: material the rebuild lacks over 1332.4 mm², up to 1.898 mm off, around (0.0, -0.1, 14.7) / built by the routes (turned, extrusions, sides, sections): 89.23% of the STL's surface off both ways, against the designer tree's 100%

### partial-bolt-circle

disc 100 across and 10 thick with five 8 mm holes over 120 degrees of an 80 mm bolt circle.

- STL: 13322 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 19598 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [33.492, -37.125, 4.73]), rebuilt → original 0.0089 mm (at [49.125, 9.313, 5.0])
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

- STL: 23830 triangles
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

- STL: 16000 triangles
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

- STL: 2910 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11231 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0119 mm (at [35.213, 23.923, 31.284]), rebuilt → original 5.9889 mm (at [29.997, 20.0, 30.004])
- Volume 72904.78 → 72904.78 mm³ (-0.0000%), area +2.0139%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 8 plane
- Features: original 2 extrude; rebuilt Base, Boss 1
- Dimensions: wedge_length 60 → **not found**; wedge_width 40 → base_height; high_end 40 → base_height; low_end 20 → **not found**; boss_diameter 12 → boss_1_diameter; boss_height 8 → boss_1_height
- Flex test: 3/3 ok
- Notes: the designer tree was kept: 0% of the STL's surface off both ways, against the routes' 0%

### tower-segment-ports

TS-60 tower segment 150 long with four 40 mm planting ports at 45 degrees, shelled 2.5 mm, three bayonet lugs in its socket, three L-grooves on its spigot, rims chamfered.

- STL: 43528 triangles
- Plugin:     extra       13.54 mm2, max 1.084 mm at [-3.281657, 44.085365, 28.395063], box [-8.874352, 43.759769, 27.165066]..[1.701651, 45.83453, 28.922138]
- Deviation: original → rebuilt 1.5079 mm (at [25.475, 0.0, -9.815]), rebuilt → original 3.5343 mm (at [27.5, 47.75, 0.0])
- Volume 107807.11 → 108622.69 mm³ (+0.7565%), area +0.6625%, bounding box within 0.0000 mm
- Faces: original 7 cone, 18 cylinder, 36 plane; rebuilt 7 cone, 18 cylinder, 40 plane
- Features: original 3 revolve, 1 extrude, 3 pattern, 1 shell, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Shell, Lug 1, Lug 1 pattern, Step 1, Step 2, Step 2 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → wall_thickness; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; tube_length 150 → **not found**; port_diameter 40 → branch_1_diameter; port_angle 45 → **not found**; port_count 4 → **not found**; port_length 85 → **not found**; port_height 40 → branch_1_diameter; rim_chamfer 1 → chamfer_1_distance
- Flex test: 6/7 ok (failed: branch_1_diameter +10%)
- Notes: 5 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree was kept: 0.67% of the STL's surface off both ways, against the routes' 93.18%

### three-way-hub

TS-60 hub 110 long with three 50 mm branches at 45 degrees and 120 apart, shelled 2.5 mm, an O-ring groove near each branch end, three bayonet lugs in its socket and three L-grooves on its spigot.

- STL: 34870 triangles
- Plugin:     missing    113.56 mm2, max 1.300 mm at [-25.550781, 0.0, -9.614968], box [-26.150711, 0.0, -21.530962]..[-14.307281, 5.3, -7.837746]
- Deviation: original → rebuilt 1.5092 mm (at [3.064, 3.508, 27.128]), rebuilt → original 1.2490 mm (at [18.418, 3.644, -18.422])
- Volume 90289.59 → 93898.49 mm³ (+3.9970%), area +0.8814%, bounding box within 0.0019 mm
- Faces: original 6 cone, 22 cylinder, 41 plane; rebuilt 6 cone, 28 cylinder, 47 plane
- Features: original 4 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Shell, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Step 2, Step 2 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → wall_thickness; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → branch_1_height_2; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; hub_length 110 → **not found**; branch_diameter 50 → **not found**; branch_angle 45 → **not found**; branch_count 3 → branch_1_height_2; branch_length 90 → branch_1_height; branch_height 25 → branch_1_length; groove_width 3 → branch_1_height_2; groove_depth 1.2 → branch_1_length_2; rim_chamfer 1 → chamfer_1_distance
- Long dimensions: Step 1 sketch length 1.345716823
- Flex test: 9/10 ok (failed: branch_1_length +10%)
- Notes: 3 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree was kept: 13.92% of the STL's surface off both ways, against the routes' 100%

### funnel-spoked

TS-60 socket over a 40-degree funnel cone and a spout, a drip hub held in the spout by four spokes with 45-degree sides, three overflow windows in the socket, three bayonet lugs, the rims chamfered.

- STL: 26022 triangles
- Plugin:     missing     11.81 mm2, max 1.000 mm at [7.029737, 10.0, -3.0], box [5.5, 10.0, -3.0]..[11.427732, 11.288352, -1.711648]
- Deviation: original → rebuilt 1.2483 mm (at [22.024, 42.0, 18.48]), rebuilt → original 3.5000 mm (at [-29.571, 45.5, -5.055])
- Volume 19599.55 → 20556.31 mm³ (+4.8815%), area +3.2567%, bounding box within 0.0000 mm
- Faces: original 4 cone, 9 cylinder, 47 plane; rebuilt 4 cone, 9 cylinder, 55 plane
- Features: original 3 revolve, 1 extrude, 3 pattern, 1 chamfer; rebuilt Revolve, Bridge 1, Chamfer 1, Lug, Lug pattern, (0.81, 0.00, -0.58) trim 2, (0.81, 0.00, -0.58) trim 3, (0.81, 0.00, -0.58) trim 4, (0.81, 0.00, -0.58) trim 6
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_angle; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; socket_length 20 → **not found**; cone_angle 40 → **not found**; spout_diameter 29 → **not found**; spout_bore 24 → **not found**; hub_diameter 12 → **not found**; hub_bore 6 → **not found**; spoke_count 4 → **not found**; spoke_width 6 → **not found**; spoke_height 2 → **not found**; window_angle 40 → **not found**; window_count 3 → **not found**; window_height 7 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Long dimensions: Profile length 24.113580904; Profile length 10.618; (0.81, 0.00, -0.58) trim 2 sketch length 4.86182195; (0.81, 0.00, -0.58) trim 2 sketch length 4.862159065; (0.81, 0.00, -0.58) trim 2 sketch length 2.91017159; (0.81, 0.00, -0.58) trim 2 sketch length 24.191891794; (0.81, 0.00, -0.58) trim 2 sketch length 9.543931731; (0.81, 0.00, -0.58) trim 2 sketch length 1.421019015; and 503 more
- Flex test: 2/2 ok
- Notes: (0.81, 0.00, -0.58) addition 1 was left out: none of its sketch's 5 region(s) is one to add (largest: 431.964 mm2 at [1.033151580677906,28.4511685247438]; 300.679 mm2 at [0.008752316327655052,38.84768339538912]; 54.077 mm2 at [0.17990197500244776,25.120131306774915]) / side extrusion(s) from the (0.81, 0.00, -0.58) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.083 mm before, 0.377 mm after; volume +5.44% before, +5.83% after) / (0.81, 0.00, -0.58) trim 1 was tried and left out: it changes nothing / (0.81, 0.00, -0.58) trim 5 was left out: none of its sketch's 6 region(s) is one to cut (largest: 738.515 mm2 at [-1.014765670941994,40.85312581354757]; 411.395 mm2 at [-0.004511872929928273,31.104562165282676]; 125.352 mm2 at [-15.26431762022752,27.623636503384446]) / 4 outline trim(s) from the (0.81, 0.00, -0.58) side / (0.19, 0.00, 0.98) addition 1 was left out: none of its sketch's 20 region(s) is one to add (largest: 480.923 mm2 at [-0.021075412727608267,48.68246573784114]; 1.018 mm2 at [10.716721355958375,45.49999999999772]; 0.212 mm2 at [6.843181315956944,37.77075387420344]) / side extrusion(s) from the (0.19, 0.00, 0.98) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.073 mm before, 0.261 mm after; volume +4.95% before, +5.17% after) / (0.19, 0.00, 0.98) trim 2 was left out: none of its sketch's 8 region(s) is one to cut (largest: 704.169 mm2 at [-0.2617594239492469,32.779606953633746]; 172.845 mm2 at [18.766471228507132,33.511636270416105]; 166.224 mm2 at [-18.534574682447214,32.74494171730243]) / outline trim(s) from the (0.19, 0.00, 0.98) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.073 mm before, 0.073 mm after; volume +4.95% before, +4.95% after) / still off the STL: 0.73% of its surface (122 mm²) is beyond the tolerance, in 14 region(s); the largest: a surface out of place over 15.0 mm², up to 1.000 mm off, around (-2.4, 10.5, -8.8); a surface out of place over 14.0 mm², up to 1.000 mm off, around (2.5, 10.4, -8.0); material the rebuild lacks over 13.8 mm², up to 1.000 mm off, around (-8.7, 10.4, -2.5) / built by the routes (turned, extrusions, sides, sections): 5.06% of the STL's surface off both ways, against the designer tree's 9.28%

### strainer-perforated

TS-60 strainer section 50 long: a 2 mm floor with a collar, 37 holes of 3.5 mm in a centre hole and rings of 6, 12 and 18, four 30-degree windows, three bayonet lugs, three L-grooves on the spigot.

- STL: 46392 triangles
- Plugin:     missing    128.08 mm2, max 1.600 mm at [-25.90906, 5.3, -8.602945], box [-26.209944, 0.0, -21.530962]..[-14.307281, 5.3, -7.637336]
- Deviation: original → rebuilt 1.5086 mm (at [-5.833, 3.975, 26.67]), rebuilt → original 1.2495 mm (at [6.739, 3.644, 25.163])
- Volume 25526.88 → 25169.97 mm³ (-1.3982%), area -0.5403%, bounding box within 0.0000 mm
- Faces: original 3 cone, 50 cylinder, 52 plane; rebuilt 3 cone, 50 cylinder, 52 plane
- Features: original 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer; rebuilt Base, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Step 2, Step 2 pattern, Holes 1, Holes 1 pattern, Holes 2, Holes 2 pattern, Holes 3, Holes 3 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; section_length 50 → **not found**; floor_thickness 2 → **not found**; floor_height 20 → **not found**; collar_diameter 36 → **not found**; collar_height 8 → **not found**; hole_diameter 3.5 → hole_1_diameter; ring_1_diameter 11 → **not found**; ring_1_count 6 → **not found**; ring_2_diameter 22 → **not found**; ring_2_count 12 → **not found**; ring_3_diameter 43 → **not found**; ring_3_count 18 → **not found**; window_angle 30 → lug_1_angle; window_count 4 → **not found**; window_height 10 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Long dimensions: Step 1 sketch length 1.345718475
- Flex test: 6/6 ok
- Notes: 3 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree was kept: 1.82% of the STL's surface off both ways, against the routes' 11.01%

### end-cap-drain

TS-60 end cap: spigot with three L-grooves, a 66 mm flange with twelve grip ribs, a closed top with a two-step hose barb drain on its axis and four 3 mm vent holes, the spigot end and barb tip chamfered.

- STL: 23836 triangles
- Plugin: end-cap-drain: FAILED error: step 1 (plugin.run): STL Rebuild: command sketch.fit_curves_to_section failed: invalid parameters for `sketch.fit_curves_to_section`: the end-cap-drain projects to nothing on this sketch plane
- **Failed:** end-cap-drain: FAILED error: step 1 (plugin.run): STL Rebuild: command sketch.fit_curves_to_section failed: invalid parameters for `sketch.fit_curves_to_section`: the end-cap-drain projects to nothing on this sketch plane

### elbow-90-bayonet

TS-60 90-degree elbow, bend radius 60: the bend a partial revolve of the tube's ring, a 35 mm socket on the outlet with three bayonet lugs, a spigot with three L-grooves on the inlet, the socket mouth chamfered.

- STL: 48114 triangles
- Plugin:     missing   6264.40 mm2, max 16.804 mm at [24.799999, -16.700001, 0.0], box [-28.646439, -16.700001, -28.865601]..[29.328449, 0.0, 29.087217]
- Deviation: original → rebuilt 35.0000 mm (at [95.0, 78.302, -23.771]), rebuilt → original 1.2513 mm (at [60.0, 86.971, -9.95])
- Volume 65202.49 → 42560.44 mm³ (-34.7257%), area -35.1363%, bounding box within 35.0000 mm
- Faces: original 2 cone, 10 cylinder, 2 other, 33 plane; rebuilt 1 cylinder, 2 other, 5 plane
- Features: original 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer; rebuilt Base, Step 2, Step 3, Step 3 pattern, Step 4, Step 4 pattern, Step 5
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → **not found**; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; bend_radius 60 → **not found**; bend_angle 90 → base_angle; socket_length 35 → **not found**; rim_chamfer 1 → **not found**
- Long dimensions: Step 2 sketch length 31.213762114; Step 2 sketch length 31.21376212; Step 2 sketch distance x 86.286572743; Step 2 sketch distance y 8.078743308; Step 2 sketch distance x 56.136401071; Step 3 sketch length 1.345716467; Step 5 sketch length 31.21376212; Step 5 sketch length 31.213762114; and 3 more
- Flex test: 5/5 ok
- Notes: Step 1 was left out: its sketch has no closed profile. The material it would have removed is still in the solid, and the check counts it as extra / Step 6 was left out: its sketch has no closed profile. The material it would have removed is still in the solid, and the check counts it as extra / Hole 1 was left out: there is no face to start on at [0.0, 0.0, 0.0] / 6 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree was kept: 41.54% of the STL's surface off both ways, against the routes' 95.96%

### reducer-coupler

TS-60 socket to TS-40 spigot reducer: a 45-degree cone with filleted corners, eight grip ribs on the socket, three bayonet lugs, three L-grooves on the 34.6 mm spigot, the mouth chamfered.

- STL: 31694 triangles
- Plugin:     missing     69.14 mm2, max 1.000 mm at [13.693316, 3.533333, -10.572753], box [12.697515, 0.0, -11.750026]..[16.299999, 5.3, -1.288907]
- Deviation: original → rebuilt 1.0090 mm (at [13.984, 2.454, -10.185]), rebuilt → original 1.0069 mm (at [-14.952, 2.282, -6.47])
- Volume 29817.26 → 29669.35 mm³ (-0.4961%), area -0.2144%, bounding box within 0.0000 mm
- Faces: original 5 cone, 12 cylinder, 2 other, 66 plane; rebuilt 5 cone, 12 cylinder, 2 other, 69 plane
- Features: original 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 2, Branch 3, Branch 4, Branch 5, Branch 6, Branch 7, Branch 8, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Step 2, Step 2 pattern, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → fillet_2_radius; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; small_diameter 40 → **not found**; small_spigot_diameter 34.6 → **not found**; small_wall 2.3 → **not found**; length 70 → **not found**; cone_angle 45 → **not found**; outer_fillet 5 → fillet_1_radius; inner_fillet 3 → fillet_2_radius; rib_count 8 → **not found**; rib_width 2 → branch_1_width; rib_length 20 → branch_1_length; rim_chamfer 1 → chamfer_1_distance
- Flex test: 12/12 ok
- Notes: the designer tree was kept: 3.39% of the STL's surface off both ways, against the routes' 4.89%

### pump-impeller

open pump impeller: a 70 mm backplate with a 16 mm hub, six curved vanes 2 mm thick and 9 tall, six 4 mm balance holes, a 6 mm D bore through, the hub chamfered.

- STL: 20776 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13003 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0115 mm (at [-11.941, 5.476, 9.023]), rebuilt → original 0.0141 mm (at [-18.123, 4.29, -19.553])
- Volume 16880.66 → 16880.63 mm³ (-0.0002%), area -0.0003%, bounding box within 0.0000 mm
- Faces: original 1 cone, 21 cylinder, 22 plane; rebuilt 1 cone, 21 cylinder, 22 plane
- Features: original 1 revolve, 1 extrude, 2 pattern, 1 hole, 1 cut, 1 chamfer; rebuilt Base, Boss 1, Boss 2, Boss 2 pattern, Cut 1, Holes 1, Holes 1 pattern, Chamfer 1
- Dimensions: plate_diameter 70 → base_diameter; plate_thickness 3 → base_height; hub_diameter 16 → boss_1_diameter; hub_height 15 → **not found**; vane_count 6 → **not found**; vane_thickness 2 → **not found**; vane_height 9 → boss_2_height; balance_hole_diameter 4 → hole_1_diameter; balance_hole_circle 36 → **not found**; bore_diameter 6 → **not found**; bore_flat 2.2 → **not found**; hub_chamfer 0.8 → chamfer_1_distance
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### bulkhead-fitting

bulkhead fitting: 36 mm hex flange 6 thick, a 24 mm shank 24 long with a modelled M24x1.5 thread, a two-step 18 mm hose barb below, a 10 mm bore through, an O-ring groove 3 wide and 1 deep in the flange's face.

- STL: 55996 triangles
- Plugin:     mixed      132.00 mm2, max 1.507 mm at [14.81102, 5.0, -2.331848], box [-15.011726, 5.0, -15.011726]..[15.592758, 5.0, 15.011726]
- Deviation: original → rebuilt 5.1177 mm (at [14.551802, 0.0, -2.726501]), rebuilt → original 3.2642 mm (at [-5.208274, 5.0, -6.411604])
- Volume 16907.17 → 10522.99 mm³ (-37.7602%), area -19.7249%, bounding box within 0.0000 mm
- Faces: original 3 cone, 6 cylinder, 2 other, 14 plane; rebuilt 20 cylinder, 42 plane
- Features: original 1 extrude, 2 revolve, 1 hole, 1 thread, 1 chamfer; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: hex_across_flats 36 → **not found**; flange_thickness 6 → **not found**; shank_diameter 24 → **not found**; shank_length 24 → **not found**; thread_pitch 1.5 → **not found**; barb_diameter 18 → **not found**; barb_length 25 → **not found**; bore_diameter 10 → **not found**; groove_inner_diameter 27 → **not found**; groove_width 3 → **not found**; groove_depth 1 → **not found**; bore_chamfer 0.5 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 1.0, 0.0], covers 68.1% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 68.1% of the surface; this version needs 70%) / a partial build: 12 section extrude(s) along [0.0000, 1.0000, 0.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / slab 6 (0.000 to 5.000 mm) was left out: SolidCraft refused to join it (body `bulkhead-fitting`: the operation failed: SMLib boolean: SMLib's check refuses the result: 3 failed tests:
SmEdgeuse::Test #11 Bad UVTrimCurve: Edgeuse->UVTrimCurve has zero length (offset=2.0878) / slab 9 (9.429 to 12.857 mm) was left out: SolidCraft refused to join it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::api_brep::boolean: stage_failed: merging the other operand into the primary failed: the result of two solids has an edge where more than two) / still off the STL: 52.67% of its surface (4709 mm²) is beyond the tolerance, in 7 region(s); the largest: a surface out of place over 2358.9 mm², up to 1.754 mm off, around (-0.2, 18.0, 0.1); material the rebuild lacks over 1474.6 mm², up to 5.118 mm off, around (0.5, 1.0, 0.1); a surface out of place over 503.4 mm², up to 0.625 mm off, around (-0.0, -19.1, -0.0) / built by the routes (turned, extrusions, sides, sections): 54.29% of the STL's surface off both ways, against the designer tree's 73.1%

### gland-nut

gland nut for the bulkhead: 36 mm hex 12 thick, a 33 mm collar 3 high with six spanner notches, a modelled M24x1.5 tapped hole through, the hex's corners chamfered 30 degrees on both faces.

- STL: 33996 triangles
- Plugin:     missing      6.08 mm2, max 0.083 mm at [9.623998, 14.5, -12.781966], box [9.623998, 14.5, -12.781966]..[15.887147, 14.5, -1.896991]
- Deviation: original → rebuilt 0.9876 mm (at [8.649, 0.352, -7.098]), rebuilt → original 0.9231 mm (at [13.373, 0.923, -11.438])
- Volume 9518.71 → 8925.73 mm³ (-6.2296%), area -2.9814%, bounding box within 0.9231 mm
- Faces: original 18 cone, 3 cylinder, 42 other, 33 plane; rebuilt 61 cylinder, 142 plane
- Features: original 1 extrude, 2 revolve, 1 tapped hole, 1 cut, 1 pattern, 1 chamfer; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: hex_across_flats 36 → **not found**; nut_thickness 12 → **not found**; collar_diameter 33 → **not found**; collar_height 3 → **not found**; thread_pitch 1.5 → **not found**; corner_chamfer_angle 30 → **not found**; notch_count 6 → **not found**; notch_width 3 → **not found**; notch_depth 2.5 → **not found**; collar_chamfer 1 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 1.0, 0.0], covers 64.6% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 67.9% of the surface; this version needs 70%) / a partial build: 16 section extrude(s) along [0.0000, 1.0000, 0.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / slab 1 was left out: its section has no region to extrude / still off the STL: 35.13% of its surface (1715 mm²) is beyond the tolerance, in 78 region(s); the largest: a surface out of place over 1630.3 mm², up to 0.923 mm off, around (0.1, 5.1, -0.0); a surface out of place over 10.1 mm², up to 0.262 mm off, around (16.5, 11.3, 9.7); a surface out of place over 6.3 mm², up to 0.287 mm off, around (-17.0, 11.3, -9.0) / built by the routes (turned, extrusions, sides, sections): 42.67% of the STL's surface off both ways, against the designer tree's 100%

### net-cup

hydroponic net cup 60 tall: a tapered 1.6 mm wall from 44 to 60 mm across, a 66 mm rim flange, twelve 4 mm wall slots, six 3 mm radial floor slots, an 8 mm centre hole, the flange's foot filleted R1.5 and its edge chamfered.

- STL: 22278 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 20737 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.8002 mm (at [19.002, 8.0, 11.649]), rebuilt → original 2.0018 mm (at [23.414, 10.25, 0.0])
- Volume 15013.77 → 18278.04 mm³ (+21.7419%), area +11.0226%, bounding box within 0.0000 mm
- Faces: original 3 cone, 2 cylinder, 1 other, 76 plane; rebuilt 7 cone, 2 cylinder, 1 other, 28 plane
- Features: original 1 revolve, 1 fillet, 1 chamfer, 2 cut, 2 pattern, 1 hole; rebuilt Base, Cut 1, Cut 1 pattern, Fillet 1, Chamfer 1
- Dimensions: cup_height 60 → **not found**; bottom_diameter 44 → **not found**; top_diameter 60 → **not found**; wall_thickness 1.6 → **not found**; flange_diameter 66 → **not found**; flange_thickness 2 → **not found**; wall_slot_width 4 → **not found**; wall_slot_count 12 → cut_1_length; wall_slot_length 42 → **not found**; floor_slot_width 3 → cut_1_width; floor_slot_count 6 → **not found**; floor_slot_length 12 → cut_1_length; centre_hole_diameter 8 → **not found**; foot_fillet 1.5 → fillet_1_radius; edge_chamfer 0.6 → chamfer_1_distance
- Long dimensions: Base sketch length 10.094676674; Base sketch length 42.397643081; Base sketch length 8.075741364; Base sketch length 42.397641985
- Flex test: 4/4 ok
- Notes: 27 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL / the designer tree was kept: 11.61% of the STL's surface off both ways, against the routes' 11.61%

### sensor-lid

TS-60 sensor lid: a 64 mm head 26 tall closed on top, two flats 58 apart, an 18 mm side port boss with an 8 mm hole counterbored 12, a 24 mm top boss with a modelled M16x1.5 tapped hole, a round-ended mounting ear with a 5 mm hole, three L-grooves on the spigot, the head's top edge chamfered.

- STL: 34844 triangles
- Plugin:     extra        0.00 mm2, max 0.259 mm at [-16.888906, 40.0, 7.408571], box [-16.888906, 40.0, 7.408571]..[-16.888906, 40.0, 7.408571]
- Deviation: original → rebuilt 30.2671 mm (at [-51.0, 18.0, -0.0]), rebuilt → original 11.3416 mm (at [-27.28, 0.0, -27.284])
- Volume 31328.04 → 33903.83 mm³ (+8.2220%), area +25.7648%, bounding box within 23.7200 mm
- Faces: original 3 cone, 18 cylinder, 38 other, 31 plane; rebuilt 39 cylinder, 294 plane
- Features: original 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Hole1, Y trim 1, Y trim 3, Y trim 4, Y trim 6, Y trim 7
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → **not found**; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → extrude_4_height; lug_depth 1.5 → **not found**; lug_height 4 → **not found**; groove_angle 45 → **not found**; slot_width 16 → **not found**; head_diameter 64 → **not found**; head_height 26 → **not found**; top_thickness 3 → extrude_4_height; flat_distance 58 → **not found**; port_diameter 18 → **not found**; port_length 14 → **not found**; port_height 27 → **not found**; port_hole_diameter 8 → hole_1_diameter; port_counterbore_diameter 12 → hole_1_cb_diameter; port_counterbore_depth 3 → extrude_4_height; top_boss_diameter 24 → **not found**; top_boss_height 10 → **not found**; ear_width 14 → **not found**; ear_thickness 4 → **not found**; ear_hole_diameter 5 → **not found**; top_chamfer 1.5 → **not found**
- Long dimensions: Base sketch length 4.3125; Base sketch length 2.501883729; Base sketch length 1.49175; Base sketch length 0.185; Base sketch length 0.946141638; Base sketch length 0.375; Base sketch length 0.185; Base sketch length 0.946141638; and 79 more
- Flex test: 7/7 ok
- Notes: built from the Y side first, the part could not be made: a curve to draw has a point that is not a number / built from the X side first / side extrusion(s) from the Y side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 5.056 mm before, 4.659 mm after; volume +38.67% before, +39.51% after) / Y trim 2 was tried and left out: it would leave 3 bodies where there are 2 / Y trim 5 was tried and left out: SolidCraft refused it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::topology_intersector::p1::certified_vertex_gaps: imprinting on a face failed: a merged vertex needs tolerance 0.00003494371613921186 to cover its certified gaps, which reaches a vertex it does not bound; a tolerance below 0.000018620060577520134 fits) / 5 outline trim(s) from the Y side / openings from the Y side (pocket, hole (not made) (the face it starts on is not in the rebuild there, at [-0.37, 50.0, 0.23]), hole (not made) (the face it starts on is not in the rebuild there, at [0.07, 18.0, 0.0]), hole (not made) (the face it starts on is not in the rebuild there, at [-44.0, 18.0, 0.0]), hole (not made) (the face it starts on is not in the rebuild there, at [0.0, 14.0, 0.0])) were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 4.819 mm before, 28.336 mm after) / 284 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [25.8, 18.1, -28.876104], [-27.28, 18.1, -28.876104], [25.8, 27.6, -28.97618], [-27.28, 27.6, 28.981], [-27.28, 18.1, 28.881281], …) / the R18.75 round on 1 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow / the R16.5 round on 1 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow / the R27 round on 3 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at (-27.280, 2.650, 27.282): the blend would break through a wall into the hollow behind it / the R20 round on 2 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at (-27.280, 2.650, -22.680): the blend would break through a wall into the hollow behind it / still off the STL: 54.50% of its surface (13127 mm²) is beyond the tolerance, in 6 region(s); the largest: a surface out of place over 11797.7 mm², up to 30.254 mm off, around (-1.8, 17.8, 0.3); material the rebuild lacks over 1327.4 mm², up to 7.156 mm off, around (-0.3, 44.0, 0.2); material the STL doesn't have over 1.5 mm², up to 0.743 mm off, around (31.2, 39.2, -2.1) / built by the routes (turned, extrusions, sides, sections): 93.1% of the STL's surface off both ways, against the designer tree's 100%

### disc-hole-rings

disc 80 across and 5 thick, 4 mm holes in rings of 6, 10 and 16, and one more 4 mm hole between two rings.

- STL: 50812 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12552 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-39.994, 0.691, 0.0]), rebuilt → original 0.0096 mm (at [-32.632, -23.133, 1.536])
- Volume 23059.29 → 23059.29 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 34 cylinder, 2 plane; rebuilt 34 cylinder, 2 plane
- Features: original 1 extrude, 4 hole, 3 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Hole 2, Holes 3, Holes 3 pattern, Holes 4, Holes 4 pattern
- Dimensions: disc_diameter 80 → base_diameter; disc_thickness 5 → base_height; hole_diameter 4 → hole_1_diameter; ring_1_diameter 24 → **not found**; ring_2_diameter 44 → **not found**; ring_3_diameter 64 → **not found**
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### dish-hole-rings

turned dish 64 across and 16 high, 2 mm wall and 3 mm floor, 3 mm holes in rings of 10, 15 and 21 in its floor, a 6 mm hole in the middle.

- STL: 50232 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12751 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0100 mm (at [12.516, 0.0, -29.451]), rebuilt → original 0.0100 mm (at [18.302, 3.0, -23.771])
- Volume 13654.93 → 13654.93 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 49 cylinder, 3 plane; rebuilt 49 cylinder, 3 plane
- Features: original 1 revolve, 4 hole, 3 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Holes 2, Holes 2 pattern, Holes 3, Holes 3 pattern
- Dimensions: dish_diameter 64 → **not found**; dish_height 16 → base_height; wall_thickness 2 → base_length_2; floor_thickness 3 → base_height_2; hole_diameter 3 → base_height_2; centre_hole_diameter 6 → **not found**; ring_1_diameter 26 → **not found**; ring_2_diameter 37 → **not found**; ring_3_diameter 48 → **not found**
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

