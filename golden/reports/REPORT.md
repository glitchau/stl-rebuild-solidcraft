# Golden parts: rebuilt against the original

80 parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.01 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

## The set in numbers

| Measure | Value |
|---|---|
| Match | 75 of 80 |
| Tree similarity (mean Jaccard of feature kinds) | 0.727 |
| Trees the same mix of kinds | 34 of 80 |
| Named dimensions recovered (mean per part) | 45.1% |
| Sketches at 0 degrees of freedom | 113 of 113 (100.0%) |
| Flex test (+10% per parameter) passing | 231 of 238 (97.1%) |
| Slab fallback used | 0 |
| Share of STL vertices beyond tolerance (mean, plugin's check) | 0.297% |
| Share of STL surface beyond tolerance (mean; worst) | 0.043%; 1.417% |
| p95 deviation (mean, plugin's check) | 0.0243 mm |

Tree: the Jaccard index of feature kinds, original against rebuilt. Dof 0: sketches fully
constrained. Beyond: the share of the STL's vertices beyond tolerance in the plugin's check;
Area: the share of its surface beyond tolerance, over every residual region.

| Part | Golden | Plugin's verdict | Max deviation | Volume | Faces same | Features (original → rebuilt) | Dimensions recovered | Tree | Dof 0 | Flex | Beyond | Area | Time |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| mount-plate | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 fillet, 2 hole, 1 pattern → 1 extrude, 1 fillet, 2 hole, 1 rectangular pattern | 4/7 | 1.00 | 1/1 | 6/6 | 0.00% | 0.00% | 2.3 s |
| l-bracket | **match** | within tolerance | 0.0078 mm | +0.0000% | yes | 1 extrude, 1 fillet, 4 hole → 1 extrude, 1 fillet, 2 hole, 2 rectangular pattern | 4/7 | 0.50 | 1/1 | 6/6 | 0.00% | 0.00% | 3.4 s |
| flanged-bushing | **match** | within tolerance | 0.0096 mm | -0.0000% | yes | 1 revolve, 1 chamfer, 1 hole, 1 pattern → 1 revolve, 1 chamfer, 1 hole, 1 circular pattern | 2/7 | 1.00 | 1/1 | 2/2 | 0.00% | 0.00% | 4.6 s |
| v-pulley | **match** | within tolerance | 0.0097 mm | -0.0047% | yes | 1 revolve → 1 revolve | 0/6 | 1.00 | 1/1 | 0/0 | 0.00% | 0.00% | 4.2 s |
| stepped-shaft | **match** | within tolerance | 0.0099 mm | +0.0000% | yes | 1 revolve, 2 chamfer, 1 fillet → 1 revolve, 1 fillet, 1 chamfer | 2/8 | 0.75 | 1/1 | 2/2 | 0.00% | 0.00% | 5.1 s |
| pillow-block | **match** | within tolerance | 0.0097 mm | +0.0000% | yes | 1 extrude, 3 hole → 1 extrude, 2 hole, 1 rectangular pattern | 4/8 | 0.60 | 1/1 | 4/4 | 0.00% | 0.00% | 2.7 s |
| clamp-block | **match** | within tolerance | 0.0098 mm | +0.0000% | yes | 2 extrude, 2 hole, 1 chamfer → 1 extrude, 2 outline trim, 1 counterbored hole | 4/9 | 0.29 | 1/1 | 4/4 | 0.00% | 0.00% | 4.2 s |
| hex-standoff | **match** | within tolerance | 0.0095 mm | -0.0000% | yes | 1 extrude, 1 hole, 2 chamfer → 1 extrude, 1 hole, 1 edge chamfer | 3/4 | 0.75 | 1/1 | 3/3 | 0.00% | 0.00% | 1.9 s |
| slotted-link | **match** | within tolerance | 0.0083 mm | +0.0000% | yes | 2 extrude, 2 hole → 1 extrude, 1 hole, 1 rectangular pattern | 4/6 | 0.40 | 1/1 | 3/3 | 0.00% | 0.00% | 1.8 s |
| enclosure-lid | differs | outside tolerance | 1.0098 mm | +0.5022% | no | 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole → 2 extrude, 1 hole, 1 rectangular pattern, 3 side extrude, 6 outline trim | 2/7 | 0.25 | 2/2 | 5/5 | 6.86% | 0.80% | 9.8 s |
| u-channel | **match** | within tolerance | 0.0094 mm | -0.0000% | yes | 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern → 4 extrude, 1 hole, 1 rectangular pattern, 2 edge round | 8/9 | 0.67 | 4/4 | 7/9 | 0.00% | 0.00% | 5.7 s |
| ribbed-tray | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 4 extrude, 1 cut → 7 extrude | 2/6 | 0.50 | 7/7 | 7/7 | 0.00% | 0.00% | 1.7 s |
| rail-frame | **match** | within tolerance | 0.0098 mm | -0.0000% | yes | 3 extrude, 3 rail, 1 window → 3 extrude | 1/8 | 0.43 | 3/3 | 3/3 | 0.00% | 0.00% | 3.1 s |
| arch-rack | differs | outside tolerance | 1.2031 mm | +0.0740% | no | 3 extrude, 6 post, 3 rail → 5 extrude, 1 outline trim | 0/7 | 0.38 | 5/5 | 4/5 | 2.95% | 0.53% | 25.5 s |
| star-plate | **match** | within tolerance | 0.0080 mm | -0.0084% | yes | 1 extrude, 1 hole → 1 extrude, 1 hole | 2/4 | 1.00 | 1/1 | 2/2 | 0.00% | 0.00% | 1.4 s |
| keyhole-plate | **match** | within tolerance | 0.0088 mm | -0.0000% | yes | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 fillet | 3/6 | 0.67 | 1/1 | 2/2 | 0.00% | 0.00% | 1.5 s |
| countersunk-strip | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 countersunk hole, 1 pattern → 1 extrude, 1 countersunk hole, 1 rectangular pattern | 4/6 | 1.00 | 1/1 | 4/4 | 0.00% | 0.00% | 2.9 s |
| pocket-island | **match** | within tolerance | 0.0096 mm | +0.0000% | yes | 1 extrude, 1 pocket, 1 boss → 2 extrude | 1/5 | 0.67 | 2/2 | 2/2 | 0.00% | 0.00% | 1.5 s |
| stepped-block | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude → 1 extrude | 1/3 | 1.00 | 1/1 | 1/1 | 0.00% | 0.00% | 1.2 s |
| t-slot-block | **match** | within tolerance | 0.0088 mm | -0.0000% | yes | 1 extrude, 1 cut, 2 hole → 3 extrude, 1 hole, 1 rectangular pattern | 2/6 | 0.29 | 3/3 | 6/6 | 0.00% | 0.00% | 2.0 s |
| dovetail-slide | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 2 hole → 1 extrude, 1 hole, 1 rectangular pattern | 3/5 | 0.50 | 1/1 | 3/3 | 0.00% | 0.00% | 2.0 s |
| gusset-angle | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 2 extrude → 3 extrude | 2/4 | 0.67 | 3/3 | 3/3 | 0.00% | 0.00% | 1.3 s |
| cross-plate | **match** | within tolerance | 0.0000 mm | -0.0000% | yes | 1 extrude, 1 fillet, 1 hole, 1 pattern → 1 extrude, 1 fillet, 1 hole, 1 circular pattern | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 2.0 s |
| washer | **match** | within tolerance | 0.0092 mm | +0.0000% | yes | 1 revolve, 1 chamfer → 1 revolve, 1 chamfer | 1/4 | 1.00 | 1/1 | 1/1 | 0.00% | 0.00% | 2.5 s |
| flatted-spacer | **match** | within tolerance | 0.0090 mm | +0.0000% | yes | 1 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 2/4 | 0.50 | 1/1 | 2/2 | 0.00% | 0.00% | 1.9 s |
| domed-knob | **match** | within tolerance | 0.0098 mm | -0.0073% | yes | 1 revolve, 1 hole → 1 revolve | 0/5 | 0.50 | 1/1 | 0/0 | 0.00% | 0.00% | 4.3 s |
| keyed-pulley | differs | outside tolerance | 0.3601 mm | +0.0040% | no | 1 revolve, 1 cut → 1 revolve, 1 outline trim | 0/6 | 1.00 | 1/1 | 0/0 | 1.24% | 0.00% | 3.2 s |
| keyed-shaft | **match** | within tolerance | 0.0099 mm | +0.0000% | yes | 1 extrude, 1 pocket, 2 chamfer → 1 revolve, 1 chamfer, 1 pocket | 2/6 | 0.40 | 1/1 | 2/2 | 0.00% | 0.00% | 3.6 s |
| hex-bolt-blank | **match** | within tolerance | 0.0096 mm | +0.0002% | yes | 2 extrude, 1 chamfer → 2 extrude, 1 edge chamfer | 3/5 | 1.00 | 2/2 | 3/3 | 0.00% | 0.00% | 1.8 s |
| flanged-pipe | **match** | within tolerance | 0.0099 mm | -0.0000% | yes | 3 extrude, 3 hole, 2 pattern → 3 extrude, 2 hole, 1 circular pattern | 3/6 | 0.75 | 3/3 | 5/5 | 0.00% | 0.00% | 3.5 s |
| funnel | **match** | within tolerance | 0.0100 mm | -0.0000% | yes | 1 revolve → 1 revolve | 0/5 | 1.00 | 1/1 | 0/0 | 0.00% | 0.00% | 52.1 s |
| round-end-pin | **match** | within tolerance | 0.0095 mm | -0.0000% | yes | 1 revolve → 1 revolve | 0/4 | 1.00 | 1/1 | 0/0 | 0.00% | 0.00% | 3.0 s |
| open-box | **match** | within tolerance | 0.0088 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 shell → 1 extrude, 2 fillet, 1 pocket | 2/5 | 0.40 | 1/1 | 4/4 | 0.00% | 0.00% | 2.2 s |
| drafted-boss | differs | outside tolerance | 2.9615 mm | -3.0042% | no | 2 extrude, 1 hole → 11 extrude | 0/6 | 0.17 | 0/0 | 0/0 | 9.76% | 1.42% | 2.3 s |
| chamfered-cube | **match** | within tolerance | 0.0000 mm | -0.0000% | yes | 1 extrude, 1 chamfer → 1 extrude, 1 edge chamfer | 2/2 | 1.00 | 1/1 | 2/2 | 0.00% | 0.00% | 1.4 s |
| filleted-cube | **match** | within tolerance | 0.0099 mm | +0.0000% | yes | 1 extrude, 1 fillet → 1 extrude, 1 edge round | 2/2 | 1.00 | 1/1 | 2/2 | 0.00% | 0.00% | 2.8 s |
| hinge-leaf | **match** | within tolerance | 0.0099 mm | -0.0000% | yes | 2 extrude, 1 cut, 1 hole → 3 extrude, 1 hole | 3/6 | 0.60 | 3/3 | 4/4 | 0.00% | 0.00% | 2.5 s |
| bearing-housing | **match** | within tolerance | 0.0099 mm | -0.0000% | yes | 2 extrude, 3 hole → 1 extrude, 2 hole, 1 rectangular pattern | 4/7 | 0.50 | 1/1 | 4/4 | 0.00% | 0.00% | 2.7 s |
| lattice-plate | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 pocket, 1 pattern → 1 extrude | 1/4 | 0.33 | 1/1 | 1/1 | 0.00% | 0.00% | 1.3 s |
| slotted-disc | **match** | within tolerance | 0.0097 mm | -0.0013% | no | 1 extrude, 1 cut, 1 pattern, 1 hole → 1 extrude, 1 hole | 2/5 | 0.50 | 1/1 | 2/2 | 0.00% | 0.00% | 2.2 s |
| cable-clip | **match** | within tolerance | 0.0097 mm | -0.0000% | yes | 2 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 4/7 | 0.40 | 1/1 | 2/2 | 0.00% | 0.00% | 2.3 s |
| corner-bracket | **match** | within tolerance | 0.0056 mm | +0.0000% | yes | 3 extrude, 3 hole → 2 extrude, 3 hole | 2/3 | 0.83 | 2/2 | 5/5 | 0.00% | 0.00% | 3.0 s |
| cross-drilled | **match** | within tolerance | 0.0095 mm | +0.0000% | yes | 1 extrude, 2 hole → 1 extrude, 2 hole | 2/3 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 4.2 s |
| wedge | **match** | within tolerance | 0.0078 mm | +0.0000% | yes | 1 extrude, 1 hole → 1 extrude, 1 hole | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 1.6 s |
| rect-tube | **match** | within tolerance | 0.0088 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 shell → 1 extrude, 2 fillet | 2/5 | 0.50 | 1/1 | 3/3 | 0.00% | 0.00% | 2.7 s |
| grooved-standoff | **match** | within tolerance | 0.0099 mm | +0.0000% | yes | 1 revolve, 2 chamfer, 2 hole → 1 revolve, 1 chamfer | 1/6 | 0.40 | 1/1 | 1/1 | 0.00% | 0.00% | 4.4 s |
| u-handle | **match** | within tolerance | 0.0095 mm | +0.0000% | yes | 1 extrude, 1 fillet, 2 hole → 3 extrude, 1 hole, 1 rectangular pattern, 1 edge round | 3/6 | 0.43 | 3/3 | 6/6 | 0.00% | 0.00% | 2.0 s |
| snap-hook | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude → 1 extrude | 1/5 | 1.00 | 1/1 | 1/1 | 0.00% | 0.00% | 1.1 s |
| heat-sink | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 2 extrude, 1 pattern → 1 extrude | 1/6 | 0.33 | 1/1 | 1/1 | 0.00% | 0.00% | 1.4 s |
| sloped-block | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 chamfer, 1 pocket → 3 extrude | 0/5 | 0.20 | 3/3 | 3/3 | 0.00% | 0.00% | 1.3 s |
| round-top-plate | **match** | within tolerance | 0.0099 mm | -0.0001% | no | 1 extrude, 2 fillet → 1 extrude, 1 fillet, 1 edge round | 3/5 | 1.00 | 1/1 | 2/3 | 0.00% | 0.00% | 3.2 s |
| chamfer-top-block | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 chamfer → 1 extrude, 1 edge chamfer | 2/4 | 1.00 | 1/1 | 2/2 | 0.00% | 0.00% | 1.2 s |
| filleted-boss | **match** | within tolerance | 0.0094 mm | +0.0000% | yes | 2 extrude, 2 fillet → 2 extrude, 2 edge round | 4/6 | 1.00 | 2/2 | 4/4 | 0.00% | 0.00% | 1.9 s |
| chamfered-holes | **match** | within tolerance | 0.0096 mm | -0.0000% | yes | 1 extrude, 1 hole, 1 pattern, 1 chamfer → 1 extrude, 1 countersunk hole, 1 rectangular pattern | 3/5 | 0.75 | 1/1 | 5/5 | 0.00% | 0.00% | 4.0 s |
| two-distance-chamfer | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 chamfer → 1 extrude | 1/5 | 0.50 | 1/1 | 1/1 | 0.00% | 0.00% | 1.2 s |
| filleted-pocket | **match** | within tolerance | 0.0000 mm | -0.0000% | yes | 1 extrude, 1 pocket, 2 fillet → 1 extrude, 1 pocket, 1 fillet, 1 edge round | 4/6 | 1.00 | 1/1 | 4/4 | 0.00% | 0.00% | 2.2 s |
| round-and-chamfer | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet | 2/5 | 0.67 | 1/1 | 2/2 | 0.00% | 0.00% | 1.4 s |
| bent-bracket | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 4/5 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 1.7 s |
| rounded-slot | **match** | within tolerance | 0.0091 mm | -0.0000% | no | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 edge round | 2/6 | 0.67 | 1/1 | 1/2 | 0.00% | 0.00% | 2.6 s |
| round-puck | **match** | within tolerance | 0.0098 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 edge round, 1 edge chamfer | 3/4 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 2.0 s |
| block-round-then-chamfer | **match** | within tolerance | 0.0006 mm | -0.0000% | yes | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 edge chamfer | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 1.9 s |
| block-chamfer-then-round | **match** | within tolerance | 0.0097 mm | +0.0000% | yes | 1 extrude, 1 chamfer, 1 fillet → 1 extrude, 1 fillet, 1 edge chamfer | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 1.8 s |
| block-all-round | **match** | within tolerance | 0.0095 mm | +0.0000% | yes | 1 extrude, 1 fillet → 1 extrude, 1 edge round | 2/4 | 1.00 | 1/1 | 2/2 | 0.00% | 0.00% | 2.8 s |
| block-all-chamfer | **match** | within tolerance | 0.0000 mm | -0.0000% | yes | 1 extrude, 1 chamfer → 1 extrude, 1 edge chamfer | 2/4 | 1.00 | 1/1 | 2/2 | 0.00% | 0.00% | 1.4 s |
| block-three-blends | **match** | within tolerance | 0.0008 mm | +0.0000% | yes | 1 extrude, 2 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 edge round, 1 edge chamfer | 4/6 | 1.00 | 1/1 | 4/4 | 0.00% | 0.00% | 2.7 s |
| block-setback-corners | **match** | within tolerance | 0.0094 mm | +0.0000% | yes | 1 extrude, 1 fillet → 1 extrude, 1 edge round | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 59.9 s |
| block-variable-round | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 fillet → 1 extrude, 1 variable edge round | 3/5 | 0.33 | 1/1 | 3/3 | 0.00% | 0.00% | 1.8 s |
| pocket-floor-and-rim | **match** | within tolerance | 0.0096 mm | +0.0000% | no | 1 extrude, 1 pocket, 2 fillet, 1 chamfer → 1 extrude, 1 pocket, 1 fillet, 1 edge round, 1 edge chamfer | 5/9 | 1.00 | 1/1 | 3/5 | 0.00% | 0.00% | 5.1 s |
| boss-fillet-chamfer | **match** | within tolerance | 0.0093 mm | -0.0000% | yes | 2 extrude, 1 fillet, 1 chamfer → 2 extrude, 1 edge round, 1 edge chamfer | 4/6 | 1.00 | 2/2 | 4/4 | 0.00% | 0.00% | 1.8 s |
| turned-pin-blends | **match** | within tolerance | 0.0097 mm | +0.0000% | yes | 1 revolve, 2 chamfer, 2 fillet → 1 revolve, 2 fillet, 1 chamfer | 4/9 | 0.80 | 1/1 | 3/3 | 0.00% | 0.00% | 6.6 s |
| l-bracket-blends | **match** | within tolerance | 0.0096 mm | -0.0000% | yes | 2 extrude, 2 fillet, 2 hole, 1 chamfer → 1 extrude, 2 fillet, 1 countersunk hole, 1 rectangular pattern | 5/8 | 0.50 | 1/1 | 6/6 | 0.00% | 0.00% | 3.4 s |
| slot-round-and-chamfer | **match** | within tolerance | 0.0097 mm | +0.0000% | no | 1 extrude, 1 cut, 1 fillet, 1 chamfer → 1 extrude, 1 edge round, 1 edge chamfer | 4/7 | 0.75 | 1/1 | 3/3 | 0.00% | 0.00% | 2.0 s |
| star-plate-blends | **match** | within tolerance | 0.0068 mm | -0.0060% | yes | 1 extrude, 2 fillet → 1 extrude, 1 fillet, 1 edge round | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 3.4 s |
| angle-chamfer | **match** | within tolerance | 0.0005 mm | -0.0002% | yes | 1 extrude, 1 chamfer → 1 extrude | 1/5 | 0.50 | 1/1 | 1/1 | 0.00% | 0.00% | 1.2 s |
| hex-cone-chamfer | differs | outside tolerance | 0.7760 mm | +0.1847% | no | 1 extrude, 1 revolve → 1 extrude | 1/3 | 0.50 | 1/1 | 1/1 | 2.94% | 0.70% | 1.7 s |
| ridge-round | **match** | within tolerance | 0.0028 mm | +0.0095% | yes | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/5 | 1.00 | 1/1 | 2/2 | 0.00% | 0.00% | 1.3 s |
| t-slot-inside-rounds | **match** | within tolerance | 0.0059 mm | +0.0000% | yes | 1 extrude, 2 cut, 1 fillet → 1 extrude, 1 fillet | 2/6 | 0.50 | 1/1 | 2/2 | 0.00% | 0.00% | 1.7 s |
| patterned-filleted-bosses | **match** | within tolerance | 0.0094 mm | +0.0000% | yes | 2 extrude, 1 fillet, 1 pattern → 2 extrude, 1 edge round | 3/8 | 0.75 | 2/2 | 3/3 | 0.00% | 0.00% | 2.2 s |
| alternating-top-edges | **match** | within tolerance | 0.0080 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 edge round, 1 edge chamfer | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 0.00% | 1.7 s |
| cover-block | **match** | within tolerance | 0.0097 mm | +0.0000% | yes | 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer → 1 extrude, 1 fillet, 1 countersunk hole, 1 rectangular pattern, 1 edge round, 1 edge chamfer | 6/9 | 0.86 | 1/1 | 8/8 | 0.00% | 0.00% | 8.9 s |

## Each part

### mount-plate

plate with rounded corners, 2x2 bolt-hole pattern and a centre bore.

- STL: 10190 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12357 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [79.651, 50.577, 1.92]), rebuilt → original 0.0000 mm (at [79.651, 50.577, 1.92])
- Volume 29363.59 → 29363.59 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 6 plane; rebuilt 9 cylinder, 6 plane
- Features: original 1 extrude, 1 fillet, 2 hole, 1 pattern; rebuilt Base, Fillet 1, Hole1, RectangularPattern1, Hole2
- Dimensions: plate_length 90 → **not found**; plate_width 60 → **not found**; plate_thickness 6 → base_height; corner_radius 6 → base_height; bolt_hole_diameter 5.5 → hole_1_diameter; bolt_inset 8 → **not found**; bore_diameter 22 → hole_2_diameter
- Flex test: 6/6 ok

### l-bracket

L bracket with an inside bend fillet and two holes in each leg.

- STL: 11978 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8588 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0053 mm (at [10.31, 4.797, 27.27]), rebuilt → original 0.0078 mm (at [9.714, 4.444, 27.265])
- Volume 17567.93 → 17567.93 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cylinder, 8 plane; rebuilt 5 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 4 hole; rebuilt Base, Fillet 1, Hole1, RectangularPattern1, Hole2, RectangularPattern2
- Dimensions: bracket_width 40 → base_height; base_length 50 → **not found**; upright_height 45 → **not found**; bracket_thickness 5 → **not found**; bend_radius 4 → fillet_1_radius; base_hole_diameter 6.5 → hole_1_diameter; upright_hole_diameter 5.5 → hole_1_diameter_2
- Flex test: 6/6 ok
- Notes: built from the X side first / 2 feature(s) from the Z side / 2 feature(s) from the Y side

### flanged-bushing

turned bushing with a flange, chamfered bore and four flange holes.

- STL: 22474 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6162 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [4.168, 21.567, -5.624]), rebuilt → original 0.0096 mm (at [-0.796, 3.787, 19.105])
- Volume 12460.87 → 12460.87 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 7 cylinder, 3 plane; rebuilt 1 cone, 7 cylinder, 3 plane
- Features: original 1 revolve, 1 chamfer, 1 hole, 1 pattern; rebuilt Revolve, Chamfer 1, Hole1, CircularPattern1
- Dimensions: flange_diameter 44 → **not found**; flange_thickness 5 → **not found**; body_diameter 24 → **not found**; body_length 20 → **not found**; bore_diameter 14 → **not found**; flange_hole_diameter 4.5 → hole_1_diameter; bore_chamfer 1 → chamfer_1_distance
- Flex test: 2/2 ok
- Notes: (1.00, 0.00, -0.07) trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 454.356 mm2 at [4.5001566042980635e-6,9.623606483831985]; 110.459 mm2 at [9.234779308000386,14.999999999934072]; 110.399 mm2 at [-9.233264546999497,15.0]) / side extrusion(s) from the (1.00, 0.00, 0.02) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.002 mm before, 0.049 mm after; volume +0.01% before, +0.02% after) / (1.00, 0.00, 0.02) trim 1 was left out: none of its sketch's 4 region(s) is one to cut (largest: 65.231 mm2 at [8.344598256499998,2.499999999999999]; 62.426 mm2 at [-8.6332140701345,2.5]; 21.061 mm2 at [-0.2845670145000003,2.4999999999999996]) / (1.00, 0.00, 0.02) trim 2 was left out: none of its sketch's 13 region(s) is one to cut (largest: 590.608 mm2 at [0.00015750951516087776,10.522822036395526]; 46.016 mm2 at [-10.81899448725,14.998061147999495]; 45.917 mm2 at [10.81632509450001,15.000000000000004]) / (1.00, 0.00, 0.02) trim 3 was left out: none of its sketch's 5 region(s) is one to cut (largest: 547.221 mm2 at [4.642858398852505e-6,10.352944536522685]; 37.459 mm2 at [9.531066986999996,14.999999999999996]; 37.382 mm2 at [-9.529130028000008,15.000000000000002])

### v-pulley

turned V pulley with a 40 degree groove, a hub on one side and a bore.

- STL: 18274 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8200 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [11.803, 7.0, 12.234]), rebuilt → original 0.0097 mm (at [12.234, 7.001, 11.803])
- Volume 21219.29 → 21218.30 mm³ (-0.0047%), area +0.0015%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 3 plane; rebuilt 2 cone, 5 cylinder, 3 plane
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: pulley_diameter 50 → **not found**; rim_width 14 → **not found**; hub_diameter 20 → **not found**; hub_length 8 → **not found**; bore_diameter 8 → **not found**; groove_depth 8 → **not found**
- Notes: (0.73, 0.00, -0.69) addition 1 was left out: none of its sketch's 7 region(s) is one to add (largest: 685.549 mm2 at [-0.0013112096308926658,9.02218180728009]; 0.103 mm2 at [7.878645944000806,18.000000000004793]; 0.082 mm2 at [19.542401620132313,3.633029945752856]) / (0.73, 0.00, -0.69) addition 2 was left out: none of its sketch's 7 region(s) is one to add (largest: 629.149 mm2 at [-0.0010489207266242931,8.601105930512405]; 0.152 mm2 at [-18.81745839059407,3.612138784384551]; 0.150 mm2 at [19.103273325984297,10.48388536973428]) / (0.73, 0.00, -0.69) trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 685.975 mm2 at [-0.00011048464441064642,9.02275282706093]; 15.607 mm2 at [-8.860464724000002,18.00000000000087]; 15.502 mm2 at [8.8539375515,18.000000000000867]) / (0.73, 0.00, -0.69) trim 2 was left out: none of its sketch's 7 region(s) is one to cut (largest: 629.149 mm2 at [-0.0010488240470200156,8.601105930398615]; 0.152 mm2 at [-18.81745829971461,3.61213878239224]; 0.150 mm2 at [19.103273414009895,10.483885366881664]) / (0.85, 0.00, -0.53) addition 1 was left out: none of its sketch's 6 region(s) is one to add (largest: 685.558 mm2 at [-0.001490538887020416,9.022100567914094]; 0.087 mm2 at [7.879558732000741,18.00000000000577]; 0.083 mm2 at [19.53875232595913,3.6342220117750137]) / (0.85, 0.00, -0.53) addition 2 was left out: none of its sketch's 7 region(s) is one to add (largest: 675.545 mm2 at [0.0013205148341250933,8.957124740118113]; 0.101 mm2 at [-19.458518302430218,3.610572237078688]; 0.080 mm2 at [19.661274693204227,10.45979863332808]) / (0.85, 0.00, -0.53) addition 3 was left out: none of its sketch's 13 region(s) is one to add (largest: 116.768 mm2 at [-0.0007422359183434433,1.819882039356593]; 116.730 mm2 at [0.0010866042173481912,12.180595778426982]; 0.247 mm2 at [9.953670292991175,10.591546801532893]) / (0.85, 0.00, -0.53) trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 685.972 mm2 at [-0.00014039286726273624,9.022784959576631]; 15.592 mm2 at [-8.8594839125,18.00000000000031]; 15.501 mm2 at [8.853826045999998,18.00000000000031]) / (0.85, 0.00, -0.53) trim 2 was left out: none of its sketch's 7 region(s) is one to cut (largest: 675.545 mm2 at [0.0013205148341250933,8.957124740118113]; 0.101 mm2 at [-19.458518302430218,3.610572237078688]; 0.080 mm2 at [19.661274693204227,10.45979863332808]) / (0.85, 0.00, -0.53) trim 3 was left out: none of its sketch's 13 region(s) is one to cut (largest: 116.768 mm2 at [-0.000741705602290965,1.8198820394097253]; 116.730 mm2 at [0.0010871346746471173,12.180595778387664]; 0.247 mm2 at [9.953670823500628,10.591546801675584])

### stepped-shaft

turned shaft with three diameters, chamfered ends and a shoulder fillet.

- STL: 19190 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5371 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [4.933, 35.054, -6.298]), rebuilt → original 0.0099 mm (at [-6.298, 66.446, 4.933])
- Volume 20271.80 → 20271.80 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 1 other, 4 plane; rebuilt 2 cone, 3 cylinder, 1 other, 4 plane
- Features: original 1 revolve, 2 chamfer, 1 fillet; rebuilt Revolve, Fillet 1, Chamfer 1
- Dimensions: d1 20 → **not found**; l1 30 → **not found**; d2 16 → **not found**; l2 40 → **not found**; d3 12 → **not found**; l3 25 → **not found**; end_chamfer 1 → chamfer_1_distance; shoulder_radius 1.5 → fillet_1_radius
- Flex test: 2/2 ok
- Notes: (0.51, 0.00, 0.86) addition 1 was left out: none of its sketch's 10 region(s) is one to add (largest: 1525.852 mm2 at [0.0015297483872034395,42.607861836651104]; 0.378 mm2 at [9.94122919246245,15.366320651674837]; 0.360 mm2 at [-9.940451599336487,15.325234163747629]) / side extrusion(s) from the (0.51, 0.00, 0.86) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.005 mm before, 0.006 mm after; volume +0.14% before, +0.14% after) / (0.51, 0.00, 0.86) trim 1 was left out: none of its sketch's 10 region(s) is one to cut (largest: 1525.852 mm2 at [0.001529965010980522,42.60786183712383]; 0.378 mm2 at [9.941229409037366,15.36632065771906]; 0.360 mm2 at [-9.940451382681598,15.32523415916884]) / (0.51, 0.00, 0.86) trim 2 was tried in a copy and left out: it changes nothing / (0.98, 0.00, 0.20) addition 1 was left out: none of its sketch's 15 region(s) is one to add (largest: 326.041 mm2 at [-0.0016102971537376868,15.194900820331265]; 0.170 mm2 at [-2.475271561198519,-0.041890951910595595]; 0.046 mm2 at [4.446087902764095,0.5291659589703481]) / (0.98, 0.00, 0.20) addition 2 was left out: none of its sketch's 8 region(s) is one to add (largest: 1526.617 mm2 at [-0.0006629373038467444,42.600125725237824]; 0.010 mm2 at [9.272552338940606,0.3291686655756686]; 0.008 mm2 at [-8.447977728807157,30.50367146727421]) / (0.98, 0.00, 0.20) addition 3 was tried in a copy and left out: it would not rebuild cleanly ([{"error":"SMLib boolean: operation: solidcore: SmApiBoolean: boolean::merge::p2::make_faceuse: stage_failed: merging the other operand into the primary failed: the vertex related to the other edge use's vertex is not an end of the primary edge, though that edge was made or related between the vertices related to the other edge's ends","feature":14,"name":"(0.98, 0.00, 0.20) addition 3"}]) / (0.98, 0.00, 0.20) trim 1 was tried in a copy and left out: it changes nothing / (0.98, 0.00, 0.20) trim 2 was left out: none of its sketch's 8 region(s) is one to cut (largest: 1526.617 mm2 at [-0.0006629373038467444,42.600125725237824]; 0.010 mm2 at [9.272552338940606,0.3291686655756686]; 0.008 mm2 at [-8.447977728807157,30.50367146727421]) / (0.98, 0.00, 0.20) trim 3 was left out: none of its sketch's 4 region(s) is one to cut (largest: 475.120 mm2 at [0.02663059037440624,40.088959846290386]; 305.319 mm2 at [0.0004087484562537285,15.170763319485236]; 0.012 mm2 at [-2.2800465726333816,-0.007468121332537291])

### pillow-block

base with two bolt holes and a round-topped tower with a horizontal bore.

- STL: 14146 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12423 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [7.438, 23.85, 30.945]), rebuilt → original 0.0097 mm (at [35.25, 14.987, 8.981])
- Volume 51541.38 → 51541.38 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 1 extrude, 3 hole; rebuilt Base, Hole1, Hole2, RectangularPattern1
- Dimensions: base_length 80 → **not found**; base_depth 30 → base_height; base_height 10 → **not found**; tower_width 36 → **not found**; bore_height 28 → **not found**; bore_diameter 16 → hole_1_diameter; bolt_hole_diameter 8.5 → hole_1_diameter_2; bolt_spacing 62 → hole_1_spacing_1
- Flex test: 4/4 ok
- Notes: built from the Y side first / 2 feature(s) from the Z side

### clamp-block

block with a shaft bore, a slot that splits it and a counterbored clamp screw across the slot.

- STL: 22246 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11718 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [36.267, 17.606, 32.877]), rebuilt → original 0.0098 mm (at [30.111, 14.695, 34.733])
- Volume 54303.10 → 54303.10 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 2 extrude, 2 hole, 1 chamfer; rebuilt Base, X trim 1, X trim 2, Hole1
- Dimensions: block_length 50 → **not found**; block_depth 30 → base_height; block_height 40 → **not found**; bore_diameter 12 → **not found**; slot_width 2 → **not found**; screw_diameter 5.5 → hole_1_diameter; counterbore_diameter 10 → hole_1_cb_diameter; counterbore_depth 5 → hole_1_cb_depth; edge_chamfer 1 → **not found**
- Flex test: 4/4 ok
- Notes: built from the Y side first / X addition 1 was left out: none of its sketch's 3 region(s) is one to add (largest: 1199.000 mm2 at [15.0,19.983597442313037]; 0.500 mm2 at [29.666666666666668,39.666666666666664]; 0.500 mm2 at [0.3333333333333333,39.666666666666664]) / X addition 2 was left out: none of its sketch's 3 region(s) is one to add (largest: 1199.000 mm2 at [15.0,19.983597442313037]; 0.500 mm2 at [29.666666666666668,39.666666666666664]; 0.500 mm2 at [0.3333333333333333,39.666666666666664]) / 2 outline trim(s) from the X side / 1 feature(s) from the X side

### hex-standoff

hexagonal standoff, 10 mm across flats, with a through hole and chamfered ends.

- STL: 12792 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1098 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [-1.406, -1.56, 19.592]), rebuilt → original 0.0095 mm (at [-2.07, 0.353, 14.253])
- Volume 1453.47 → 1453.47 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 10 plane; rebuilt 1 cylinder, 10 plane
- Features: original 1 extrude, 1 hole, 2 chamfer; rebuilt Base, Hole1, Blend chamfer 1
- Dimensions: across_flats 10 → **not found**; standoff_length 20 → base_height; hole_diameter 4.2 → hole_1_diameter; end_chamfer 0.5 → blend_chamfer_1_distance
- Flex test: 3/3 ok

### slotted-link

rounded-end link bar with a hole at each end and an adjustment slot.

- STL: 6462 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5322 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0069 mm (at [22.148, 0.931, 5.351]), rebuilt → original 0.0083 mm (at [57.866, 0.886, 5.472])
- Volume 9632.12 → 9632.12 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 6 plane; rebuilt 6 cylinder, 6 plane
- Features: original 2 extrude, 2 hole; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: link_centres 80 → hole_1_spacing_1; link_width 20 → **not found**; link_thickness 6 → base_height; end_hole_diameter 8 → hole_1_diameter; slot_width 6 → base_height; slot_length 30 → **not found**
- Flex test: 3/3 ok

### enclosure-lid

shelled lid, 2 mm walls, filleted top edges, two screw bosses inside.

- STL: 19010 triangles
- Plugin:     mixed        1.47 mm2, max 0.116 mm at [0.392157, 0.115803, 12.825475], box [0.0, 0.050084, 12.545889]..[2.091503, 0.290347, 13.287547]
- Deviation: original → rebuilt 0.6958 mm (at [17.712, 1.085, 14.304]), rebuilt → original 1.0098 mm (at [79.75, 0.35, 15.0])
- Volume 15316.22 → 15393.13 mm³ (+0.5022%), area +0.8635%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 15 plane; rebuilt 13 cylinder, 39 plane
- Features: original 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole; rebuilt Base, Extrude 2, Hole1, RectangularPattern1, X addition 2, X addition 3, X addition 4, X trim 1, X trim 3, X trim 4, X trim 5, X trim 6, X trim 7
- Dimensions: lid_length 80 → **not found**; lid_width 50 → **not found**; lid_height 15 → **not found**; wall_thickness 2 → base_height; top_radius 3 → **not found**; boss_diameter 7 → **not found**; boss_hole_diameter 2.5 → hole_1_diameter
- Flex test: 5/5 ok
- Notes: built from the Z side first / X addition 1 was left out: none of its sketch's 4 region(s) is one to add (largest: 748.034 mm2 at [25.064180860300812,7.482093650106219]; 1.213 mm2 at [0.9733063333363446,14.555690895327436]; 0.056 mm2 at [0.05125670654424344,12.748912209502407]) / X addition 5 was left out: none of its sketch's 4 region(s) is one to add (largest: 748.025 mm2 at [25.0641901076719,7.482005227473573]; 1.214 mm2 at [0.973365491210526,14.555466603896411]; 0.057 mm2 at [0.051297296996808184,12.748805159453838]) / 3 side extrusion(s) from the X side / X trim 2 was tried in a copy and left out: it would not rebuild cleanly ([{"error":"SMLib boolean: operation: solidcore: SmApiBoolean: boolean::api_brep::boolean: stage_failed: classifying the operands into the result failed: the result of two solids keeps faces that bound no material: every region of it is void, so its volume is 0 though faces are left","feature":22,"name":"X trim 2"}]) / 6 outline trim(s) from the X side / the R1 round left sharp on 4 edge(s) (first at [5.3775, 2.000058, 13.0]): SolidCraft refused it / 19 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [40.0, 0.35, 13.0], [40.0, 0.0, 13.0], [2.0, 2.000029, 13.0], [8.755, 2.00003, 13.0], [78.0, 2.000029, 13.0], …) / the R1.15 round on 1 edge(s) could not be made: SMLib fillet: operation: the blend failed (status 1001): failed: a step of the fillet executive failed (the error info says which): Fillet Corner Error: Vertex Computation Failure / the R1 round on 4 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow / still off the STL: 0.80% of its surface (126 mm²) is beyond the tolerance, in 4 region(s); the largest: material the STL doesn't have over 113.2 mm², up to 0.693 mm off, around (40.1, 1.3, 14.4); material the STL doesn't have over 9.0 mm², up to 0.693 mm off, around (4.5, 1.4, 14.4); a surface out of place over 1.8 mm², up to 0.123 mm off, around (78.8, 0.2, 12.9)

### u-channel

U channel with rounded wall tops, a long slot through both walls and four base holes.

- STL: 19686 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 37838 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0085 mm (at [-39.142, 101.577, 15.448]), rebuilt → original 0.0094 mm (at [36.889, 17.879, 15.879])
- Volume 68460.97 → 68460.97 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 14 plane; rebuilt 12 cylinder, 14 plane
- Features: original 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Hole1, RectangularPattern1, Blend round 1, Round 1
- Dimensions: channel_width 80 → hole_1_spacing_2; channel_length 120 → **not found**; base_thickness 4 → base_height; wall_thickness 4 → base_height; wall_height 40 → hole_1_spacing_1; top_radius 1.5 → blend_round_1_radius; slot_width 6 → extrude_3_height; slot_length 80 → hole_1_spacing_2; base_hole_diameter 4 → base_height
- Flex test: 7/9 ok (failed: extrude_2_height +10%, round_1_radius +10%)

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

### arch-rack

U channel with three arches of round bars (posts and a top rail) standing on its walls.

- STL: 79466 triangles
- Plugin:     extra        6.30 mm2, max 0.809 mm at [-39.19117, 17.950911, 58.628181], box [-39.91745, 17.116964, 57.713634]..[-37.829521, 19.301077, 59.834785]
- Deviation: original → rebuilt 0.8444 mm (at [-39.149, 52.091, 59.061]), rebuilt → original 1.2031 mm (at [-40.0, 47.061, 58.111])
- Volume 64046.74 → 64094.13 mm³ (+0.0740%), area +0.3801%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 28 plane; rebuilt 25 cylinder, 106 plane
- Features: original 3 extrude, 6 post, 3 rail; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Extrude 5, Z trim 1
- Dimensions: channel_width 80 → **not found**; channel_length 100 → **not found**; base_thickness 4 → **not found**; wall_thickness 6 → **not found**; wall_height 20 → **not found**; bar_diameter 6 → **not found**; arch_height 60 → **not found**
- Flex test: 4/5 ok (failed: extrude_2_height +10%)
- Notes: built from the X side first / Z addition 1 was left out: none of its sketch's 42 region(s) is one to add (largest: 28.204 mm2 at [-36.99970076687626,79.99957372740414]; 28.204 mm2 at [-36.99970062227892,19.999573710204327]; 28.204 mm2 at [-36.99970038457488,49.999573577039]) / Z addition 2 was left out: none of its sketch's 21 region(s) is one to add (largest: 434.358 mm2 at [-0.0002839801843317668,49.99942387469312]; 434.358 mm2 at [-0.000284217577944211,19.999424388336696]; 434.358 mm2 at [-0.00028398036396901387,79.99942401097769]) / Z trim 2 was left out: none of its sketch's 21 region(s) is one to cut (largest: 434.358 mm2 at [-0.0002839801843317668,49.99942387469312]; 434.358 mm2 at [-0.000284217577944211,19.999424388336696]; 434.358 mm2 at [-0.00028398036396901387,79.99942401097769]) / 1 outline trim(s) from the Z side / 72 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [-34.0, 77.030502, 58.527288], [-34.0, 47.030502, 58.527288], [-34.0, 17.030502, 58.527288], [34.0, 22.965387, 58.51344], [34.0, 52.965387, 58.51344], …) / the R3 round on 12 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow, at the edge at (40.000, 17.060, 58.741): one blend runs inside the band another takes off a face they share; the largest radius that fits is 2.935 mm / still off the STL: 0.53% of its surface (172 mm²) is beyond the tolerance, in 197 region(s); the largest: material the STL doesn't have over 6.7 mm², up to 0.825 mm off, around (39.0, 22.0, 58.8); material the STL doesn't have over 6.7 mm², up to 0.825 mm off, around (39.0, 52.0, 58.8); material the STL doesn't have over 6.7 mm², up to 0.825 mm off, around (39.0, 82.0, 58.8)

### star-plate

six-pointed star plate with a centre hole.

- STL: 1928 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7015 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0080 mm (at [1.761, 4.68, 5.46]), rebuilt → original 0.0070 mm (at [-3.647, 3.421, 0.594])
- Volume 15368.76 → 15367.47 mm³ (-0.0084%), area -0.0059%, bounding box within 0.0010 mm
- Faces: original 1 cylinder, 14 plane; rebuilt 1 cylinder, 14 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole1
- Dimensions: star_thickness 6 → base_height; outer_radius 40 → **not found**; inner_radius 22 → **not found**; hole_diameter 10 → hole_1_diameter
- Flex test: 2/2 ok

### keyhole-plate

plate with a keyhole opening (a round hole running into a slot) and rounded corners.

- STL: 5432 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5736 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [25.019, 13.568, 3.779]), rebuilt → original 0.0084 mm (at [34.981, 13.562, 1.111])
- Volume 11209.12 → 11209.12 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 8 plane; rebuilt 6 cylinder, 8 plane
- Features: original 1 extrude, 1 cut, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: plate_length 60 → **not found**; plate_width 40 → **not found**; plate_thickness 5 → base_height; head_diameter 10 → **not found**; slot_width 5 → base_height; corner_radius 4 → fillet_1_radius
- Flex test: 2/2 ok

### countersunk-strip

strip with three countersunk holes in a row.

- STL: 7126 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5043 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [76.942, 11.129, 1.188]), rebuilt → original 0.0000 mm (at [76.942, 11.129, 1.188])
- Volume 10370.58 → 10370.58 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 3 cylinder, 6 plane; rebuilt 3 cone, 3 cylinder, 6 plane
- Features: original 1 extrude, 1 countersunk hole, 1 pattern; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: strip_length 90 → **not found**; strip_width 20 → **not found**; strip_thickness 6 → base_height; hole_diameter 4.5 → hole_1_diameter; countersink_diameter 9 → hole_1_cs_diameter; hole_pitch 30 → hole_1_spacing_1
- Flex test: 4/4 ok

### pocket-island

block with a rectangular pocket and a round island boss standing in it.

- STL: 2966 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 14248 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [38.27, 31.189, 14.1]), rebuilt → original 0.0096 mm (at [41.315, 21.981, 15.826])
- Volume 53847.26 → 53847.26 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 12 plane; rebuilt 1 cylinder, 12 plane
- Features: original 1 extrude, 1 pocket, 1 boss; rebuilt Base, Extrude 2
- Dimensions: block_length 70 → **not found**; block_width 50 → **not found**; block_height 20 → **not found**; pocket_depth 12 → extrude_2_height; island_diameter 14 → **not found**
- Flex test: 2/2 ok

### stepped-block

block with three steps down its length.

- STL: 142 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7800 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [18.0, 0.0, 11.667]), rebuilt → original 0.0000 mm (at [18.0, 0.0, 11.667])
- Volume 36000.00 → 36000.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 plane; rebuilt 10 plane
- Features: original 1 extrude; rebuilt Base
- Dimensions: block_width 30 → base_height; step_length 20 → **not found**; step_rise 10 → **not found**
- Flex test: 1/1 ok

### t-slot-block

block with a T slot running its length and two blind holes from the top.

- STL: 6150 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 17508 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0083 mm (at [68.715, 32.289, 23.454]), rebuilt → original 0.0088 mm (at [7.349, 3.595, 23.024])
- Volume 79961.42 → 79961.42 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 16 plane; rebuilt 2 cylinder, 16 plane
- Features: original 1 extrude, 1 cut, 2 hole; rebuilt Base, Extrude 2, Extrude 3, Hole1, RectangularPattern1
- Dimensions: block_length 80 → **not found**; block_width 40 → **not found**; block_height 30 → **not found**; slot_width 8 → extrude_2_height; slot_head_width 16 → **not found**; hole_diameter 6 → hole_1_diameter
- Flex test: 6/6 ok

### dovetail-slide

dovetail-section bar with two through holes.

- STL: 6088 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8701 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [62.145, 21.273, 1.37]), rebuilt → original 0.0000 mm (at [62.145, 21.273, 1.37])
- Volume 32168.76 → 32168.76 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 6 plane; rebuilt 2 cylinder, 6 plane
- Features: original 1 extrude, 2 hole; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: slide_length 80 → base_height; base_width 40 → hole_1_spacing_1; top_width 28 → **not found**; slide_height 12 → **not found**; hole_diameter 5 → hole_1_diameter
- Flex test: 3/3 ok
- Notes: built from the X side first / 2 feature(s) from the Z side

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

### cross-plate

plus-shaped plate with rounded inside corners and a hole in each arm.

- STL: 8370 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8667 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [1.503, 32.593, 0.156]), rebuilt → original 0.0000 mm (at [1.503, 32.593, 0.156])
- Volume 19034.18 → 19034.18 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 14 plane; rebuilt 8 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 1 hole, 1 pattern; rebuilt Base, Fillet 1, Hole1, CircularPattern1
- Dimensions: arm_length 80 → **not found**; arm_width 24 → **not found**; plate_thickness 6 → base_height; inner_radius 5 → fillet_1_radius; hole_diameter 6 → base_height
- Flex test: 3/3 ok

### washer

flat washer with a chamfered outer top edge.

- STL: 4142 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1525 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [-8.998, 1.25, -12.001]), rebuilt → original 0.0082 mm (at [-5.696, 1.95, 3.131])
- Volume 1710.73 → 1710.73 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 2 cylinder, 2 plane; rebuilt 1 cone, 2 cylinder, 2 plane
- Features: original 1 revolve, 1 chamfer; rebuilt Revolve, Chamfer 1
- Dimensions: outer_diameter 30 → **not found**; inner_diameter 13 → **not found**; washer_thickness 3 → **not found**; edge_chamfer 0.5 → chamfer_1_distance
- Flex test: 1/1 ok
- Notes: (0.11, -0.00, 0.99) addition 1 was left out: none of its sketch's 3 region(s) is one to add (largest: 71.717 mm2 at [-0.001117978438701629,1.4944190074280757]; 0.001 mm2 at [-11.64139430300983,2.7838757097170457]; 0.001 mm2 at [11.743041461916826,2.704282607272797]) / (0.11, -0.00, 0.99) trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 71.685 mm2 at [-0.00003893360184676341,1.493887138294257]; 9.026 mm2 at [13.434179526395368,1.5067228395920138]; 9.015 mm2 at [-13.450668669768634,1.5048551354264246]) / (0.99, -0.00, -0.11) addition 1 was left out: none of its sketch's 3 region(s) is one to add (largest: 71.717 mm2 at [-0.001116497038677613,1.494436147047645]; 0.001 mm2 at [-11.64136432677272,2.783885033121086]; 0.001 mm2 at [11.74302178133729,2.7042862446556226]) / (0.99, -0.00, -0.11) trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 71.696 mm2 at [0.00013868177123399893,1.4941626223510138]; 9.016 mm2 at [-13.45055943263413,1.5049618530961903]; 9.015 mm2 at [13.45074233663182,1.504831031144518])

### flatted-spacer

round spacer with two flats across it and a bore.

- STL: 20608 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3049 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [-5.329, -8.462, 1.489]), rebuilt → original 0.0085 mm (at [-7.724, -6.351, 1.722])
- Volume 6935.81 → 6935.81 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 4 plane; rebuilt 3 cylinder, 4 plane
- Features: original 1 extrude, 2 cut, 1 hole; rebuilt Base, Hole1
- Dimensions: spacer_diameter 20 → **not found**; spacer_length 30 → base_height; across_flats 16 → **not found**; bore_diameter 8 → hole_1_diameter
- Flex test: 2/2 ok

### domed-knob

turned knob with a domed top, a grip step and a blind bore underneath.

- STL: 21326 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3178 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [13.109, 19.874, -0.259]), rebuilt → original 0.0095 mm (at [1.036, 5.517, 2.815])
- Volume 11961.64 → 11960.76 mm³ (-0.0073%), area -0.0037%, bounding box within 0.0012 mm
- Faces: original 3 cylinder, 3 plane, 1 sphere; rebuilt 3 cylinder, 3 plane, 1 sphere
- Features: original 1 revolve, 1 hole; rebuilt Revolve
- Dimensions: knob_diameter 30 → **not found**; grip_height 12 → **not found**; dome_radius 20 → **not found**; stem_diameter 16 → **not found**; bore_diameter 6 → **not found**
- Notes: (0.21, 0.00, 0.98) addition 1 was left out: none of its sketch's 2 region(s) is one to add (largest: 570.099 mm2 at [-0.00015902195422694363,12.61444935516499]; 1.106 mm2 at [2.0095245715880874,22.85784081908287]) / (0.21, 0.00, 0.98) addition 2 was left out: none of its sketch's 3 region(s) is one to add (largest: 523.269 mm2 at [-0.004201800080003135,12.661247179800045]; 0.145 mm2 at [-4.092084659205029,22.91597534669577]; 0.071 mm2 at [11.91631887522454,19.762384089509464]) / (0.21, 0.00, 0.98) trim 1 was left out: none of its sketch's 4 region(s) is one to cut (largest: 570.138 mm2 at [-0.0008810743003293027,12.61404122171837]; 17.498 mm2 at [0.017750338824863782,17.32062613736257]; 4.124 mm2 at [7.629008090499,3.0000000000000013]) / (0.21, 0.00, 0.98) trim 2 was left out: none of its sketch's 3 region(s) is one to cut (largest: 523.269 mm2 at [-0.004201256983849582,12.661247179710156]; 0.145 mm2 at [-4.09208405228115,22.915975353325344]; 0.071 mm2 at [11.916319451564323,19.76238406678147]) / (0.15, 0.00, 0.99) addition 1 was left out: none of its sketch's 4 region(s) is one to add (largest: 546.475 mm2 at [-0.0008516239939523369,12.626832030276626]; 0.240 mm2 at [0.7134122296634212,23.66255427638603]; 0.063 mm2 at [-12.892888025451876,19.30830061516223]) / (0.15, 0.00, 0.99) trim 1 was left out: none of its sketch's 4 region(s) is one to cut (largest: 546.709 mm2 at [-4.4966224658743785e-6,12.628692811664012]; 33.222 mm2 at [0.003670461252320839,17.178763337552805]; 8.285 mm2 at [7.307770288499998,2.999999999999999])

### keyed-pulley

turned flat-belt pulley with a hub, a bore and a keyway along the bore.

- STL: 12916 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4805 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-8.917, 18.0, 1.221]), rebuilt → original 0.3601 mm (at [-1.14, 0.0, 4.868])
- Volume 15134.64 → 15135.24 mm³ (+0.0040%), area +0.4770%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 6 plane; rebuilt 3 cylinder, 8 plane
- Features: original 1 revolve, 1 cut; rebuilt Revolve, X trim 1
- Dimensions: pulley_diameter 40 → **not found**; rim_width 12 → **not found**; hub_diameter 18 → **not found**; hub_length 6 → **not found**; bore_diameter 10 → **not found**; key_width 3 → **not found**
- Notes: X addition 1 was left out: none of its sketch's 3 region(s) is one to add (largest: 204.980 mm2 at [7.063511980123303,-11.796598299596493]; 185.473 mm2 at [6.859744115694809,12.463147848604258]; 19.470 mm2 at [9.0,5.4591665115]) / 1 outline trim(s) from the X side / Z trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 517.521 mm2 at [-2.098928005657418e-12,7.180498331058644]; 19.844 mm2 at [7.310434789487999,15.000000000000004]; 19.843 mm2 at [-7.310386192016003,15.000000000000004]) / still off the STL: 0.00% of its surface (0 mm²) is beyond the tolerance, in 0 region(s); the worst point is 0.360 mm off

### keyed-shaft

round shaft with a keyway milled along its top and chamfered ends.

- STL: 14468 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3537 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [14.737, 6.543, 4.603]), rebuilt → original 0.0096 mm (at [59.0, 6.462, -4.716])
- Volume 11585.37 → 11585.37 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 1 cylinder, 7 plane; rebuilt 2 cone, 1 cylinder, 7 plane
- Features: original 1 extrude, 1 pocket, 2 chamfer; rebuilt Revolve, Chamfer 1, Z pocket 1
- Dimensions: shaft_diameter 16 → **not found**; shaft_length 60 → **not found**; key_width 5 → **not found**; key_depth 3 → z_pocket_1_depth; key_length 30 → **not found**; end_chamfer 1 → chamfer_1_distance
- Flex test: 2/2 ok
- Notes: Y addition 1 was left out: none of its sketch's 5 region(s) is one to add (largest: 854.124 mm2 at [-0.0007482673873407242,30.000000000000657]; 0.020 mm2 at [-6.5028361356597735,59.53318127944341]; 0.014 mm2 at [6.605533844138976,59.46176197902295]) / Y addition 2 was left out: none of its sketch's 2 region(s) is one to add (largest: 867.660 mm2 at [-0.6721874934914659,29.99994744774783]; 89.941 mm2 at [6.4990219865849985,29.99999999999999]) / Y addition 3 was left out: none of its sketch's 6 region(s) is one to add (largest: 854.156 mm2 at [0.000746520135173389,29.99899986007287]; 0.019 mm2 at [6.550650721405489,59.506501552322725]; 0.016 mm2 at [-6.511743357038062,59.51732843524684]) / Y trim 1 was left out: none of its sketch's 5 region(s) is one to cut (largest: 854.124 mm2 at [-0.0007482673873407242,30.000000000000657]; 0.020 mm2 at [-6.5028361356597735,59.53318127944341]; 0.014 mm2 at [6.605533844138976,59.46176197902295]) / Y trim 4 was left out: none of its sketch's 6 region(s) is one to cut (largest: 854.156 mm2 at [0.000746520135173389,29.99899986007287]; 0.019 mm2 at [6.550650721405489,59.506501552322725]; 0.016 mm2 at [-6.511743357038062,59.51732843524684]) / outline trim(s) from the Y side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.080 mm before, 0.113 mm after; volume +3.79% before, +0.16% after) / Z addition 1 was left out: none of its sketch's 7 region(s) is one to add (largest: 955.972 mm2 at [30.000166199419812,-0.0005133746321750789]; 0.006 mm2 at [0.33036163604112634,-7.312893630226285]; 0.005 mm2 at [59.2438529577641,7.742693660681689]) / Z addition 2 was left out: none of its sketch's 13 region(s) is one to add (largest: 682.256 mm2 at [30.00007866175506,-0.0015176575107465685]; 0.010 mm2 at [0.4019994352978053,4.820248978459038]; 0.009 mm2 at [59.90055689141474,4.2589613536988375]) / Z trim 1 was left out: none of its sketch's 7 region(s) is one to cut (largest: 955.972 mm2 at [30.000166199419812,-0.0005133746321750789]; 0.006 mm2 at [0.33036163604112634,-7.312893630226285]; 0.005 mm2 at [59.2438529577641,7.742693660681689]) / Z trim 2 was left out: none of its sketch's 13 region(s) is one to cut (largest: 682.256 mm2 at [30.00007866175506,-0.0015176575107465685]; 0.010 mm2 at [0.4019994352978053,4.820248978459038]; 0.009 mm2 at [59.90055689141474,4.2589613536988375]) / 1 feature(s) from the Z side

### hex-bolt-blank

hex head on a round shank, the shank end chamfered.

- STL: 10064 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1835 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [4.39, 2.393, 30.206]), rebuilt → original 0.0096 mm (at [4.795, 1.416, 15.26])
- Volume 4093.50 → 4093.51 mm³ (+0.0002%), area +0.0002%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 9 plane; rebuilt 1 cone, 1 cylinder, 9 plane
- Features: original 2 extrude, 1 chamfer; rebuilt Base, Extrude 2, Blend chamfer 1
- Dimensions: across_flats 17 → **not found**; head_height 7 → extrude_2_height; shank_diameter 10 → **not found**; shank_length 30 → base_height; end_chamfer 1 → blend_chamfer_1_distance
- Flex test: 3/3 ok

### flanged-pipe

tube with a flange at each end, each with four bolt holes.

- STL: 35538 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 20750 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-23.742, -18.339, 6.0]), rebuilt → original 0.0099 mm (at [-1.337, -29.97, 0.0])
- Volume 39357.87 → 39357.87 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 plane; rebuilt 12 cylinder, 4 plane
- Features: original 3 extrude, 3 hole, 2 pattern; rebuilt Base, Extrude 2, Extrude 3, Hole1, Hole2, CircularPattern1
- Dimensions: pipe_diameter 30 → **not found**; bore_diameter 24 → hole_1_diameter; pipe_length 60 → **not found**; flange_diameter 60 → **not found**; flange_thickness 6 → extrude_2_height; bolt_hole_diameter 6 → extrude_2_height
- Flex test: 5/5 ok

### funnel

thin-walled turned funnel: a cone of 2 mm wall running into a spout.

- STL: 24086 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9889 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [-3.464, 18.405, 2.0]), rebuilt → original 0.0100 mm (at [-23.771, 50.0, -18.302])
- Volume 7665.49 → 7665.49 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 2 cylinder, 2 plane; rebuilt 2 cone, 2 cylinder, 2 plane
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: mouth_diameter 60 → **not found**; spout_diameter 12 → **not found**; wall 2 → **not found**; cone_height 30 → **not found**; spout_length 20 → **not found**
- Notes: (0.91, 0.00, 0.42) addition 6 was left out: none of its sketch's 84 region(s) is one to add (largest: 136.147 mm2 at [0.01027299200566147,35.41896536386081]; 0.793 mm2 at [-1.6073693242494442,24.343038829930272]; 0.124 mm2 at [2.8242172093179776,27.07785969330573]) / side extrusion(s) from the (0.91, 0.00, 0.42) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.004 mm before, 1.125 mm after; volume +0.06% before, +2.69% after) / (0.91, 0.00, 0.42) trim 3 was left out: none of its sketch's 17 region(s) is one to cut (largest: 149.509 mm2 at [8.159542656537909,20.517853716222447]; 149.504 mm2 at [-8.158558284810157,20.51380787921976]; 43.806 mm2 at [-8.300930453457307,17.148741040137615]) / (0.91, 0.00, 0.42) trim 4 was left out: none of its sketch's 17 region(s) is one to cut (largest: 149.509 mm2 at [8.159542971225436,20.517853716526073]; 149.504 mm2 at [-8.158557969903313,20.5138078783771]; 43.806 mm2 at [-8.300930139410022,17.14874104124258]) / (0.91, 0.00, 0.42) trim 5 was tried in a copy and left out: it changes nothing / (0.91, 0.00, 0.42) trim 7 was tried in a copy and left out: it changes nothing / outline trim(s) from the (0.91, 0.00, 0.42) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.004 mm before, 0.036 mm after; volume +0.06% before, -0.16% after)

### round-end-pin

turned pin with hemispherical ends and a retaining groove.

- STL: 20262 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1614 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [-1.328, 19.209, 4.82]), rebuilt → original 0.0095 mm (at [4.82, 18.154, -1.328])
- Volume 3608.64 → 3608.64 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane, 2 sphere; rebuilt 3 cylinder, 2 plane, 2 sphere
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: pin_diameter 10 → **not found**; pin_length 50 → **not found**; groove_width 2 → **not found**; groove_depth 1 → **not found**

### open-box

open-topped box with rounded vertical corners and 2 mm walls.

- STL: 19190 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 15388 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0086 mm (at [54.866, 2.095, 15.06]), rebuilt → original 0.0088 mm (at [0.254, 4.273, 13.747])
- Volume 15009.49 → 15009.49 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 11 plane; rebuilt 8 cylinder, 11 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Fillet 1, Pocket 1, Fillet 1
- Dimensions: box_length 60 → **not found**; box_width 40 → **not found**; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; wall 2 → **not found**
- Flex test: 4/4 ok

### drafted-boss

plate with a 5 degree drafted round boss and a hole through it.

- STL: 9258 triangles
- Plugin:     extra        0.00 mm2, max 0.050 mm at [4.534231, 7.543214, 18.703518], box [4.534231, 7.543214, 18.703518]..[4.534231, 7.543214, 18.703518]
- Deviation: original → rebuilt 0.6278 mm (at [-2.464262, 9.63493, 5.627827]), rebuilt → original 2.9615 mm (at [-2.812458, -6.437514, 5.0])
- Volume 21115.71 → 20481.35 mm³ (-3.0042%), area +8.7863%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 7 plane; rebuilt 17 cylinder, 25 plane
- Features: original 2 extrude, 1 hole; rebuilt ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?
- Dimensions: plate_size 60 → **not found**; plate_thickness 5 → **not found**; boss_diameter 20 → **not found**; boss_height 15 → **not found**; draft_angle 5 → **not found**; hole_diameter 8 → **not found**
- Notes: no other route reads this part: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 0.0, 1.0], covers 90.8% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 90.8% of the surface; this version needs 70%) / a partial build: 11 section extrude(s) along [0.0000, 0.0000, 1.0000], each the STL's section at its middle, so sloped walls, curved faces and features seen from other sides come out as steps / slab 2 (5.000 to 6.250 mm) was left out: SolidCraft refused to join it (SMLib boolean: operation: solidcore: SmApiBoolean: boolean::topology_intersector::p1::relate: relating the operands' entities failed: the edge from (4.00007506523116, -0.00007623891642125897, 5) to (4) / slab 4 (7.500 to 8.750 mm) was left out: SolidCraft refused to join it (body `drafted-boss`: the operation failed: SMLib boolean: SMLib's check refuses the result: 1 failed tests:
SmFace::Test #36 Face Near missing Seam: Face Surface Seam has suspicious Edge near seam [ow) / still off the STL: 1.42% of its surface (136 mm²) is beyond the tolerance, in 15 region(s); the largest: material the rebuild lacks over 79.3 mm², up to 0.625 mm off, around (1.5, -1.3, 7.4); material the rebuild lacks over 20.2 mm², up to 0.623 mm off, around (1.7, 1.1, 5.6); material the rebuild lacks over 18.4 mm², up to 0.625 mm off, around (1.5, 0.7, 8.1)

### chamfered-cube

cube with all twelve edges chamfered.

- STL: 404 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4972 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [2.0, 2.0, 0.0]), rebuilt → original 0.0000 mm (at [3.444, 3.444, 0.0])
- Volume 26328.00 → 26328.00 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 18 plane; rebuilt 18 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Blend chamfer 1
- Dimensions: cube_size 30 → base_height; edge_chamfer 2 → blend_chamfer_1_distance
- Flex test: 2/2 ok

### filleted-cube

cube with all twelve edges rounded.

- STL: 43798 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4926 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [24.356, 29.117, 0.875]), rebuilt → original 0.0098 mm (at [29.117, 5.644, 0.875])
- Volume 26340.85 → 26340.85 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 6 plane, 8 sphere; rebuilt 12 cylinder, 6 plane, 8 sphere
- Features: original 1 extrude, 1 fillet; rebuilt Base, Blend round 1
- Dimensions: cube_size 30 → base_height; edge_radius 3 → blend_round_1_radius
- Flex test: 2/2 ok

### hinge-leaf

hinge leaf: a plate with a gapped knuckle along one edge and a pin hole through it.

- STL: 23140 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4444 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [44.064, -0.041, 8.0]), rebuilt → original 0.0098 mm (at [3.573, 1.478, 4.256])
- Volume 5733.54 → 5733.54 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 8 plane; rebuilt 4 cylinder, 8 plane
- Features: original 2 extrude, 1 cut, 1 hole; rebuilt Base, Extrude 2, Extrude 3, Hole1
- Dimensions: leaf_length 50 → **not found**; leaf_width 30 → **not found**; leaf_thickness 3 → hole_1_diameter; knuckle_diameter 8 → **not found**; pin_diameter 3 → hole_1_diameter; gap_width 10 → extrude_2_height
- Flex test: 4/4 ok

### bearing-housing

base plate with a round boss lying across it, bored through, and two base holes.

- STL: 13274 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13356 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [6.118, 1.293, 20.859]), rebuilt → original 0.0099 mm (at [4.435, 9.083, 40.067])
- Volume 54440.26 → 54440.26 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 2 extrude, 3 hole; rebuilt Base, Hole1, Hole2, RectangularPattern1
- Dimensions: base_length 80 → **not found**; base_width 30 → base_height; base_height 10 → **not found**; boss_diameter 40 → **not found**; bore_diameter 22 → hole_1_diameter; axis_height 30 → base_height; bolt_hole_diameter 8 → hole_1_diameter_2
- Flex test: 4/4 ok
- Notes: built from the Y side first / 2 feature(s) from the Z side

### lattice-plate

plate with a 3 x 3 grid of square windows.

- STL: 576 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11776 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [4.333, 4.333, 0.0]), rebuilt → original 0.0000 mm (at [4.333, 4.333, 0.0])
- Volume 16384.00 → 16384.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 42 plane; rebuilt 42 plane
- Features: original 1 extrude, 1 pocket, 1 pattern; rebuilt Base
- Dimensions: plate_size 80 → **not found**; plate_thickness 4 → base_height; window_size 16 → **not found**; window_pitch 24 → **not found**
- Flex test: 1/1 ok

### slotted-disc

disc with six radial slots round a centre hole.

- STL: 15590 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11303 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [-0.14, -40.0, 1.536]), rebuilt → original 0.0097 mm (at [-16.166, -30.708, 4.305])
- Volume 20839.02 → 20838.76 mm³ (-0.0013%), area -0.0009%, bounding box within 0.0000 mm
- Faces: original 14 cylinder, 14 plane; rebuilt 14 cylinder, 18 plane
- Features: original 1 extrude, 1 cut, 1 pattern, 1 hole; rebuilt Base, Hole1
- Dimensions: disc_diameter 80 → **not found**; disc_thickness 5 → base_height; slot_width 6 → **not found**; slot_length 16 → **not found**; centre_hole 12 → hole_1_diameter
- Flex test: 2/2 ok

### cable-clip

cable clip: a split ring standing on a flat tab with a screw hole.

- STL: 9952 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1452 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-3.556, 5.526, 14.03]), rebuilt → original 0.0093 mm (at [4.011, 3.048, 13.737])
- Volume 1198.43 → 1198.43 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 2 extrude, 2 cut, 1 hole; rebuilt Base, Hole1
- Dimensions: clip_inner_diameter 10 → base_height; clip_outer_diameter 14 → **not found**; clip_width 10 → base_height; tab_length 30 → **not found**; tab_thickness 2 → **not found**; gap 4 → hole_1_diameter; screw_hole 4 → hole_1_diameter
- Flex test: 2/2 ok
- Notes: built from the Y side first / Z trim 1 was left out: none of its sketch's 4 region(s) is one to cut (largest: 30.382 mm2 at [-3.951989560561836,5.000000000066557]; 30.382 mm2 at [3.952021396310511,5.00000000006527]; 14.762 mm2 at [6.209234960500001,5.000000000000001]) / 1 feature(s) from the Z side

### corner-bracket

three square plates meeting at a corner, a hole in each.

- STL: 6544 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9657 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0049 mm (at [26.961, 0.296, 24.457]), rebuilt → original 0.0056 mm (at [26.913, 0.333, 24.717])
- Volume 17004.71 → 17004.71 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 9 plane; rebuilt 3 cylinder, 9 plane
- Features: original 3 extrude, 3 hole; rebuilt Base, Extrude 2, Hole1, Hole2, Hole3
- Dimensions: plate_size 40 → **not found**; plate_thickness 4 → extrude_2_height; hole_diameter 6 → hole_1_diameter
- Flex test: 5/5 ok
- Notes: built from the Y side first / 1 feature(s) from the Z side / 1 feature(s) from the X side

### cross-drilled

round bar with two holes drilled across it at right angles, at different heights.

- STL: 30176 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6460 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [13.38, 6.781, 37.469]), rebuilt → original 0.0095 mm (at [-14.78, 2.561, 7.208])
- Volume 25285.46 → 25285.46 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane; rebuilt 3 cylinder, 2 plane
- Features: original 1 extrude, 2 hole; rebuilt Base, Hole1, Hole2
- Dimensions: bar_diameter 30 → **not found**; bar_length 40 → base_height; cross_hole_diameter 8 → hole_1_diameter
- Flex test: 3/3 ok
- Notes: built from the Z side first / X trim 1 was left out: none of its sketch's 7 region(s) is one to cut (largest: 1144.650 mm2 at [0.00006644933940039596,19.99946302684818]; 16.520 mm2 at [-14.653204053250006,12.00176435274999]; 16.520 mm2 at [14.653204039500022,12.001764331249996]) / 1 feature(s) from the X side / Y trim 1 was left out: none of its sketch's 7 region(s) is one to cut (largest: 1144.650 mm2 at [20.000536974408615,-0.00006644106029166132]; 16.520 mm2 at [27.998235642750004,-14.653202619249983]; 16.520 mm2 at [27.99823567624996,14.653202617499986]) / 1 feature(s) from the Y side

### wedge

wedge block with a sloped top and a hole through its base.

- STL: 3062 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7498 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0069 mm (at [46.759, 11.407, 7.716]), rebuilt → original 0.0078 mm (at [46.883, 18.529, 6.181])
- Volume 35597.88 → 35597.88 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole1
- Dimensions: wedge_length 60 → **not found**; wedge_width 30 → base_height; low_height 10 → **not found**; high_height 30 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 3/3 ok
- Notes: built from the Y side first / 1 feature(s) from the Z side

### rect-tube

rectangular tube with rounded corners inside and out.

- STL: 38926 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 16349 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [36.264, 3.45, 68.971]), rebuilt → original 0.0088 mm (at [36.264, 21.55, 68.971])
- Volume 23518.14 → 23518.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 10 plane; rebuilt 8 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: tube_width 40 → **not found**; tube_height 25 → **not found**; tube_length 70 → base_height; wall 3 → **not found**; outer_radius 5 → fillet_1_radius
- Flex test: 3/3 ok

### grooved-standoff

turned standoff with a relief groove, chamfered ends and a tapping hole each end.

- STL: 24774 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1640 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [-0.572, 10.0, -2.021]), rebuilt → original 0.0099 mm (at [1.63, 20.0, 1.324])
- Volume 3023.66 → 3023.66 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 6 plane; rebuilt 2 cone, 5 cylinder, 6 plane
- Features: original 1 revolve, 2 chamfer, 2 hole; rebuilt Revolve, Chamfer 1
- Dimensions: standoff_diameter 12 → **not found**; standoff_length 30 → **not found**; groove_width 2 → **not found**; groove_depth 1 → **not found**; tap_hole 4.2 → **not found**; end_chamfer 0.8 → chamfer_1_distance
- Flex test: 1/1 ok
- Notes: (-0.65, 0.00, 0.76) addition 1 was left out: none of its sketch's 7 region(s) is one to add (largest: 294.593 mm2 at [0.00013455117179629456,14.91187013406268]; 0.002 mm2 at [5.093570870027199,29.791697249343382]; 0.002 mm2 at [-5.307476908804601,0.4074549542303103]) / (-0.65, 0.00, 0.76) trim 1 was left out: none of its sketch's 9 region(s) is one to cut (largest: 294.617 mm2 at [-0.000051203512740483946,14.913534612813462]; 21.621 mm2 at [2.8854999998285637e-6,4.9988935996205]; 21.621 mm2 at [2.885499999281406e-6,25.001106400366776]) / (0.85, 0.00, 0.52) addition 1 was left out: none of its sketch's 7 region(s) is one to add (largest: 309.640 mm2 at [-0.0014986114945292623,14.907465021347218]; 0.007 mm2 at [4.828032264805195,29.57462533138819]; 0.006 mm2 at [-4.617124717121754,29.737326284190463]) / (0.85, 0.00, 0.52) addition 2 was left out: none of its sketch's 5 region(s) is one to add (largest: 303.719 mm2 at [0.0007658437911354043,14.913591605456968]; 0.012 mm2 at [5.148246196789935,29.65377381038905]; 0.006 mm2 at [5.003064023363984,0.20524095603063247]) / (0.85, 0.00, 0.52) trim 1 was left out: none of its sketch's 7 region(s) is one to cut (largest: 309.640 mm2 at [-0.0014985404945289122,14.907465021347218]; 0.007 mm2 at [4.828032329090564,29.57462533694933]; 0.006 mm2 at [-4.617124646491975,29.737326283961924]) / (0.85, 0.00, 0.52) trim 2 was left out: none of its sketch's 11 region(s) is one to cut (largest: 303.763 mm2 at [-0.0006666904994594142,14.914072280277958]; 15.490 mm2 at [9.898499999685192e-6,25.00030890650305]; 15.490 mm2 at [9.898500000106676e-6,4.9996910934975])

### u-handle

U-shaped handle with rounded inside corners and a screw hole in each foot.

- STL: 6414 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4831 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [74.782, 6.379, 5.0]), rebuilt → original 0.0095 mm (at [74.782, 5.621, 5.0])
- Volume 9107.56 → 9107.56 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 2 hole; rebuilt Base, Extrude 2, Extrude 3, Hole1, RectangularPattern1, Round 1
- Dimensions: handle_span 80 → **not found**; handle_height 30 → **not found**; bar_thickness 6 → base_height; handle_width 12 → **not found**; inner_radius 4 → round_1_radius; screw_hole 4.5 → hole_1_diameter
- Flex test: 6/6 ok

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

### heat-sink

heat sink: a base plate with eight thin fins.

- STL: 1842 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 18160 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [3.99, 13.273, 0.0]), rebuilt → original 0.0000 mm (at [6.0, 10.902, 10.248])
- Volume 20800.00 → 20800.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 38 plane; rebuilt 38 plane
- Features: original 2 extrude, 1 pattern; rebuilt Base
- Dimensions: base_length 50 → **not found**; base_width 40 → base_height; base_thickness 4 → **not found**; fin_thickness 2 → **not found**; fin_height 20 → **not found**; fin_pitch 6 → **not found**
- Flex test: 1/1 ok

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

### round-top-plate

plate with rounded corners and its whole top edge rounded.

- STL: 16742 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9646 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [0.01, 7.823, 6.18]), rebuilt → original 0.0091 mm (at [0.091, 7.889, 6.56])
- Volume 31351.51 → 31351.49 mm³ (-0.0001%), area -0.0001%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 6 plane; rebuilt 9 cylinder, 4 other, 7 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Blend round 1
- Dimensions: plate_length 80 → **not found**; plate_width 50 → **not found**; plate_thickness 8 → base_height; corner_radius 8 → base_height; top_radius 2 → blend_round_1_radius
- Flex test: 2/3 ok (failed: base_height +10%)

### chamfer-top-block

block with all four top edges chamfered, the vertical edges left sharp.

- STL: 302 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8559 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [10.5, 39.333, 18.667]), rebuilt → original 0.0000 mm (at [10.5, 39.333, 18.667])
- Volume 47610.67 → 47610.67 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 plane; rebuilt 10 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Blend chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; top_chamfer 2 → blend_chamfer_1_distance
- Flex test: 2/2 ok

### filleted-boss

plate with a round boss, a concave fillet round its foot and its top edge rounded.

- STL: 9728 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9464 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [4.991, -8.666, 17.277]), rebuilt → original 0.0093 mm (at [7.812, -6.243, 10.072])
- Volume 26412.55 → 26412.55 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 2 other, 7 plane; rebuilt 1 cylinder, 2 other, 7 plane
- Features: original 2 extrude, 2 fillet; rebuilt Base, Extrude 2, Blend round 1, Blend round 2
- Dimensions: plate_size 60 → **not found**; plate_thickness 6 → base_height; boss_diameter 20 → **not found**; boss_height 15 → extrude_2_height; foot_radius 3 → blend_round_1_radius; top_radius 1.5 → blend_round_2_radius
- Flex test: 4/4 ok

### chamfered-holes

plate with four holes, each with its top edge chamfered.

- STL: 15008 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7709 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [55.085, 24.001, 3.641]), rebuilt → original 0.0092 mm (at [11.104, 11.095, 2.106])
- Volume 20737.05 → 20737.05 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 4 cylinder, 6 plane; rebuilt 4 cone, 4 cylinder, 6 plane
- Features: original 1 extrude, 1 hole, 1 pattern, 1 chamfer; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: plate_length 70 → **not found**; plate_width 40 → hole_1_spacing_1; plate_thickness 8 → base_height; hole_diameter 8 → base_height; hole_chamfer 1 → **not found**
- Flex test: 5/5 ok

### two-distance-chamfer

block with one edge chamfered unequally: 6 mm one way, 3 mm the other.

- STL: 120 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6867 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [2.836, 30.0, 19.792]), rebuilt → original 0.0000 mm (at [3.855, 21.774, 25.0])
- Volume 37050.00 → 37050.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 7 plane; rebuilt 7 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base
- Dimensions: block_length 50 → base_height; block_width 30 → **not found**; block_height 25 → **not found**; chamfer_a 6 → **not found**; chamfer_b 3 → **not found**
- Flex test: 1/1 ok

### filleted-pocket

block with a pocket whose vertical corners are rounded and whose floor edges are filleted.

- STL: 12204 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13166 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [57.294, 39.012, 12.172]), rebuilt → original 0.0000 mm (at [57.294, 39.012, 12.172])
- Volume 55435.12 → 55435.12 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 11 plane; rebuilt 8 cylinder, 4 other, 11 plane
- Features: original 1 extrude, 1 pocket, 2 fillet; rebuilt Base, Pocket 1, Fillet 1, Blend round 1
- Dimensions: block_length 70 → **not found**; block_width 50 → **not found**; block_height 20 → base_height; pocket_depth 10 → pocket_1_depth; corner_radius 6 → fillet_1_radius; floor_radius 2 → blend_round_1_radius
- Flex test: 4/4 ok

### round-and-chamfer

block with one top edge rounded and the next one chamfered.

- STL: 4676 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9149 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [0.928, 3.064, 29.606]), rebuilt → original 0.0000 mm (at [0.928, 3.064, 29.606])
- Volume 59331.75 → 59331.75 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1
- Dimensions: block_length 50 → base_height; block_width 40 → **not found**; block_height 30 → **not found**; edge_radius 5 → fillet_1_radius; edge_chamfer 4 → **not found**
- Flex test: 2/2 ok

### bent-bracket

L bracket bent like sheet: inside bend R4, outside bend R8.

- STL: 5622 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5233 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [11.759, 4.0, 31.007]), rebuilt → original 0.0000 mm (at [11.759, 4.0, 31.007])
- Volume 8810.97 → 8810.97 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 8 plane; rebuilt 2 cylinder, 8 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: bracket_width 30 → base_height; leg 40 → **not found**; thickness 4 → fillet_1_radius; inside_radius 4 → fillet_1_radius; outside_radius 8 → fillet_2_radius
- Flex test: 3/3 ok

### rounded-slot

plate with a through slot whose top edges are rounded.

- STL: 8958 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7276 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0091 mm (at [17.457, 24.305, 0.361]), rebuilt → original 0.0086 mm (at [20.815, 14.99, 6.669])
- Volume 19326.52 → 19326.52 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 2 other, 8 plane; rebuilt 5 cylinder, 2 other, 9 plane
- Features: original 1 extrude, 1 cut, 1 fillet; rebuilt Base, Blend round 1
- Dimensions: plate_length 70 → **not found**; plate_width 40 → **not found**; plate_thickness 8 → base_height; slot_length 40 → **not found**; slot_width 10 → **not found**; slot_edge_radius 1.5 → blend_round_1_radius
- Flex test: 1/2 ok (failed: base_height +10%)

### round-puck

round puck with its top edge rounded and its bottom edge chamfered.

- STL: 19002 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4118 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [16.357, 11.508, 2.812]), rebuilt → original 0.0098 mm (at [-0.012, 20.0, 3.092])
- Volume 18477.14 → 18477.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 1 other, 2 plane; rebuilt 1 cone, 1 cylinder, 1 other, 2 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Blend round 1, Blend chamfer 1
- Dimensions: puck_diameter 40 → **not found**; puck_height 15 → base_height; top_radius 3 → blend_round_1_radius; bottom_chamfer 1.5 → blend_chamfer_1_distance
- Flex test: 3/3 ok

### block-round-then-chamfer

block with its vertical edges rounded R5, then its top outline chamfered 2 round the rounds.

- STL: 8532 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8356 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0006 mm (at [59.163, 37.769, 14.275]), rebuilt → original 0.0005 mm (at [0.83, 2.241, 14.267])
- Volume 47196.34 → 47196.34 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 4 cylinder, 10 plane; rebuilt 4 cone, 4 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Blend chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; corner_radius 5 → fillet_1_radius; top_chamfer 2 → blend_chamfer_1_distance
- Flex test: 3/3 ok

### block-chamfer-then-round

block with its top edges chamfered 2, then its vertical edges rounded R5 (B1 in the other order).

- STL: 7542 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8368 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [2.472, 0.686, 16.891]), rebuilt → original 0.0097 mm (at [0.869, 2.183, 17.269])
- Volume 47214.71 → 47214.71 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 10 plane; rebuilt 4 cylinder, 10 plane
- Features: original 1 extrude, 1 chamfer, 1 fillet; rebuilt Base, Fillet 1, Blend chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; corner_radius 5 → fillet_1_radius; top_chamfer 2 → blend_chamfer_1_distance
- Flex test: 3/3 ok

### block-all-round

block with every edge rounded R3, rolling-ball spheres at the corners.

- STL: 45234 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4726 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [36.525, 29.0, 0.764]), rebuilt → original 0.0095 mm (at [34.23, 1.358, 0.489])
- Volume 23340.85 → 23340.85 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 6 plane, 8 sphere; rebuilt 12 cylinder, 6 plane, 8 sphere
- Features: original 1 extrude, 1 fillet; rebuilt Base, Blend round 1
- Dimensions: block_length 40 → **not found**; block_width 30 → **not found**; block_height 20 → base_height; edge_radius 3 → blend_round_1_radius
- Flex test: 2/2 ok

### block-all-chamfer

block with every edge chamfered 2, a small triangle at each corner.

- STL: 508 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4772 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [38.0, 0.0, 2.0]), rebuilt → original 0.0000 mm (at [36.5, 0.0, 3.333])
- Volume 23328.00 → 23328.00 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 18 plane; rebuilt 18 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Blend chamfer 1
- Dimensions: block_length 40 → **not found**; block_width 30 → **not found**; block_height 20 → base_height; edge_chamfer 2 → blend_chamfer_1_distance
- Flex test: 2/2 ok

### block-three-blends

block with vertical edges R6, its top outline rounded R3 and its bottom outline chamfered 1.5.

- STL: 16320 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8113 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0008 mm (at [54.529, 38.607, 0.14]), rebuilt → original 0.0007 mm (at [54.662, 38.598, 0.149])
- Volume 46813.81 → 46813.81 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 8 cylinder, 4 other, 10 plane; rebuilt 4 cone, 8 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 chamfer; rebuilt Base, Fillet 1, Blend round 1, Blend chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; corner_radius 6 → fillet_1_radius; top_radius 3 → blend_round_1_radius; bottom_chamfer 1.5 → blend_chamfer_1_distance
- Flex test: 4/4 ok

### block-setback-corners

block with every edge rounded R3 and its corners set back 6 with curvature-continuous patches.

- STL: 43734 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4714 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [19.718, 29.062, 0.821]), rebuilt → original 0.0075 mm (at [8.976, 0.662, 18.879])
- Volume 23320.35 → 23320.35 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 8 other, 6 plane; rebuilt 12 cylinder, 8 other, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Blend round 1
- Dimensions: block_length 40 → **not found**; block_width 30 → **not found**; block_height 20 → base_height; edge_radius 3 → blend_round_1_radius; setback 6 → blend_round_1_setback
- Flex test: 3/3 ok

### block-variable-round

block with one top edge rounded with a radius running from 2 to 6.

- STL: 3734 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8688 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [4.236, 1.168, 19.703]), rebuilt → original 0.0000 mm (at [4.236, 1.168, 19.703])
- Volume 47777.14 → 47777.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 other, 6 plane; rebuilt 1 other, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Blend round 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; start_radius 2 → blend_round_1_radius; end_radius 6 → blend_round_1_radius_2
- Flex test: 3/3 ok

### pocket-floor-and-rim

plate with a rounded-rectangle pocket, its floor edges filleted R2 and its rim chamfered 1.

- STL: 8402 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12998 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [57.926, 43.246, 4.543]), rebuilt → original 0.0096 mm (at [58.246, 42.926, 4.543])
- Volume 40972.40 → 40972.41 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 8 cylinder, 4 other, 15 plane; rebuilt 4 cone, 9 cylinder, 4 other, 17 plane
- Features: original 1 extrude, 1 pocket, 2 fillet, 1 chamfer; rebuilt Base, Pocket 1, Fillet 1, Blend round 1, Blend chamfer 1
- Dimensions: plate_length 80 → **not found**; plate_width 60 → **not found**; plate_thickness 10 → base_height; pocket_length 40 → **not found**; pocket_width 30 → **not found**; pocket_depth 6 → pocket_1_depth; corner_radius 5 → fillet_1_radius; floor_radius 2 → blend_round_1_radius; rim_chamfer 1 → blend_chamfer_1_distance
- Flex test: 3/5 ok (failed: base_height +10%, pocket_1_depth +10%)

### boss-fillet-chamfer

plate with a round boss, a fillet R3 at its foot and its top edge chamfered 1.

- STL: 5490 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9278 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [2.75, 9.614, 15.609]), rebuilt → original 0.0093 mm (at [-2.77, 9.609, 10.209])
- Volume 25469.03 → 25469.03 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 1 other, 7 plane; rebuilt 1 cone, 1 cylinder, 1 other, 7 plane
- Features: original 2 extrude, 1 fillet, 1 chamfer; rebuilt Base, Extrude 2, Blend round 1, Blend chamfer 1
- Dimensions: plate_size 60 → **not found**; plate_thickness 6 → base_height; boss_diameter 20 → **not found**; boss_height 12 → extrude_2_height; foot_radius 3 → blend_round_1_radius; top_chamfer 1 → blend_chamfer_1_distance
- Flex test: 4/4 ok

### turned-pin-blends

turned pin: a Ø12 shank and Ø18 head, both ends chamfered 1, the shoulder filleted R1, a groove with R0.5 corners.

- STL: 23746 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 2544 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [8.917, 40.0, -1.221]), rebuilt → original 0.0097 mm (at [-1.221, 49.0, 8.917])
- Volume 6931.72 → 6931.72 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 5 plane; rebuilt 2 cone, 4 cylinder, 3 other, 5 plane
- Features: original 1 revolve, 2 chamfer, 2 fillet; rebuilt Revolve, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: shank_diameter 12 → **not found**; head_diameter 18 → **not found**; shank_length 40 → **not found**; head_length 10 → **not found**; groove_depth 1 → fillet_2_radius; groove_width 3 → **not found**; end_chamfer 1 → fillet_2_radius; shoulder_radius 1 → fillet_2_radius; groove_radius 0.5 → fillet_1_radius
- Flex test: 3/3 ok
- Notes: (0.66, 0.00, 0.75) addition 2 was left out: none of its sketch's 14 region(s) is one to add (largest: 121.077 mm2 at [-0.003242415073602538,44.932112332123744]; 0.012 mm2 at [-6.123142542377852,43.92714177381369]; 0.009 mm2 at [5.807551026908297,49.2089591417014]) / side extrusion(s) from the (0.66, 0.00, 0.75) side were tried and taken out again: they made the rebuild no closer to the STL (mean deviation both ways 0.002 mm before, 0.099 mm after; volume +0.09% before, +0.13% after) / (0.66, 0.00, 0.75) trim 1 was left out: none of its sketch's 18 region(s) is one to cut (largest: 648.292 mm2 at [0.00019575830839372072,26.95955711867269]; 0.139 mm2 at [-4.99667340511621,15.625582661936836]; 0.085 mm2 at [4.9736475474507165,15.007409895568715]) / (0.66, 0.00, 0.75) trim 2 was left out: none of its sketch's 14 region(s) is one to cut (largest: 121.077 mm2 at [-0.003243053601213198,44.93211233213015]; 0.012 mm2 at [-6.123143180905419,43.92714178951931]; 0.009 mm2 at [5.807550388606693,49.20895914163915]) / the (0.60, 0.00, 0.80) side was not read: the section of slab 3 does not close

### l-bracket-blends

L bracket with its inside bend filleted R4 and outside rounded R8, two holes in the base chamfered 0.5.

- STL: 9214 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9924 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [5.426, 0.0, 0.425]), rebuilt → original 0.0096 mm (at [0.425, 40.0, 5.426])
- Volume 24203.70 → 24203.70 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 8 plane; rebuilt 2 cone, 4 cylinder, 8 plane
- Features: original 2 extrude, 2 fillet, 2 hole, 1 chamfer; rebuilt Base, Fillet 1, Fillet 2, Hole1, RectangularPattern1
- Dimensions: base_length 60 → **not found**; bracket_width 40 → base_height; thickness 6 → hole_1_diameter; upright_height 50 → **not found**; inside_radius 4 → fillet_1_radius; outside_radius 8 → fillet_2_radius; hole_diameter 6 → hole_1_diameter; hole_chamfer 0.5 → **not found**
- Flex test: 6/6 ok
- Notes: built from the Y side first / 2 feature(s) from the Z side

### slot-round-and-chamfer

plate with a through slot, the slot's top edge rounded R1.5 and its bottom edge chamfered 0.5.

- STL: 7418 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7401 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [21.27, 21.445, 3.5]), rebuilt → original 0.0097 mm (at [46.837, 16.447, 6.5])
- Volume 20677.14 → 20677.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 10 plane; rebuilt 2 cone, 4 cylinder, 2 other, 10 plane
- Features: original 1 extrude, 1 cut, 1 fillet, 1 chamfer; rebuilt Base, Blend round 1, Blend chamfer 1
- Dimensions: plate_length 70 → **not found**; plate_width 40 → **not found**; plate_thickness 8 → base_height; slot_length 28 → **not found**; slot_width 8 → base_height; slot_round 1.5 → blend_round_1_radius; slot_chamfer 0.5 → blend_chamfer_1_distance
- Flex test: 3/3 ok

### star-plate-blends

five-point star plate, its vertical corners R2 (convex and concave) and its top edge R1 all round.

- STL: 20608 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3973 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0063 mm (at [-24.017, 9.849, 7.378]), rebuilt → original 0.0068 mm (at [-14.574, -4.548, 6.255])
- Volume 10402.24 → 10401.62 mm³ (-0.0060%), area -0.0050%, bounding box within 0.0016 mm
- Faces: original 20 cylinder, 10 other, 12 plane; rebuilt 20 cylinder, 10 other, 12 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Blend round 1
- Dimensions: outer_radius 30 → **not found**; inner_radius 15 → **not found**; plate_thickness 8 → base_height; corner_radius 2 → fillet_1_radius; top_radius 1 → blend_round_1_radius
- Flex test: 3/3 ok

### angle-chamfer

block with one top edge chamfered 4 mm at 30 degrees.

- STL: 146 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6906 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0005 mm (at [0.0, 0.0, 22.691]), rebuilt → original 0.0003 mm (at [4.167, 1.333, 23.46])
- Volume 37269.06 → 37269.00 mm³ (-0.0002%), area -0.0003%, bounding box within 0.0000 mm
- Faces: original 7 plane; rebuilt 7 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base
- Dimensions: block_length 50 → base_height; block_width 30 → **not found**; block_height 25 → **not found**; chamfer_distance 4 → **not found**; chamfer_angle 30 → **not found**
- Flex test: 1/1 ok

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
- Notes: still off the STL: 0.70% of its surface (12 mm²) is beyond the tolerance, in 10 region(s); the largest: material the STL doesn't have over 2.1 mm², up to 0.447 mm off, around (10.5, 0.0, 14.7); material the STL doesn't have over 2.0 mm², up to 0.448 mm off, around (-10.5, 0.0, 14.7); material the STL doesn't have over 2.0 mm², up to 0.447 mm off, around (5.2, -9.2, 14.7)

### ridge-round

prism with a roof-shaped section (slopes of 30 degrees), its 120 degree ridge rounded R2.

- STL: 3380 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6560 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0028 mm (at [20.013, 21.236, 1.445]), rebuilt → original 0.0028 mm (at [20.0, 21.24, 0.0])
- Volume 31536.25 → 31539.24 mm³ (+0.0095%), area +0.0040%, bounding box within 0.0028 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: prism_length 50 → base_height; prism_width 40 → **not found**; wall_height 10 → **not found**; roof_slope 30 → **not found**; ridge_radius 2 → fillet_1_radius
- Flex test: 2/2 ok

### t-slot-inside-rounds

block with a T-slot along it, the four inside corners of the slot's head filleted R1.

- STL: 12906 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12813 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0059 mm (at [16.657, 0.551, 10.067]), rebuilt → original 0.0059 mm (at [16.067, 39.449, 10.657])
- Volume 56034.34 → 56034.34 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 2 cut, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 60 → **not found**; block_width 40 → base_height; block_height 30 → **not found**; neck_width 12 → **not found**; head_width 28 → **not found**; inside_radius 1 → fillet_1_radius
- Flex test: 2/2 ok

### patterned-filleted-bosses

plate with four round bosses, each with a foot fillet R1, the boss and its fillet patterned 2 x 2.

- STL: 14876 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12232 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [12.596, 49.384, 7.389]), rebuilt → original 0.0094 mm (at [12.024, 10.982, 12.833])
- Volume 31341.45 → 31341.45 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 4 other, 10 plane; rebuilt 4 cylinder, 4 other, 10 plane
- Features: original 2 extrude, 1 fillet, 1 pattern; rebuilt Base, Extrude 2, Blend round 1
- Dimensions: plate_length 80 → **not found**; plate_width 60 → **not found**; plate_thickness 6 → base_height; boss_diameter 10 → **not found**; boss_height 8 → extrude_2_height; foot_radius 1 → blend_round_1_radius; pitch_x 50 → **not found**; pitch_y 30 → **not found**
- Flex test: 3/3 ok

### alternating-top-edges

block whose two long top edges are rounded R3 and two short top edges chamfered 3.

- STL: 5550 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8493 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0080 mm (at [56.851, 37.816, 19.887]), rebuilt → original 0.0080 mm (at [3.149, 2.184, 19.887])
- Volume 47426.23 → 47426.23 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 8 plane; rebuilt 2 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Blend round 1, Blend chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; edge_radius 3 → blend_round_1_radius; edge_chamfer 3 → blend_round_1_radius
- Flex test: 3/3 ok

### cover-block

Part F1's cover: block with vertical edges R6, top outline chamfered 1.5, bottom outline R1, four M6 clearance holes chamfered 0.5.

- STL: 36962 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13963 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [33.299, -14.904, 6.216]), rebuilt → original 0.0097 mm (at [-26.721, -15.372, 14.918])
- Volume 76303.44 → 76303.44 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cone, 12 cylinder, 4 other, 10 plane; rebuilt 8 cone, 12 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer; rebuilt Base, Fillet 1, Hole1, RectangularPattern1, Blend round 1, Blend chamfer 1
- Dimensions: plate_length 80 → **not found**; plate_width 50 → **not found**; plate_height 20 → base_height; corner_radius 6 → fillet_1_radius; hole_pitch_x 60 → hole_1_spacing_1; hole_pitch_y 30 → hole_1_spacing_2; top_chamfer 1.5 → blend_chamfer_1_distance; bottom_round 1 → blend_round_1_radius; hole_chamfer 0.5 → **not found**
- Flex test: 8/8 ok

