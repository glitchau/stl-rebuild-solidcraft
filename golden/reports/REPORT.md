# Golden parts: rebuilt against the original

80 parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.01 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

## The set in numbers

| Measure | Value |
|---|---|
| Match | 63 of 80 |
| Tree similarity (mean Jaccard of feature kinds) | 0.674 |
| Trees the same mix of kinds | 25 of 79 |
| Named dimensions recovered (mean per part) | 43.9% |
| Sketches at 0 degrees of freedom | 114 of 114 (100.0%) |
| Flex test (+10% per parameter) passing | 231 of 238 (97.1%) |
| Slab fallback used | 0 |
| Share of STL beyond tolerance (mean, plugin's check) | 3.500% |
| p95 deviation (mean, plugin's check) | 0.0734 mm |

Tree: the Jaccard index of feature kinds, original against rebuilt. Dof 0: sketches fully
constrained. Beyond: the share of the STL beyond tolerance in the plugin's check.

| Part | Golden | Plugin's verdict | Max deviation | Volume | Faces same | Features (original → rebuilt) | Dimensions recovered | Tree | Dof 0 | Flex | Beyond | Time |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| mount-plate | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 fillet, 2 hole, 1 pattern → 1 extrude, 1 fillet, 2 hole, 1 rectangular pattern | 4/7 | 1.00 | 1/1 | 6/6 | 0.00% | 2.4 s |
| l-bracket | **match** | within tolerance | 0.0078 mm | +0.0000% | yes | 1 extrude, 1 fillet, 4 hole → 1 extrude, 1 fillet, 2 hole, 2 rectangular pattern | 4/7 | 0.50 | 1/1 | 6/6 | 0.00% | 3.4 s |
| flanged-bushing | **match** | within tolerance | 0.0096 mm | -0.0000% | yes | 1 revolve, 1 chamfer, 1 hole, 1 pattern → 1 revolve, 1 hole, 1 circular pattern | 1/7 | 0.75 | 1/1 | 1/1 | 0.00% | 4.0 s |
| v-pulley | **match** | within tolerance | 0.0097 mm | -0.0000% | yes | 1 revolve → 1 revolve | 0/6 | 1.00 | 1/1 | 0/0 | 0.00% | 3.3 s |
| stepped-shaft | **match** | within tolerance | 0.0099 mm | +0.0000% | yes | 1 revolve, 2 chamfer, 1 fillet → 1 revolve, 1 fillet | 1/8 | 0.50 | 1/1 | 1/1 | 0.00% | 5.5 s |
| pillow-block | **match** | within tolerance | 0.0097 mm | +0.0000% | yes | 1 extrude, 3 hole → 1 extrude, 2 hole, 1 rectangular pattern | 4/8 | 0.60 | 1/1 | 4/4 | 0.00% | 2.5 s |
| clamp-block | **match** | within tolerance | 0.0098 mm | +0.0000% | yes | 2 extrude, 2 hole, 1 chamfer → 1 extrude, 2 outline trim, 1 counterbored hole | 4/9 | 0.29 | 1/1 | 4/4 | 0.00% | 3.7 s |
| hex-standoff | **match** | within tolerance | 0.0095 mm | -0.0000% | yes | 1 extrude, 1 hole, 2 chamfer → 1 extrude, 1 hole, 1 edge chamfer | 3/4 | 0.75 | 1/1 | 3/3 | 0.00% | 1.6 s |
| slotted-link | **match** | within tolerance | 0.0083 mm | +0.0000% | yes | 2 extrude, 2 hole → 1 extrude, 1 hole, 1 rectangular pattern | 4/6 | 0.40 | 1/1 | 3/3 | 0.00% | 1.8 s |
| enclosure-lid | differs | outside tolerance | 1.0062 mm | -0.0130% | no | 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole → 3 extrude, 1 hole, 1 rectangular pattern, 2 side extrude, 5 outline trim | 3/7 | 0.27 | 3/3 | 6/6 | 1.56% | 9.6 s |
| u-channel | **match** | within tolerance | 0.0094 mm | -0.0000% | yes | 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern → 4 extrude, 1 hole, 1 rectangular pattern, 2 edge round | 8/9 | 0.67 | 4/4 | 7/9 | 0.00% | 7.1 s |
| ribbed-tray | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 4 extrude, 1 cut → 7 extrude | 2/6 | 0.50 | 7/7 | 7/7 | 0.00% | 1.6 s |
| rail-frame | **match** | within tolerance | 0.0098 mm | -0.0000% | yes | 3 extrude, 3 rail, 1 window → 3 extrude | 1/8 | 0.43 | 3/3 | 3/3 | 0.00% | 2.6 s |
| arch-rack | differs | outside tolerance | 1.2031 mm | +0.0740% | no | 3 extrude, 6 post, 3 rail → 5 extrude, 1 outline trim | 0/7 | 0.38 | 5/5 | 5/5 | 2.88% | 23.2 s |
| star-plate | **match** | within tolerance | 0.0089 mm | -0.0084% | yes | 1 extrude, 1 hole → 1 extrude, 1 hole | 2/4 | 1.00 | 1/1 | 2/2 | 0.00% | 1.3 s |
| keyhole-plate | **match** | within tolerance | 0.0088 mm | -0.0000% | yes | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 fillet | 3/6 | 0.67 | 1/1 | 2/2 | 0.00% | 1.4 s |
| countersunk-strip | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 countersunk hole, 1 pattern → 1 extrude, 1 countersunk hole, 1 rectangular pattern | 4/6 | 1.00 | 1/1 | 4/4 | 0.00% | 2.6 s |
| pocket-island | **match** | within tolerance | 0.0096 mm | +0.0000% | yes | 1 extrude, 1 pocket, 1 boss → 2 extrude | 1/5 | 0.67 | 2/2 | 2/2 | 0.00% | 1.3 s |
| stepped-block | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude → 1 extrude | 1/3 | 1.00 | 1/1 | 1/1 | 0.00% | 1.1 s |
| t-slot-block | **match** | within tolerance | 0.0088 mm | -0.0000% | yes | 1 extrude, 1 cut, 2 hole → 3 extrude, 1 hole, 1 rectangular pattern | 2/6 | 0.29 | 3/3 | 6/6 | 0.00% | 1.8 s |
| dovetail-slide | **match** | within tolerance | 0.0070 mm | +0.0000% | yes | 1 extrude, 2 hole → 1 extrude, 1 hole, 1 rectangular pattern | 3/5 | 0.50 | 1/1 | 3/3 | 0.00% | 1.8 s |
| gusset-angle | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 2 extrude → 3 extrude | 2/4 | 0.67 | 3/3 | 3/3 | 0.00% | 1.2 s |
| cross-plate | **match** | within tolerance | 0.0000 mm | -0.0000% | yes | 1 extrude, 1 fillet, 1 hole, 1 pattern → 1 extrude, 1 fillet, 1 hole, 1 circular pattern | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 1.9 s |
| washer | **match** | within tolerance | 0.0096 mm | +0.0000% | yes | 1 revolve, 1 chamfer → 1 revolve | 0/4 | 0.50 | 1/1 | 0/0 | 0.00% | 1.6 s |
| flatted-spacer | **match** | within tolerance | 0.0090 mm | +0.0000% | yes | 1 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 2/4 | 0.50 | 1/1 | 2/2 | 0.00% | 1.5 s |
| domed-knob | **match** | within tolerance | 0.0099 mm | -0.0073% | yes | 1 revolve, 1 hole → 1 revolve | 0/5 | 0.50 | 1/1 | 0/0 | 0.00% | 3.2 s |
| keyed-pulley | differs | outside tolerance | 0.6000 mm | +0.0097% | no | 1 revolve, 1 cut → 1 revolve, 1 outline trim | 0/6 | 1.00 | 1/1 | 0/0 | 1.57% | 2.2 s |
| keyed-shaft | **match** | within tolerance | 0.0099 mm | +0.0000% | yes | 1 extrude, 1 pocket, 2 chamfer → 1 revolve, 1 pocket | 1/6 | 0.20 | 1/1 | 1/1 | 0.00% | 3.0 s |
| hex-bolt-blank | **match** | within tolerance | 0.0096 mm | +0.0002% | yes | 2 extrude, 1 chamfer → 2 extrude, 1 edge chamfer | 3/5 | 1.00 | 2/2 | 3/3 | 0.00% | 1.6 s |
| flanged-pipe | **match** | within tolerance | 0.0099 mm | -0.0000% | yes | 3 extrude, 3 hole, 2 pattern → 3 extrude, 2 hole, 1 circular pattern | 3/6 | 0.75 | 3/3 | 5/5 | 0.00% | 3.8 s |
| funnel | **match** | within tolerance | 0.0100 mm | -0.0000% | yes | 1 revolve → 1 revolve | 0/5 | 1.00 | 1/1 | 0/0 | 0.00% | 42.7 s |
| round-end-pin | **match** | within tolerance | 0.0095 mm | +0.0000% | yes | 1 revolve → 1 revolve | 0/4 | 1.00 | 1/1 | 0/0 | 0.00% | 2.5 s |
| open-box | **match** | within tolerance | 0.0088 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 shell → 1 extrude, 2 fillet, 1 pocket | 2/5 | 0.40 | 1/1 | 4/4 | 0.00% | 1.9 s |
| drafted-boss | **failed** | drafted-boss: FAILED error: step 1 (plugin.run): STL Rebuild does not support this: this version rebuilds parts made by  | | | | | | | | | | 0.3 s |
| chamfered-cube | differs | outside tolerance | 0.5807 mm | -0.0475% | no | 1 extrude, 1 chamfer → 1 extrude, 2 edge chamfer | 2/2 | 0.67 | 1/1 | 3/4 | 7.84% | 2.3 s |
| filleted-cube | **match** | within tolerance | 0.0099 mm | +0.0000% | no | 1 extrude, 1 fillet → 1 extrude, 1 fillet, 1 edge round | 2/2 | 0.67 | 1/1 | 2/3 | 0.00% | 6.9 s |
| hinge-leaf | **match** | within tolerance | 0.0099 mm | +0.0000% | yes | 2 extrude, 1 cut, 1 hole → 3 extrude, 1 hole | 3/6 | 0.60 | 3/3 | 4/4 | 0.00% | 2.0 s |
| bearing-housing | **match** | within tolerance | 0.0099 mm | -0.0000% | yes | 2 extrude, 3 hole → 1 extrude, 2 hole, 1 rectangular pattern | 4/7 | 0.50 | 1/1 | 4/4 | 0.00% | 2.5 s |
| lattice-plate | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 pocket, 1 pattern → 1 extrude | 1/4 | 0.33 | 1/1 | 1/1 | 0.00% | 1.2 s |
| slotted-disc | **match** | within tolerance | 0.0097 mm | -0.0016% | no | 1 extrude, 1 cut, 1 pattern, 1 hole → 1 extrude, 1 hole | 2/5 | 0.50 | 1/1 | 2/2 | 0.00% | 2.0 s |
| cable-clip | **match** | within tolerance | 0.0097 mm | +0.0000% | yes | 2 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 4/7 | 0.40 | 1/1 | 2/2 | 0.00% | 1.9 s |
| corner-bracket | **match** | within tolerance | 0.0056 mm | +0.0000% | yes | 3 extrude, 3 hole → 2 extrude, 3 hole | 2/3 | 0.83 | 2/2 | 5/5 | 0.00% | 2.6 s |
| cross-drilled | **match** | within tolerance | 0.0095 mm | +0.0000% | yes | 1 extrude, 2 hole → 1 extrude, 2 hole | 2/3 | 1.00 | 1/1 | 3/3 | 0.00% | 3.4 s |
| wedge | **match** | within tolerance | 0.0061 mm | -0.0000% | yes | 1 extrude, 1 hole → 1 extrude, 1 hole | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 1.5 s |
| rect-tube | **match** | within tolerance | 0.0088 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 shell → 1 extrude, 2 fillet | 2/5 | 0.50 | 1/1 | 3/3 | 0.00% | 2.1 s |
| grooved-standoff | **match** | within tolerance | 0.0099 mm | +0.0000% | yes | 1 revolve, 2 chamfer, 2 hole → 1 revolve | 0/6 | 0.20 | 1/1 | 0/0 | 0.00% | 3.2 s |
| u-handle | **match** | within tolerance | 0.0095 mm | +0.0000% | yes | 1 extrude, 1 fillet, 2 hole → 3 extrude, 1 hole, 1 rectangular pattern, 1 edge round | 3/6 | 0.43 | 3/3 | 6/6 | 0.00% | 1.8 s |
| snap-hook | **match** | within tolerance | 0.0000 mm | -0.0000% | yes | 1 extrude → 1 extrude | 1/5 | 1.00 | 1/1 | 1/1 | 0.00% | 1.3 s |
| heat-sink | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 2 extrude, 1 pattern → 1 extrude | 1/6 | 0.33 | 1/1 | 1/1 | 0.00% | 1.3 s |
| sloped-block | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 chamfer, 1 pocket → 3 extrude | 0/5 | 0.20 | 3/3 | 3/3 | 0.00% | 1.2 s |
| round-top-plate | differs | outside tolerance | 0.8350 mm | +0.2554% | no | 1 extrude, 2 fillet → 1 extrude, 1 fillet, 1 edge round | 3/5 | 1.00 | 1/1 | 3/3 | 22.12% | 3.0 s |
| chamfer-top-block | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 chamfer → 1 extrude, 1 edge chamfer | 2/4 | 1.00 | 1/1 | 2/2 | 0.00% | 1.1 s |
| filleted-boss | **match** | within tolerance | 0.0094 mm | +0.0000% | yes | 2 extrude, 2 fillet → 2 extrude, 2 edge round | 4/6 | 1.00 | 2/2 | 4/4 | 0.00% | 1.7 s |
| chamfered-holes | **match** | within tolerance | 0.0097 mm | +0.0000% | yes | 1 extrude, 1 hole, 1 pattern, 1 chamfer → 1 extrude, 1 countersunk hole, 1 rectangular pattern | 3/5 | 0.75 | 1/1 | 5/5 | 0.00% | 3.7 s |
| two-distance-chamfer | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 chamfer → 1 extrude | 1/5 | 0.50 | 1/1 | 1/1 | 0.00% | 1.1 s |
| filleted-pocket | **match** | within tolerance | 0.0000 mm | -0.0000% | yes | 1 extrude, 1 pocket, 2 fillet → 1 extrude, 1 pocket, 1 fillet, 1 edge round | 4/6 | 1.00 | 1/1 | 4/4 | 0.00% | 2.2 s |
| round-and-chamfer | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet | 2/5 | 0.67 | 1/1 | 2/2 | 0.00% | 1.2 s |
| bent-bracket | **match** | within tolerance | 0.0000 mm | +0.0000% | yes | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 4/5 | 1.00 | 1/1 | 3/3 | 0.00% | 1.4 s |
| rounded-slot | differs | outside tolerance | 0.6276 mm | +0.2192% | no | 1 extrude, 1 cut, 1 fillet → 1 extrude | 1/6 | 0.33 | 1/1 | 1/1 | 35.99% | 1.4 s |
| round-puck | **match** | within tolerance | 0.0098 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 edge round, 1 edge chamfer | 3/4 | 1.00 | 1/1 | 3/3 | 0.00% | 1.8 s |
| block-round-then-chamfer | **match** | within tolerance | 0.0033 mm | +0.0000% | yes | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 edge chamfer | 3/5 | 1.00 | 1/1 | 3/3 | 0.00% | 2.2 s |
| block-chamfer-then-round | differs | outside tolerance | 1.0386 mm | -0.0961% | no | 1 extrude, 1 chamfer, 1 fillet → 1 extrude, 1 fillet, 2 edge chamfer | 3/5 | 0.75 | 1/1 | 5/5 | 12.93% | 5.1 s |
| block-all-round | differs | outside tolerance | 0.6768 mm | +0.0575% | no | 1 extrude, 1 fillet → 1 extrude, 1 fillet, 2 outline trim | 2/4 | 0.50 | 1/1 | 1/2 | 5.60% | 23.8 s |
| block-all-chamfer | differs | outside tolerance | 0.5807 mm | -0.0536% | no | 1 extrude, 1 chamfer → 1 extrude, 2 edge chamfer | 2/4 | 0.67 | 1/1 | 4/4 | 6.25% | 1.5 s |
| block-three-blends | **match** | within tolerance | 0.0008 mm | -0.0000% | yes | 1 extrude, 2 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 edge round, 1 edge chamfer | 4/6 | 1.00 | 1/1 | 4/4 | 0.00% | 3.5 s |
| block-setback-corners | differs | outside tolerance | 1.2230 mm | +0.1554% | no | 1 extrude, 1 fillet → 1 extrude, 1 fillet, 4 outline trim | 2/5 | 0.33 | 1/1 | 1/2 | 10.22% | 23.4 s |
| block-variable-round | differs | outside tolerance | 1.2087 mm | +0.2153% | no | 1 extrude, 1 fillet → 1 extrude, 1 edge chamfer | 2/5 | 0.33 | 1/1 | 2/2 | 60.94% | 1.2 s |
| pocket-floor-and-rim | differs | outside tolerance | 0.8369 mm | -0.2692% | no | 1 extrude, 1 pocket, 2 fillet, 1 chamfer → 1 extrude, 1 pocket, 1 fillet, 1 edge chamfer | 4/9 | 0.80 | 1/1 | 4/4 | 46.66% | 6.4 s |
| boss-fillet-chamfer | **match** | within tolerance | 0.0093 mm | -0.0000% | yes | 2 extrude, 1 fillet, 1 chamfer → 2 extrude, 1 edge round, 1 edge chamfer | 4/6 | 1.00 | 2/2 | 4/4 | 0.00% | 1.7 s |
| turned-pin-blends | **match** | within tolerance | 0.0097 mm | +0.0000% | yes | 1 revolve, 2 chamfer, 2 fillet → 1 revolve, 2 fillet | 4/9 | 0.60 | 1/1 | 2/2 | 0.00% | 5.3 s |
| l-bracket-blends | **match** | within tolerance | 0.0097 mm | -0.0000% | yes | 2 extrude, 2 fillet, 2 hole, 1 chamfer → 1 extrude, 2 fillet, 1 countersunk hole, 1 rectangular pattern | 5/8 | 0.50 | 1/1 | 6/6 | 0.00% | 3.1 s |
| slot-round-and-chamfer | differs | outside tolerance | 0.6293 mm | +0.0527% | no | 1 extrude, 1 cut, 1 fillet, 1 chamfer → 1 extrude, 1 edge round, 2 edge chamfer | 4/7 | 0.60 | 1/1 | 5/5 | 21.35% | 9.7 s |
| star-plate-blends | differs | outside tolerance | 0.4205 mm | +0.2289% | no | 1 extrude, 2 fillet → 1 extrude, 1 fillet, 1 edge round | 3/5 | 1.00 | 1/1 | 3/3 | 25.08% | 3.1 s |
| angle-chamfer | **match** | within tolerance | 0.0005 mm | -0.0002% | yes | 1 extrude, 1 chamfer → 1 extrude | 1/5 | 0.50 | 1/1 | 1/1 | 0.00% | 1.1 s |
| hex-cone-chamfer | differs | outside tolerance | 0.7760 mm | +0.1847% | no | 1 extrude, 1 revolve → 1 extrude | 1/3 | 0.50 | 1/1 | 1/1 | 2.94% | 1.2 s |
| ridge-round | **match** | within tolerance | 0.0035 mm | +0.0095% | yes | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/5 | 1.00 | 1/1 | 2/2 | 0.00% | 1.2 s |
| t-slot-inside-rounds | **match** | within tolerance | 0.0059 mm | +0.0000% | yes | 1 extrude, 2 cut, 1 fillet → 1 extrude, 1 fillet | 2/6 | 0.50 | 1/1 | 2/2 | 0.00% | 1.5 s |
| patterned-filleted-bosses | **match** | within tolerance | 0.0094 mm | +0.0000% | yes | 2 extrude, 1 fillet, 1 pattern → 2 extrude, 1 edge round | 3/8 | 0.75 | 2/2 | 3/3 | 0.00% | 1.9 s |
| alternating-top-edges | differs | outside tolerance | 2.1213 mm | -0.6885% | no | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 edge round, 1 edge chamfer | 3/5 | 1.00 | 1/1 | 2/3 | 12.53% | 4.4 s |
| cover-block | **match** | within tolerance | 0.0096 mm | -0.0000% | yes | 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer → 1 extrude, 1 fillet, 1 countersunk hole, 1 rectangular pattern, 1 edge round, 1 edge chamfer | 6/9 | 0.86 | 1/1 | 8/8 | 0.00% | 9.9 s |

## Each part

### mount-plate

plate with rounded corners, 2x2 bolt-hole pattern and a centre bore.

- STL: 10190 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [79.651, 50.577, 1.92]), rebuilt → original 0.0000 mm (at [79.651, 50.577, 1.92])
- Volume 29363.59 → 29363.59 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 6 plane; rebuilt 9 cylinder, 6 plane
- Features: original 1 extrude, 1 fillet, 2 hole, 1 pattern; rebuilt Base, Fillet 1, Hole1, RectangularPattern1, Hole2
- Dimensions: plate_length 90 → **not found**; plate_width 60 → **not found**; plate_thickness 6 → base_height; corner_radius 6 → base_height; bolt_hole_diameter 5.5 → hole_1_diameter; bolt_inset 8 → **not found**; bore_diameter 22 → hole_2_diameter
- Flex test: 6/6 ok

### l-bracket

L bracket with an inside bend fillet and two holes in each leg.

- STL: 11978 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0053 mm (at [10.31, 4.797, 27.27]), rebuilt → original 0.0078 mm (at [9.714, 4.444, 27.265])
- Volume 17567.93 → 17567.93 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cylinder, 8 plane; rebuilt 5 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 4 hole; rebuilt Base, Fillet 1, Hole1, RectangularPattern1, Hole2, RectangularPattern2
- Dimensions: bracket_width 40 → base_height; base_length 50 → **not found**; upright_height 45 → **not found**; bracket_thickness 5 → **not found**; bend_radius 4 → fillet_1_radius; base_hole_diameter 6.5 → hole_1_diameter; upright_hole_diameter 5.5 → hole_1_diameter_2
- Flex test: 6/6 ok
- Notes: built from the X side first / 2 feature(s) from the Z side / 2 feature(s) from the Y side

### flanged-bushing

turned bushing with a flange, chamfered bore and four flange holes.

- STL: 22462 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0094 mm (at [4.168, 21.567, -5.624]), rebuilt → original 0.0096 mm (at [-0.796, 3.787, 19.105])
- Volume 12460.87 → 12460.87 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 7 cylinder, 3 plane; rebuilt 1 cone, 7 cylinder, 3 plane
- Features: original 1 revolve, 1 chamfer, 1 hole, 1 pattern; rebuilt Revolve, Hole1, CircularPattern1
- Dimensions: flange_diameter 44 → **not found**; flange_thickness 5 → **not found**; body_diameter 24 → **not found**; body_length 20 → **not found**; bore_diameter 14 → **not found**; flange_hole_diameter 4.5 → hole_1_diameter; bore_chamfer 1 → **not found**
- Flex test: 1/1 ok
- Notes: side extrusion(s) from the (1.00, 0.00, 0.02) side were tried and taken out again: they made the rebuild no closer to the STL

### v-pulley

turned V pulley with a 40 degree groove, a hub on one side and a bore.

- STL: 18274 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0097 mm (at [11.803, 7.0, 12.234]), rebuilt → original 0.0097 mm (at [12.234, 7.0, 11.803])
- Volume 21219.29 → 21219.29 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 3 plane; rebuilt 2 cone, 5 cylinder, 3 plane
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: pulley_diameter 50 → **not found**; rim_width 14 → **not found**; hub_diameter 20 → **not found**; hub_length 8 → **not found**; bore_diameter 8 → **not found**; groove_depth 8 → **not found**

### stepped-shaft

turned shaft with three diameters, chamfered ends and a shoulder fillet.

- STL: 19190 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0099 mm (at [4.933, 35.054, -6.298]), rebuilt → original 0.0099 mm (at [-6.298, 66.446, 4.933])
- Volume 20271.80 → 20271.81 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 1 other, 4 plane; rebuilt 2 cone, 3 cylinder, 1 other, 4 plane
- Features: original 1 revolve, 2 chamfer, 1 fillet; rebuilt Revolve, Fillet 1
- Dimensions: d1 20 → **not found**; l1 30 → **not found**; d2 16 → **not found**; l2 40 → **not found**; d3 12 → **not found**; l3 25 → **not found**; end_chamfer 1 → **not found**; shoulder_radius 1.5 → fillet_1_radius
- Flex test: 1/1 ok
- Notes: (0.51, 0.00, 0.86) addition 2 was tried in a copy and left out: it would not rebuild cleanly ([{"error":"SMLib boolean: operation: solidcore: SmApiBoolean: boolean::merge::p4::manifold_boolean: the union deleted face 5 and the solid it bounded merged into the outside","feature":9,"name":"(0.51, 0.00, 0.86) addition 2"}]) / (0.51, 0.00, 0.86) trim 2 was tried in a copy and left out: it changes nothing / (0.98, 0.00, 0.20) addition 3 was tried in a copy and left out: it would not rebuild cleanly ([{"error":"SMLib boolean: operation: solidcore: SmApiBoolean: boolean::merge::p2::make_faceuse: stage_failed: merging the other operand into the primary failed: the vertex related to the other edge use's vertex is not an end of the primary edge, though that edge was made or related between the vertices related to the other edge's ends","feature":16,"name":"(0.98, 0.00, 0.20) addition 3"}])

### pillow-block

base with two bolt holes and a round-topped tower with a horizontal bore.

- STL: 14146 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0094 mm (at [7.438, 23.85, 30.945]), rebuilt → original 0.0097 mm (at [35.25, 14.987, 8.981])
- Volume 51541.38 → 51541.38 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 1 extrude, 3 hole; rebuilt Base, Hole1, Hole2, RectangularPattern1
- Dimensions: base_length 80 → **not found**; base_depth 30 → base_height; base_height 10 → **not found**; tower_width 36 → **not found**; bore_height 28 → **not found**; bore_diameter 16 → hole_1_diameter; bolt_hole_diameter 8.5 → hole_1_diameter_2; bolt_spacing 62 → hole_1_spacing_1
- Flex test: 4/4 ok
- Notes: built from the Y side first / 2 feature(s) from the Z side

### clamp-block

block with a shaft bore, a slot that splits it and a counterbored clamp screw across the slot.

- STL: 22252 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0096 mm (at [36.267, 17.606, 32.877]), rebuilt → original 0.0098 mm (at [30.111, 14.695, 34.733])
- Volume 54303.10 → 54303.10 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 2 extrude, 2 hole, 1 chamfer; rebuilt Base, X trim 1, X trim 2, Hole1
- Dimensions: block_length 50 → **not found**; block_depth 30 → base_height; block_height 40 → **not found**; bore_diameter 12 → **not found**; slot_width 2 → **not found**; screw_diameter 5.5 → hole_1_diameter; counterbore_diameter 10 → hole_1_cb_diameter; counterbore_depth 5 → hole_1_cb_depth; edge_chamfer 1 → **not found**
- Flex test: 4/4 ok
- Notes: built from the Y side first / 2 outline trim(s) from the X side / 1 feature(s) from the X side

### hex-standoff

hexagonal standoff, 10 mm across flats, with a through hole and chamfered ends.

- STL: 12792 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0090 mm (at [-1.406, -1.56, 19.592]), rebuilt → original 0.0095 mm (at [-2.07, 0.353, 14.253])
- Volume 1453.47 → 1453.47 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 10 plane; rebuilt 1 cylinder, 10 plane
- Features: original 1 extrude, 1 hole, 2 chamfer; rebuilt Base, Hole1, Chamfer 1
- Dimensions: across_flats 10 → **not found**; standoff_length 20 → base_height; hole_diameter 4.2 → hole_1_diameter; end_chamfer 0.5 → chamfer_1_distance
- Flex test: 3/3 ok

### slotted-link

rounded-end link bar with a hole at each end and an adjustment slot.

- STL: 6462 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0069 mm (at [22.148, 0.931, 5.351]), rebuilt → original 0.0083 mm (at [57.866, 0.886, 5.472])
- Volume 9632.12 → 9632.12 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 6 plane; rebuilt 6 cylinder, 6 plane
- Features: original 2 extrude, 2 hole; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: link_centres 80 → hole_1_spacing_1; link_width 20 → **not found**; link_thickness 6 → base_height; end_hole_diameter 8 → hole_1_diameter; slot_width 6 → base_height; slot_length 30 → **not found**
- Flex test: 3/3 ok

### enclosure-lid

shelled lid, 2 mm walls, filleted top edges, two screw bosses inside.

- STL: 19012 triangles
- Plugin:     mixed        0.74 mm2, max 0.104 mm at [0.0, 0.210635, 13.104284], box [0.0, 0.115803, 12.825475]..[2.069717, 0.290347, 13.287547]
- Deviation: original → rebuilt 0.6958 mm (at [4.771, 1.085, 14.304]), rebuilt → original 1.0062 mm (at [5.151, 0.35, 15.0])
- Volume 15316.22 → 15314.23 mm³ (-0.0130%), area +0.2220%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 15 plane; rebuilt 10 cylinder, 34 plane
- Features: original 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole; rebuilt Base, Extrude 2, Extrude 3, Hole1, RectangularPattern1, X addition 2, X addition 3, X trim 1, X trim 2, X trim 3, X trim 4, X trim 5
- Dimensions: lid_length 80 → **not found**; lid_width 50 → **not found**; lid_height 15 → **not found**; wall_thickness 2 → base_height; top_radius 3 → extrude_2_height; boss_diameter 7 → **not found**; boss_hole_diameter 2.5 → hole_1_diameter
- Flex test: 6/6 ok
- Notes: built from the Z side first / 2 side extrusion(s) from the X side / 5 outline trim(s) from the X side / 8 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [40.0, 0.35, 13.0], [40.0, 0.036699, 13.0], [68.755, 2.54337, 12.999999], [73.3775, 2.086741, 13.0], [3.95, 1.675, 15.0], …)

### u-channel

U channel with rounded wall tops, a long slot through both walls and four base holes.

- STL: 19686 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0085 mm (at [-39.142, 101.577, 15.448]), rebuilt → original 0.0094 mm (at [36.889, 17.879, 15.879])
- Volume 68460.97 → 68460.97 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 14 plane; rebuilt 12 cylinder, 14 plane
- Features: original 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Hole1, RectangularPattern1, Round 1, Round 2
- Dimensions: channel_width 80 → hole_1_spacing_2; channel_length 120 → **not found**; base_thickness 4 → base_height; wall_thickness 4 → base_height; wall_height 40 → hole_1_spacing_1; top_radius 1.5 → round_2_radius; slot_width 6 → extrude_3_height; slot_length 80 → hole_1_spacing_2; base_hole_diameter 4 → base_height
- Flex test: 7/9 ok (failed: extrude_2_height +10%, round_1_radius +10%)

### ribbed-tray

base plate with three cross ribs, each with a V notch cut from the top.

- STL: 1054 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [25.906, 52.0, 20.184]), rebuilt → original 0.0000 mm (at [25.906, 52.0, 20.184])
- Volume 51960.00 → 51960.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 27 plane; rebuilt 27 plane
- Features: original 4 extrude, 1 cut; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Extrude 5, Extrude 6, Extrude 7
- Dimensions: tray_length 100 → **not found**; tray_width 60 → **not found**; base_thickness 4 → base_height; rib_thickness 4 → base_height; rib_height 30 → **not found**; notch_depth 18 → **not found**
- Flex test: 7/7 ok

### rail-frame

base plate and two walls with windows, joined by three round rails across their tops.

- STL: 28780 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0094 mm (at [10.337, 78.039, 37.729]), rebuilt → original 0.0098 mm (at [7.254, 77.018, 39.676])
- Volume 56990.09 → 56990.09 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 32 plane; rebuilt 3 cylinder, 32 plane
- Features: original 3 extrude, 3 rail, 1 window; rebuilt Base, Extrude 2, Extrude 3
- Dimensions: frame_width 60 → **not found**; frame_length 100 → **not found**; base_thickness 5 → **not found**; wall_thickness 4 → base_height; wall_height 40 → **not found**; rail_diameter 6 → **not found**; window_length 20 → **not found**; window_height 18 → **not found**
- Flex test: 3/3 ok

### arch-rack

U channel with three arches of round bars (posts and a top rail) standing on its walls.

- STL: 79468 triangles
- Plugin:     extra        6.30 mm2, max 0.809 mm at [-39.19117, 17.950911, 58.628181], box [-39.91745, 17.116964, 57.713634]..[-37.829521, 19.301077, 59.834785]
- Deviation: original → rebuilt 0.8444 mm (at [-39.149, 52.091, 59.061]), rebuilt → original 1.2031 mm (at [-40.0, 47.061, 58.111])
- Volume 64046.74 → 64094.13 mm³ (+0.0740%), area +0.3801%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 28 plane; rebuilt 22 cylinder, 105 plane
- Features: original 3 extrude, 6 post, 3 rail; rebuilt Base, Extrude 2, Extrude 3, Extrude 4, Extrude 5, Z trim 1
- Dimensions: channel_width 80 → **not found**; channel_length 100 → **not found**; base_thickness 4 → **not found**; wall_thickness 6 → **not found**; wall_height 20 → **not found**; bar_diameter 6 → **not found**; arch_height 60 → **not found**
- Flex test: 5/5 ok
- Notes: built from the X side first / 1 outline trim(s) from the Z side / 108 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [-34.0, 77.030502, 58.527287], [-34.0, 47.030502, 58.527287], [-34.0, 17.030502, 58.527287], [-34.0, 77.700378, 58.527287], [-34.0, 79.185128, 57.240642], …)

### star-plate

six-pointed star plate with a centre hole.

- STL: 1928 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0012 mm; 0 residual regions
- Deviation: original → rebuilt 0.0089 mm (at [-4.258, 2.622, 0.79]), rebuilt → original 0.0070 mm (at [-3.647, 3.421, 0.594])
- Volume 15368.76 → 15367.47 mm³ (-0.0084%), area -0.0059%, bounding box within 0.0010 mm
- Faces: original 1 cylinder, 14 plane; rebuilt 1 cylinder, 14 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole1
- Dimensions: star_thickness 6 → base_height; outer_radius 40 → **not found**; inner_radius 22 → **not found**; hole_diameter 10 → hole_1_diameter
- Flex test: 2/2 ok

### keyhole-plate

plate with a keyhole opening (a round hole running into a slot) and rounded corners.

- STL: 5432 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0088 mm (at [25.019, 13.568, 3.779]), rebuilt → original 0.0084 mm (at [34.981, 13.562, 1.111])
- Volume 11209.12 → 11209.12 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 8 plane; rebuilt 6 cylinder, 8 plane
- Features: original 1 extrude, 1 cut, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: plate_length 60 → **not found**; plate_width 40 → **not found**; plate_thickness 5 → base_height; head_diameter 10 → **not found**; slot_width 5 → base_height; corner_radius 4 → fillet_1_radius
- Flex test: 2/2 ok

### countersunk-strip

strip with three countersunk holes in a row.

- STL: 6954 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [76.924, 11.161, 0.469]), rebuilt → original 0.0000 mm (at [76.924, 11.161, 0.469])
- Volume 10370.58 → 10370.58 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 3 cylinder, 6 plane; rebuilt 3 cone, 3 cylinder, 6 plane
- Features: original 1 extrude, 1 countersunk hole, 1 pattern; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: strip_length 90 → **not found**; strip_width 20 → **not found**; strip_thickness 6 → base_height; hole_diameter 4.5 → hole_1_diameter; countersink_diameter 9 → hole_1_cs_diameter; hole_pitch 30 → hole_1_spacing_1
- Flex test: 4/4 ok

### pocket-island

block with a rectangular pocket and a round island boss standing in it.

- STL: 2966 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0095 mm (at [38.27, 31.189, 14.1]), rebuilt → original 0.0096 mm (at [41.315, 21.981, 15.826])
- Volume 53847.26 → 53847.26 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 12 plane; rebuilt 1 cylinder, 12 plane
- Features: original 1 extrude, 1 pocket, 1 boss; rebuilt Base, Extrude 2
- Dimensions: block_length 70 → **not found**; block_width 50 → **not found**; block_height 20 → **not found**; pocket_depth 12 → extrude_2_height; island_diameter 14 → **not found**
- Flex test: 2/2 ok

### stepped-block

block with three steps down its length.

- STL: 142 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [18.0, 0.0, 11.667]), rebuilt → original 0.0000 mm (at [18.0, 0.0, 11.667])
- Volume 36000.00 → 36000.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 plane; rebuilt 10 plane
- Features: original 1 extrude; rebuilt Base
- Dimensions: block_width 30 → base_height; step_length 20 → **not found**; step_rise 10 → **not found**
- Flex test: 1/1 ok

### t-slot-block

block with a T slot running its length and two blind holes from the top.

- STL: 6146 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0001 mm; 0 residual regions
- Deviation: original → rebuilt 0.0083 mm (at [68.715, 32.289, 23.454]), rebuilt → original 0.0088 mm (at [7.349, 3.595, 23.024])
- Volume 79961.42 → 79961.42 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 16 plane; rebuilt 2 cylinder, 16 plane
- Features: original 1 extrude, 1 cut, 2 hole; rebuilt Base, Extrude 2, Extrude 3, Hole1, RectangularPattern1
- Dimensions: block_length 80 → **not found**; block_width 40 → **not found**; block_height 30 → **not found**; slot_width 8 → extrude_2_height; slot_head_width 16 → **not found**; hole_diameter 6 → hole_1_diameter
- Flex test: 6/6 ok

### dovetail-slide

dovetail-section bar with two through holes.

- STL: 6088 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0070 mm (at [19.117, 22.339, 0.363]), rebuilt → original 0.0060 mm (at [17.658, 19.145, 1.827])
- Volume 32168.76 → 32168.76 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 6 plane; rebuilt 2 cylinder, 6 plane
- Features: original 1 extrude, 2 hole; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: slide_length 80 → base_height; base_width 40 → hole_1_spacing_1; top_width 28 → **not found**; slide_height 12 → **not found**; hole_diameter 5 → hole_1_diameter
- Flex test: 3/3 ok
- Notes: built from the X side first / 2 feature(s) from the Z side

### gusset-angle

L angle stiffened by a triangular gusset in the middle.

- STL: 278 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [2.5, 37.778, 0.0]), rebuilt → original 0.0000 mm (at [0.0, 40.0, -0.0])
- Volume 24750.00 → 24750.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 11 plane; rebuilt 11 plane
- Features: original 2 extrude; rebuilt Base, Extrude 2, Extrude 3
- Dimensions: angle_length 60 → **not found**; leg 40 → **not found**; thickness 5 → extrude_2_height; gusset_thickness 5 → extrude_2_height
- Flex test: 3/3 ok

### cross-plate

plus-shaped plate with rounded inside corners and a hole in each arm.

- STL: 8370 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [1.503, 32.593, 0.156]), rebuilt → original 0.0000 mm (at [1.503, 32.593, 0.156])
- Volume 19034.18 → 19034.18 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 14 plane; rebuilt 8 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 1 hole, 1 pattern; rebuilt Base, Fillet 1, Hole1, CircularPattern1
- Dimensions: arm_length 80 → **not found**; arm_width 24 → **not found**; plate_thickness 6 → base_height; inner_radius 5 → fillet_1_radius; hole_diameter 6 → base_height
- Flex test: 3/3 ok

### washer

flat washer with a chamfered outer top edge.

- STL: 4142 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0082 mm (at [3.131, 1.05, -5.696]), rebuilt → original 0.0096 mm (at [6.555, 0.797, -13.492])
- Volume 1710.73 → 1710.73 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 2 cylinder, 2 plane; rebuilt 1 cone, 2 cylinder, 2 plane
- Features: original 1 revolve, 1 chamfer; rebuilt Revolve
- Dimensions: outer_diameter 30 → **not found**; inner_diameter 13 → **not found**; washer_thickness 3 → **not found**; edge_chamfer 0.5 → **not found**

### flatted-spacer

round spacer with two flats across it and a bore.

- STL: 20608 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0090 mm (at [-5.329, -8.462, 1.489]), rebuilt → original 0.0085 mm (at [-7.724, -6.351, 1.722])
- Volume 6935.81 → 6935.81 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 4 plane; rebuilt 3 cylinder, 4 plane
- Features: original 1 extrude, 2 cut, 1 hole; rebuilt Base, Hole1
- Dimensions: spacer_diameter 20 → **not found**; spacer_length 30 → base_height; across_flats 16 → **not found**; bore_diameter 8 → hole_1_diameter
- Flex test: 2/2 ok

### domed-knob

turned knob with a domed top, a grip step and a blind bore underneath.

- STL: 21328 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0008/0.0012/0.0012 mm; 0 residual regions
- Deviation: original → rebuilt 0.0099 mm (at [12.446, 19.949, 3.841]), rebuilt → original 0.0095 mm (at [1.036, 5.517, 2.815])
- Volume 11961.64 → 11960.76 mm³ (-0.0073%), area -0.0037%, bounding box within 0.0012 mm
- Faces: original 3 cylinder, 3 plane, 1 sphere; rebuilt 3 cylinder, 3 plane, 1 sphere
- Features: original 1 revolve, 1 hole; rebuilt Revolve
- Dimensions: knob_diameter 30 → **not found**; grip_height 12 → **not found**; dome_radius 20 → **not found**; stem_diameter 16 → **not found**; bore_diameter 6 → **not found**

### keyed-pulley

turned flat-belt pulley with a hub, a bore and a keyway along the bore.

- STL: 12900 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0461 mm (at [-1.5, 0.094, 4.872]), rebuilt → original 0.6000 mm (at [-0.9, 0.0, 4.918])
- Volume 15134.64 → 15136.10 mm³ (+0.0097%), area +0.8048%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 6 plane; rebuilt 3 cylinder, 8 plane
- Features: original 1 revolve, 1 cut; rebuilt Revolve, X trim 1
- Dimensions: pulley_diameter 40 → **not found**; rim_width 12 → **not found**; hub_diameter 18 → **not found**; hub_length 6 → **not found**; bore_diameter 10 → **not found**; key_width 3 → **not found**
- Notes: 1 outline trim(s) from the X side

### keyed-shaft

round shaft with a keyway milled along its top and chamfered ends.

- STL: 14468 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0099 mm (at [14.737, 6.543, 4.603]), rebuilt → original 0.0096 mm (at [59.0, 6.462, -4.716])
- Volume 11585.37 → 11585.37 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 1 cylinder, 7 plane; rebuilt 2 cone, 1 cylinder, 7 plane
- Features: original 1 extrude, 1 pocket, 2 chamfer; rebuilt Revolve, Z pocket 1
- Dimensions: shaft_diameter 16 → **not found**; shaft_length 60 → **not found**; key_width 5 → **not found**; key_depth 3 → z_pocket_1_depth; key_length 30 → **not found**; end_chamfer 1 → **not found**
- Flex test: 1/1 ok
- Notes: material inside the bore (lugs) was tried as straight extrudes and taken out again: it made the rebuild further from the STL on average (0.0812 mm against 0.0811 mm), so it is not a straight prism / outline trim(s) from the Y side were tried and taken out again: they made the rebuild no closer to the STL / 1 feature(s) from the Z side

### hex-bolt-blank

hex head on a round shank, the shank end chamfered.

- STL: 10064 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0095 mm (at [4.39, 2.393, 30.206]), rebuilt → original 0.0096 mm (at [4.795, 1.416, 15.26])
- Volume 4093.50 → 4093.51 mm³ (+0.0002%), area +0.0002%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 9 plane; rebuilt 1 cone, 1 cylinder, 9 plane
- Features: original 2 extrude, 1 chamfer; rebuilt Base, Extrude 2, Chamfer 1
- Dimensions: across_flats 17 → **not found**; head_height 7 → extrude_2_height; shank_diameter 10 → **not found**; shank_length 30 → base_height; end_chamfer 1 → chamfer_1_distance
- Flex test: 3/3 ok

### flanged-pipe

tube with a flange at each end, each with four bolt holes.

- STL: 35552 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0099 mm (at [-23.742, -18.339, 6.0]), rebuilt → original 0.0099 mm (at [-1.337, -29.97, 0.0])
- Volume 39357.87 → 39357.87 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 plane; rebuilt 12 cylinder, 4 plane
- Features: original 3 extrude, 3 hole, 2 pattern; rebuilt Base, Extrude 2, Extrude 3, Hole1, Hole2, CircularPattern1
- Dimensions: pipe_diameter 30 → **not found**; bore_diameter 24 → hole_1_diameter; pipe_length 60 → **not found**; flange_diameter 60 → **not found**; flange_thickness 6 → extrude_2_height; bolt_hole_diameter 6 → extrude_2_height
- Flex test: 5/5 ok

### funnel

thin-walled turned funnel: a cone of 2 mm wall running into a spout.

- STL: 24086 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0098 mm (at [-3.464, 18.405, 2.0]), rebuilt → original 0.0100 mm (at [-23.771, 50.0, -18.302])
- Volume 7665.49 → 7665.49 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 2 cylinder, 2 plane; rebuilt 2 cone, 2 cylinder, 2 plane
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: mouth_diameter 60 → **not found**; spout_diameter 12 → **not found**; wall 2 → **not found**; cone_height 30 → **not found**; spout_length 20 → **not found**
- Notes: side extrusion(s) from the (0.91, 0.00, 0.42) side were tried and taken out again: they made the rebuild no closer to the STL / (0.91, 0.00, 0.42) trim 5 was tried in a copy and left out: it changes nothing / (0.91, 0.00, 0.42) trim 7 was tried in a copy and left out: it changes nothing / outline trim(s) from the (0.91, 0.00, 0.42) side were tried and taken out again: they made the rebuild no closer to the STL

### round-end-pin

turned pin with hemispherical ends and a retaining groove.

- STL: 20262 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0095 mm (at [-1.328, 19.209, 4.82]), rebuilt → original 0.0095 mm (at [4.82, 18.154, -1.328])
- Volume 3608.64 → 3608.64 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane, 2 sphere; rebuilt 3 cylinder, 2 plane, 2 sphere
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: pin_diameter 10 → **not found**; pin_length 50 → **not found**; groove_width 2 → **not found**; groove_depth 1 → **not found**

### open-box

open-topped box with rounded vertical corners and 2 mm walls.

- STL: 19190 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0086 mm (at [54.866, 2.095, 15.06]), rebuilt → original 0.0088 mm (at [0.254, 4.273, 13.747])
- Volume 15009.49 → 15009.49 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 11 plane; rebuilt 8 cylinder, 11 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Fillet 1, Pocket 1, Fillet 1
- Dimensions: box_length 60 → **not found**; box_width 40 → **not found**; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; wall 2 → **not found**
- Flex test: 4/4 ok

### drafted-boss

plate with a 5 degree drafted round boss and a hole through it.

- STL: 9258 triangles
- Plugin: drafted-boss: FAILED error: step 1 (plugin.run): STL Rebuild does not support this: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 0.0, 1.0], covers 90.8% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 90.8% of the surface; this version needs 70%)
- **Failed:** drafted-boss: FAILED error: step 1 (plugin.run): STL Rebuild does not support this: this version rebuilds parts made by extruding along one direction; the best direction, [0.0, 0.0, 1.0], covers 90.8% of the surface (walls square to it and caps facing along it), and it needs 100%; nor is it turned about one axis, nor made from a few sides (they explain 90.8% of the surface; this version needs 70%)

### chamfered-cube

cube with all twelve edges chamfered.

- STL: 404 triangles
- Plugin:     missing      1.89 mm2, max 0.581 mm at [0.0, 28.0, 28.0], box [0.0, 28.0, 28.0]..[1.0, 29.0, 29.0]
- Deviation: original → rebuilt 0.5807 mm (at [30.0, 2.0, 2.0]), rebuilt → original 0.4932 mm (at [1.074, 1.623, 28.348])
- Volume 26328.00 → 26315.48 mm³ (-0.0475%), area -0.2003%, bounding box within 0.0000 mm
- Faces: original 18 plane; rebuilt 26 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1, Chamfer 2
- Dimensions: cube_size 30 → base_height; edge_chamfer 2 → chamfer_1_distance
- Flex test: 3/4 ok (failed: base_height +10%)

### filleted-cube

cube with all twelve edges rounded.

- STL: 43798 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0053 mm; 0 residual regions
- Deviation: original → rebuilt 0.0099 mm (at [0.875, 29.117, 5.644]), rebuilt → original 0.0099 mm (at [0.891, 24.356, 0.867])
- Volume 26340.85 → 26340.85 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 6 plane, 8 sphere; rebuilt 12 cylinder, 8 other, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1, Round 1
- Dimensions: cube_size 30 → base_height; edge_radius 3 → fillet_1_radius
- Flex test: 2/3 ok (failed: base_height +10%)
- Notes: built from the Z side first / Y trim 1 was tried in a copy and left out: it would not rebuild cleanly ([{"error":"SMLib boolean: operation: solidcore: SmApiBoolean: boolean::topology_intersector::p1::certified_vertex_gaps: imprinting on a face failed: a merged vertex needs tolerance 0.004897286896071405 to cover its certified gaps, which reaches a vertex it does not bound; a tolerance below 0.002408143501315268 fits","feature":9,"name":"Y trim 1"}]) / X trim 1 was tried in a copy and left out: it would not rebuild cleanly ([{"error":"SMLib boolean: operation: solidcore: SmApiBoolean: boolean::topology_intersector::p1::certified_vertex_gaps: imprinting on a face failed: a merged vertex needs tolerance 0.004897556538142307 to cover its certified gaps, which reaches a vertex it does not bound; a tolerance below 0.0024082782341411286 fits","feature":12,"name":"X trim 1"}])

### hinge-leaf

hinge leaf: a plate with a gapped knuckle along one edge and a pin hole through it.

- STL: 23140 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0099 mm (at [44.064, -0.041, 8.0]), rebuilt → original 0.0098 mm (at [3.573, 1.478, 4.256])
- Volume 5733.54 → 5733.54 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 8 plane; rebuilt 4 cylinder, 8 plane
- Features: original 2 extrude, 1 cut, 1 hole; rebuilt Base, Extrude 2, Extrude 3, Hole1
- Dimensions: leaf_length 50 → **not found**; leaf_width 30 → **not found**; leaf_thickness 3 → hole_1_diameter; knuckle_diameter 8 → **not found**; pin_diameter 3 → hole_1_diameter; gap_width 10 → extrude_2_height
- Flex test: 4/4 ok

### bearing-housing

base plate with a round boss lying across it, bored through, and two base holes.

- STL: 13274 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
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
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [4.333, 4.333, 0.0]), rebuilt → original 0.0000 mm (at [4.333, 4.333, 0.0])
- Volume 16384.00 → 16384.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 42 plane; rebuilt 42 plane
- Features: original 1 extrude, 1 pocket, 1 pattern; rebuilt Base
- Dimensions: plate_size 80 → **not found**; plate_thickness 4 → base_height; window_size 16 → **not found**; window_pitch 24 → **not found**
- Flex test: 1/1 ok

### slotted-disc

disc with six radial slots round a centre hole.

- STL: 15590 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0002/0.0006 mm; 0 residual regions
- Deviation: original → rebuilt 0.0096 mm (at [-0.14, -40.0, 1.536]), rebuilt → original 0.0097 mm (at [-16.166, -30.708, 4.305])
- Volume 20839.02 → 20838.69 mm³ (-0.0016%), area -0.0011%, bounding box within 0.0000 mm
- Faces: original 14 cylinder, 14 plane; rebuilt 14 cylinder, 18 plane
- Features: original 1 extrude, 1 cut, 1 pattern, 1 hole; rebuilt Base, Hole1
- Dimensions: disc_diameter 80 → **not found**; disc_thickness 5 → base_height; slot_width 6 → **not found**; slot_length 16 → **not found**; centre_hole 12 → hole_1_diameter
- Flex test: 2/2 ok

### cable-clip

cable clip: a split ring standing on a flat tab with a screw hole.

- STL: 9952 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0097 mm (at [-3.556, 5.526, 14.03]), rebuilt → original 0.0093 mm (at [4.011, 3.048, 13.737])
- Volume 1198.43 → 1198.43 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 2 extrude, 2 cut, 1 hole; rebuilt Base, Hole1
- Dimensions: clip_inner_diameter 10 → base_height; clip_outer_diameter 14 → **not found**; clip_width 10 → base_height; tab_length 30 → **not found**; tab_thickness 2 → **not found**; gap 4 → hole_1_diameter; screw_hole 4 → hole_1_diameter
- Flex test: 2/2 ok
- Notes: built from the Y side first / 1 feature(s) from the Z side

### corner-bracket

three square plates meeting at a corner, a hole in each.

- STL: 6544 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0049 mm (at [26.961, 0.296, 24.457]), rebuilt → original 0.0056 mm (at [26.913, 0.333, 24.717])
- Volume 17004.71 → 17004.71 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 9 plane; rebuilt 3 cylinder, 9 plane
- Features: original 3 extrude, 3 hole; rebuilt Base, Extrude 2, Hole1, Hole2, Hole3
- Dimensions: plate_size 40 → **not found**; plate_thickness 4 → extrude_2_height; hole_diameter 6 → hole_1_diameter
- Flex test: 5/5 ok
- Notes: built from the Y side first / 1 feature(s) from the Z side / 1 feature(s) from the X side

### cross-drilled

round bar with two holes drilled across it at right angles, at different heights.

- STL: 30162 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0094 mm (at [13.38, 6.781, 37.469]), rebuilt → original 0.0095 mm (at [-14.78, 2.561, 7.208])
- Volume 25285.46 → 25285.46 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane; rebuilt 3 cylinder, 2 plane
- Features: original 1 extrude, 2 hole; rebuilt Base, Hole1, Hole2
- Dimensions: bar_diameter 30 → **not found**; bar_length 40 → base_height; cross_hole_diameter 8 → hole_1_diameter
- Flex test: 3/3 ok
- Notes: built from the Z side first / 1 feature(s) from the X side / 1 feature(s) from the Y side

### wedge

wedge block with a sloped top and a hole through its base.

- STL: 3064 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0061 mm (at [42.298, 17.95, 7.488]), rebuilt → original 0.0049 mm (at [42.313, 17.956, 7.451])
- Volume 35597.88 → 35597.88 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole1
- Dimensions: wedge_length 60 → **not found**; wedge_width 30 → base_height; low_height 10 → **not found**; high_height 30 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 3/3 ok
- Notes: built from the Y side first / 1 feature(s) from the Z side

### rect-tube

rectangular tube with rounded corners inside and out.

- STL: 38926 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0088 mm (at [36.264, 3.45, 68.971]), rebuilt → original 0.0088 mm (at [36.264, 21.55, 68.971])
- Volume 23518.14 → 23518.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 10 plane; rebuilt 8 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: tube_width 40 → **not found**; tube_height 25 → **not found**; tube_length 70 → base_height; wall 3 → **not found**; outer_radius 5 → fillet_1_radius
- Flex test: 3/3 ok

### grooved-standoff

turned standoff with a relief groove, chamfered ends and a tapping hole each end.

- STL: 24782 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0098 mm (at [-0.572, 10.0, -2.021]), rebuilt → original 0.0099 mm (at [1.63, 20.0, 1.324])
- Volume 3023.66 → 3023.66 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 6 plane; rebuilt 2 cone, 5 cylinder, 6 plane
- Features: original 1 revolve, 2 chamfer, 2 hole; rebuilt Revolve
- Dimensions: standoff_diameter 12 → **not found**; standoff_length 30 → **not found**; groove_width 2 → **not found**; groove_depth 1 → **not found**; tap_hole 4.2 → **not found**; end_chamfer 0.8 → **not found**

### u-handle

U-shaped handle with rounded inside corners and a screw hole in each foot.

- STL: 6414 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0095 mm (at [74.782, 6.379, 5.0]), rebuilt → original 0.0095 mm (at [74.782, 5.621, 5.0])
- Volume 9107.56 → 9107.56 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 2 hole; rebuilt Base, Extrude 2, Extrude 3, Hole1, RectangularPattern1, Round 1
- Dimensions: handle_span 80 → **not found**; handle_height 30 → **not found**; bar_thickness 6 → base_height; handle_width 12 → **not found**; inner_radius 4 → round_1_radius; screw_hole 4.5 → hole_1_diameter
- Flex test: 6/6 ok

### snap-hook

snap-fit hook: a thin cantilever on a base with a sloped catch at its tip.

- STL: 134 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [0.0, 0.0, 6.0]), rebuilt → original 0.0000 mm (at [1.0, 1.333, 6.0])
- Volume 1536.00 → 1536.00 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 12 plane; rebuilt 12 plane
- Features: original 1 extrude; rebuilt Base
- Dimensions: base_length 20 → **not found**; beam_length 30 → **not found**; beam_thickness 2 → **not found**; hook_depth 2 → **not found**; hook_width 8 → base_height
- Flex test: 1/1 ok

### heat-sink

heat sink: a base plate with eight thin fins.

- STL: 1842 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [3.99, 13.273, 0.0]), rebuilt → original 0.0000 mm (at [6.0, 10.902, 10.248])
- Volume 20800.00 → 20800.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 38 plane; rebuilt 38 plane
- Features: original 2 extrude, 1 pattern; rebuilt Base
- Dimensions: base_length 50 → **not found**; base_width 40 → base_height; base_thickness 4 → **not found**; fin_thickness 2 → **not found**; fin_height 20 → **not found**; fin_pitch 6 → **not found**
- Flex test: 1/1 ok

### sloped-block

block with a large 45 degree chamfer along one top edge and a pocket in one side.

- STL: 142 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [28.74, 31.542, 0.0]), rebuilt → original 0.0000 mm (at [14.627, 25.335, 0.0])
- Volume 66480.00 → 66480.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 plane; rebuilt 12 plane
- Features: original 1 extrude, 1 chamfer, 1 pocket; rebuilt Base, Extrude 2, Extrude 3
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 30 → **not found**; slope 12 → **not found**; pocket_depth 6 → **not found**
- Flex test: 3/3 ok

### round-top-plate

plate with rounded corners and its whole top edge rounded.

- STL: 16742 triangles
- Plugin:     extra       18.16 mm2, max 0.521 mm at [3.438374, 2.075377, 7.348209], box [0.260141, 0.131414, 6.467373]..[7.065842, 6.650887, 7.890109]
- Deviation: original → rebuilt 0.5882 mm (at [76.462, 2.084, 7.41]), rebuilt → original 0.8350 mm (at [75.169, 49.342, 8.0])
- Volume 31351.51 → 31431.58 mm³ (+0.2554%), area +0.8587%, bounding box within 0.0050 mm
- Faces: original 8 cylinder, 4 other, 6 plane; rebuilt 8 cylinder, 7 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Round 1
- Dimensions: plate_length 80 → **not found**; plate_width 50 → **not found**; plate_thickness 8 → base_height; corner_radius 8 → base_height; top_radius 2 → round_1_radius
- Flex test: 3/3 ok
- Notes: 5 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [2.449865, 2.241682, 8.0], [77.65777, 2.342231, 8.0], [77.65777, 47.65277, 8.0], [40.0, 49.995, 8.0], [2.34223, 47.65277, 8.0])

### chamfer-top-block

block with all four top edges chamfered, the vertical edges left sharp.

- STL: 302 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [10.5, 39.333, 18.667]), rebuilt → original 0.0000 mm (at [10.5, 39.333, 18.667])
- Volume 47610.67 → 47610.67 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 plane; rebuilt 10 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; top_chamfer 2 → chamfer_1_distance
- Flex test: 2/2 ok

### filleted-boss

plate with a round boss, a concave fillet round its foot and its top edge rounded.

- STL: 9728 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0094 mm (at [4.991, -8.666, 17.277]), rebuilt → original 0.0093 mm (at [7.812, -6.243, 10.072])
- Volume 26412.55 → 26412.55 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 2 other, 7 plane; rebuilt 1 cylinder, 2 other, 7 plane
- Features: original 2 extrude, 2 fillet; rebuilt Base, Extrude 2, Round 1, Round 2
- Dimensions: plate_size 60 → **not found**; plate_thickness 6 → base_height; boss_diameter 20 → **not found**; boss_height 15 → extrude_2_height; foot_radius 3 → round_1_radius; top_radius 1.5 → round_2_radius
- Flex test: 4/4 ok

### chamfered-holes

plate with four holes, each with its top edge chamfered.

- STL: 15008 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0095 mm (at [58.143, 9.525, 4.566]), rebuilt → original 0.0097 mm (at [51.745, 25.675, 0.424])
- Volume 20737.05 → 20737.05 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 4 cylinder, 6 plane; rebuilt 4 cone, 4 cylinder, 6 plane
- Features: original 1 extrude, 1 hole, 1 pattern, 1 chamfer; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: plate_length 70 → **not found**; plate_width 40 → hole_1_spacing_1; plate_thickness 8 → base_height; hole_diameter 8 → base_height; hole_chamfer 1 → **not found**
- Flex test: 5/5 ok

### two-distance-chamfer

block with one edge chamfered unequally: 6 mm one way, 3 mm the other.

- STL: 120 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [0.0, 30.0, 0.0]), rebuilt → original 0.0000 mm (at [18.408, 27.646, 0.0])
- Volume 37050.00 → 37050.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 7 plane; rebuilt 7 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base
- Dimensions: block_length 50 → base_height; block_width 30 → **not found**; block_height 25 → **not found**; chamfer_a 6 → **not found**; chamfer_b 3 → **not found**
- Flex test: 1/1 ok

### filleted-pocket

block with a pocket whose vertical corners are rounded and whose floor edges are filleted.

- STL: 12204 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [57.294, 39.012, 12.172]), rebuilt → original 0.0000 mm (at [57.294, 39.012, 12.172])
- Volume 55435.12 → 55435.12 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 11 plane; rebuilt 8 cylinder, 4 other, 11 plane
- Features: original 1 extrude, 1 pocket, 2 fillet; rebuilt Base, Pocket 1, Fillet 1, Round 1
- Dimensions: block_length 70 → **not found**; block_width 50 → **not found**; block_height 20 → base_height; pocket_depth 10 → pocket_1_depth; corner_radius 6 → fillet_1_radius; floor_radius 2 → round_1_radius
- Flex test: 4/4 ok

### round-and-chamfer

block with one top edge rounded and the next one chamfered.

- STL: 4676 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [0.928, 3.064, 29.606]), rebuilt → original 0.0000 mm (at [0.928, 3.064, 29.606])
- Volume 59331.75 → 59331.75 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1
- Dimensions: block_length 50 → base_height; block_width 40 → **not found**; block_height 30 → **not found**; edge_radius 5 → fillet_1_radius; edge_chamfer 4 → **not found**
- Flex test: 2/2 ok

### bent-bracket

L bracket bent like sheet: inside bend R4, outside bend R8.

- STL: 5622 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0000 mm (at [11.759, 4.0, 31.007]), rebuilt → original 0.0000 mm (at [11.759, 4.0, 31.007])
- Volume 8810.97 → 8810.97 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 8 plane; rebuilt 2 cylinder, 8 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: bracket_width 30 → base_height; leg 40 → **not found**; thickness 4 → fillet_1_radius; inside_radius 4 → fillet_1_radius; outside_radius 8 → fillet_2_radius
- Flex test: 3/3 ok

### rounded-slot

plate with a through slot whose top edges are rounded.

- STL: 8958 triangles
- Plugin:     extra      142.77 mm2, max 0.439 mm at [50.654682, 25.399797, 7.56066], box [13.990662, 13.949003, 6.949003]..[56.009338, 26.050997, 7.93443]
- Deviation: original → rebuilt 0.4429 mm (at [20.417, 25.443, 7.557]), rebuilt → original 0.6276 mm (at [49.531, 14.999, 8.0])
- Volume 19326.52 → 19368.89 mm³ (+0.2192%), area +0.7922%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 2 other, 8 plane; rebuilt 2 cylinder, 8 plane
- Features: original 1 extrude, 1 cut, 1 fillet; rebuilt Base
- Dimensions: plate_length 70 → **not found**; plate_width 40 → **not found**; plate_thickness 8 → base_height; slot_length 40 → **not found**; slot_width 10 → **not found**; slot_edge_radius 1.5 → **not found**
- Flex test: 1/1 ok
- Notes: 4 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [34.986343, 14.99873, 8.0], [14.971642, 19.999493, 8.0], [34.986342, 25.000256, 8.0], [55.001043, 19.999493, 8.0])

### round-puck

round puck with its top edge rounded and its bottom edge chamfered.

- STL: 19002 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0098 mm (at [16.357, 11.508, 2.812]), rebuilt → original 0.0098 mm (at [-0.012, 20.0, 3.092])
- Volume 18477.14 → 18477.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 1 other, 2 plane; rebuilt 1 cone, 1 cylinder, 1 other, 2 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Round 1, Chamfer 1
- Dimensions: puck_diameter 40 → **not found**; puck_height 15 → base_height; top_radius 3 → round_1_radius; bottom_chamfer 1.5 → chamfer_1_distance
- Flex test: 3/3 ok

### block-round-then-chamfer

block with its vertical edges rounded R5, then its top outline chamfered 2 round the rounds.

- STL: 8532 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0033 mm (at [1.746, 38.796, 6.785]), rebuilt → original 0.0033 mm (at [1.821, 38.859, 6.724])
- Volume 47196.34 → 47196.34 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 4 cylinder, 10 plane; rebuilt 4 cone, 4 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; corner_radius 5 → fillet_1_radius; top_chamfer 2 → chamfer_1_distance
- Flex test: 3/3 ok

### block-chamfer-then-round

block with its top edges chamfered 2, then its vertical edges rounded R5 (B1 in the other order).

- STL: 7542 triangles
- Plugin:     missing    452.43 mm2, max 1.036 mm at [1.464466, 38.535534, 19.464466], box [0.0, 0.0, 17.62295]..[60.0, 40.0, 20.0]
- Deviation: original → rebuilt 1.0386 mm (at [58.536, 1.464, 19.464]), rebuilt → original 0.8431 mm (at [2.098, 37.938, 18.87])
- Volume 47214.71 → 47169.34 mm³ (-0.0961%), area -0.3749%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 10 plane; rebuilt 8 cone, 4 cylinder, 14 plane
- Features: original 1 extrude, 1 chamfer, 1 fillet; rebuilt Base, Fillet 1, Chamfer 1, Chamfer 2
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; corner_radius 5 → fillet_1_radius; top_chamfer 2 → chamfer_1_distance
- Flex test: 5/5 ok

### block-all-round

block with every edge rounded R3, rolling-ball spheres at the corners.

- STL: 45234 triangles
- Plugin:     extra        6.97 mm2, max 0.546 mm at [1.264664, 28.735336, 18.725462], box [0.14546, 27.556276, 17.579254]..[2.445531, 29.85454, 19.867977]
- Deviation: original → rebuilt 0.5349 mm (at [38.742, 1.257, 18.705]), rebuilt → original 0.6768 mm (at [39.121, 0.879, 19.121])
- Volume 23340.85 → 23354.28 mm³ (+0.0575%), area +0.2842%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 6 plane, 8 sphere; rebuilt 12 cylinder, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1, X trim 1, Y trim 1
- Dimensions: block_length 40 → **not found**; block_width 30 → **not found**; block_height 20 → base_height; edge_radius 3 → fillet_1_radius
- Flex test: 1/2 ok (failed: fillet_1_radius +10%)
- Notes: built from the Z side first / 1 outline trim(s) from the X side / 1 outline trim(s) from the Y side

### block-all-chamfer

block with every edge chamfered 2, a small triangle at each corner.

- STL: 508 triangles
- Plugin:     missing      1.89 mm2, max 0.581 mm at [1.0, 29.0, 1.0], box [1.0, 28.0, 0.0]..[2.0, 29.0, 1.0]
- Deviation: original → rebuilt 0.5807 mm (at [38.0, 2.0, 20.0]), rebuilt → original 0.4932 mm (at [38.377, 1.652, 1.074])
- Volume 23328.00 → 23315.48 mm³ (-0.0536%), area -0.2087%, bounding box within 0.0000 mm
- Faces: original 18 plane; rebuilt 26 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1, Chamfer 2
- Dimensions: block_length 40 → **not found**; block_width 30 → **not found**; block_height 20 → base_height; edge_chamfer 2 → chamfer_1_distance
- Flex test: 4/4 ok

### block-three-blends

block with vertical edges R6, its top outline rounded R3 and its bottom outline chamfered 1.5.

- STL: 16320 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0008 mm (at [54.529, 38.607, 0.14]), rebuilt → original 0.0007 mm (at [54.662, 38.598, 0.149])
- Volume 46813.81 → 46813.81 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 8 cylinder, 4 other, 10 plane; rebuilt 4 cone, 8 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 chamfer; rebuilt Base, Fillet 1, Round 1, Chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; corner_radius 6 → fillet_1_radius; top_radius 3 → round_1_radius; bottom_chamfer 1.5 → chamfer_1_distance
- Flex test: 4/4 ok

### block-setback-corners

block with every edge rounded R3 and its corners set back 6 with curvature-continuous patches.

- STL: 43734 triangles
- Plugin:     extra       17.03 mm2, max 0.649 mm at [1.270519, 28.592173, 18.520884], box [0.066487, 26.463316, 16.507761]..[3.493087, 29.938808, 19.941034]
- Deviation: original → rebuilt 0.7074 mm (at [38.598, 28.644, 18.597]), rebuilt → original 1.2230 mm (at [35.388, 0.0, 0.0])
- Volume 23320.35 → 23356.59 mm³ (+0.1554%), area +1.2191%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 8 other, 6 plane; rebuilt 20 cylinder, 22 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1, X trim 1, X trim 2, Y trim 1, Y trim 2
- Dimensions: block_length 40 → **not found**; block_width 30 → **not found**; block_height 20 → base_height; edge_radius 3 → fillet_1_radius; setback 6 → **not found**
- Flex test: 1/2 ok (failed: fillet_1_radius +10%)
- Notes: built from the Z side first / 2 outline trim(s) from the X side / 2 outline trim(s) from the Y side / 24 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [35.38814, 28.5, 20.0], [35.388141, 1.499999, 20.0], [35.38814, 28.5, 0.0], [35.38814, 1.5, 0.0], [35.462885, 0.0, 20.0], …)

### block-variable-round

block with one top edge rounded with a radius running from 2 to 6.

- STL: 3734 triangles
- Plugin:     extra      272.85 mm2, max 1.082 mm at [58.822372, 1.245107, 17.714548], box [0.0, 0.016448, 14.955866]..[59.665203, 5.044241, 19.983551]
- Deviation: original → rebuilt 1.1080 mm (at [58.545, 2.442, 18.875]), rebuilt → original 1.2087 mm (at [60.0, 0.0, 18.0])
- Volume 47777.14 → 47880.00 mm³ (+0.2153%), area +0.4274%, bounding box within 0.0000 mm
- Faces: original 1 other, 6 plane; rebuilt 7 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; start_radius 2 → chamfer_1_distance; end_radius 6 → **not found**
- Flex test: 2/2 ok

### pocket-floor-and-rim

plate with a rounded-rectangle pocket, its floor edges filleted R2 and its rim chamfered 1.

- STL: 8402 triangles
- Plugin:     missing    262.26 mm2, max 0.586 mm at [56.488621, 44.155632, 4.585786], box [20.055376, 15.055376, 4.055376]..[59.944626, 44.944626, 5.554477]
- Deviation: original → rebuilt 0.5898 mm (at [22.262, 43.455, 4.59]), rebuilt → original 0.8369 mm (at [28.753, 15.0, 4.0])
- Volume 40972.40 → 40862.09 mm³ (-0.2692%), area +0.8814%, bounding box within 0.0000 mm
- Faces: original 4 cone, 8 cylinder, 4 other, 15 plane; rebuilt 4 cone, 4 cylinder, 17 plane
- Features: original 1 extrude, 1 pocket, 2 fillet, 1 chamfer; rebuilt Base, Pocket 1, Fillet 1, Chamfer 1
- Dimensions: plate_length 80 → **not found**; plate_width 60 → **not found**; plate_thickness 10 → base_height; pocket_length 40 → **not found**; pocket_width 30 → **not found**; pocket_depth 6 → pocket_1_depth; corner_radius 5 → fillet_1_radius; floor_radius 2 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: 3 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [21.527944, 16.404899, 10.0], [20.002888, 19.915049, 10.0], [21.527944, 16.404899, 4.0]) / the R2 round on 11 edge(s) could not be made: not supported yet: the fillet is larger than the faces beside its edges allow (a picked edge continues tangentially into the edge at (40.000, 45.000, 10.000), which is not blended with it, and the blend cannot end there: with tangent propagation on, tangent_chain: true, its tangent chain is blended as one)

### boss-fillet-chamfer

plate with a round boss, a fillet R3 at its foot and its top edge chamfered 1.

- STL: 5490 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0090 mm (at [2.75, 9.614, 15.609]), rebuilt → original 0.0093 mm (at [-2.77, 9.609, 10.209])
- Volume 25469.03 → 25469.03 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 1 other, 7 plane; rebuilt 1 cone, 1 cylinder, 1 other, 7 plane
- Features: original 2 extrude, 1 fillet, 1 chamfer; rebuilt Base, Extrude 2, Round 1, Chamfer 1
- Dimensions: plate_size 60 → **not found**; plate_thickness 6 → base_height; boss_diameter 20 → **not found**; boss_height 12 → extrude_2_height; foot_radius 3 → round_1_radius; top_chamfer 1 → chamfer_1_distance
- Flex test: 4/4 ok

### turned-pin-blends

turned pin: a Ø12 shank and Ø18 head, both ends chamfered 1, the shoulder filleted R1, a groove with R0.5 corners.

- STL: 23746 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0097 mm (at [8.917, 40.0, -1.221]), rebuilt → original 0.0097 mm (at [-1.221, 49.0, 8.917])
- Volume 6931.72 → 6931.72 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 5 plane; rebuilt 2 cone, 4 cylinder, 3 other, 5 plane
- Features: original 1 revolve, 2 chamfer, 2 fillet; rebuilt Revolve, Fillet 1, Fillet 2
- Dimensions: shank_diameter 12 → **not found**; head_diameter 18 → **not found**; shank_length 40 → **not found**; head_length 10 → **not found**; groove_depth 1 → fillet_2_radius; groove_width 3 → **not found**; end_chamfer 1 → fillet_2_radius; shoulder_radius 1 → fillet_2_radius; groove_radius 0.5 → fillet_1_radius
- Flex test: 2/2 ok
- Notes: side extrusion(s) from the (0.66, 0.00, 0.75) side were tried and taken out again: they made the rebuild no closer to the STL / the (0.60, 0.00, 0.80) side was not read: the section of slab 3 does not close

### l-bracket-blends

L bracket with its inside bend filleted R4 and outside rounded R8, two holes in the base chamfered 0.5.

- STL: 9214 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0097 mm (at [2.68, 8.694, 2.025]), rebuilt → original 0.0096 mm (at [0.425, 40.0, 5.426])
- Volume 24203.70 → 24203.70 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 8 plane; rebuilt 2 cone, 4 cylinder, 8 plane
- Features: original 2 extrude, 2 fillet, 2 hole, 1 chamfer; rebuilt Base, Fillet 1, Fillet 2, Hole1, RectangularPattern1
- Dimensions: base_length 60 → **not found**; bracket_width 40 → base_height; thickness 6 → hole_1_diameter; upright_height 50 → **not found**; inside_radius 4 → fillet_1_radius; outside_radius 8 → fillet_2_radius; hole_diameter 6 → hole_1_diameter; hole_chamfer 0.5 → **not found**
- Flex test: 6/6 ok
- Notes: built from the Y side first / 2 feature(s) from the Z side

### slot-round-and-chamfer

plate with a through slot, the slot's top edge rounded R1.5 and its bottom edge chamfered 0.5.

- STL: 7418 triangles
- Plugin:     extra       20.62 mm2, max 0.439 mm at [47.955269, 23.312721, 7.56066], box [45.109715, 14.917556, 6.940716]..[50.009609, 25.036896, 7.942099]
- Deviation: original → rebuilt 0.4426 mm (at [45.792, 24.369, 7.556]), rebuilt → original 0.6293 mm (at [47.521, 23.105, 8.0])
- Volume 20677.14 → 20688.03 mm³ (+0.0527%), area +0.1941%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 10 plane; rebuilt 4 cone, 4 cylinder, 16 plane
- Features: original 1 extrude, 1 cut, 1 fillet, 1 chamfer; rebuilt Base, Round 1, Chamfer 3, Chamfer 4
- Dimensions: plate_length 70 → **not found**; plate_width 40 → **not found**; plate_thickness 8 → base_height; slot_length 28 → **not found**; slot_width 8 → base_height; slot_round 1.5 → round_1_radius; slot_chamfer 0.5 → chamfer_3_distance
- Flex test: 5/5 ok
- Notes: the 0.6 mm chamfer on 1 edge(s) could not be made: not supported yet: the chamfer is larger than the faces beside its edges allow; the largest that fits is 0.809 times the distances given / the 0.7 mm chamfer on 1 edge(s) could not be made: not supported yet: the chamfer is larger than the faces beside its edges allow; the largest that fits is 0.78 times the distances given / the 0.232 mm chamfer on 1 edge(s) could not be made: no scale of its sizes tried builds (18 tried, down to 0.001 times): SMLib chamfer: operation: the blend failed (status 1007): invalid_input: the chamfer size is not one the edge can take (sizes and setbacks finite and positive, distances that do not fold, faces that make a wedge, on a knife edge two equal distances) (tangent propagation blended the picked edges' tangent chain with them; with it off, tangent_chain: false, only the picked edges are blended)

### star-plate-blends

five-point star plate, its vertical corners R2 (convex and concave) and its top edge R1 all round.

- STL: 20608 triangles
- Plugin:     extra        1.89 mm2, max 0.293 mm at [-0.734763, -15.087575, 7.707107], box [-1.099002, -15.333017, 7.326914]..[1.099002, -14.586717, 7.947752]
- Deviation: original → rebuilt 0.2957 mm (at [9.996, 11.665, 7.704]), rebuilt → original 0.4205 mm (at [16.859, -21.291, 8.0])
- Volume 10402.24 → 10426.05 mm³ (+0.2289%), area +1.2569%, bounding box within 0.0016 mm
- Faces: original 20 cylinder, 10 other, 12 plane; rebuilt 14 cylinder, 1 other, 16 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Round 1
- Dimensions: outer_radius 30 → **not found**; inner_radius 15 → **not found**; plate_thickness 8 → base_height; corner_radius 2 → fillet_1_radius; top_radius 1 → round_1_radius
- Flex test: 3/3 ok
- Notes: 14 edge(s) off the STL along the caps could not be measured as rounds or chamfers (first: [-17.188556, 10.918297, 8.0], [-26.1343, 8.49162, 8.0], [-20.323089, 1.270203, 8.0], [-14.511872, -4.715208, 8.0], [-15.695534, -12.97359, 8.0], …) / the 0.37 mm chamfer on 1 edge(s) could not be made: not supported yet: the chamfer is larger than the faces beside its edges allow; the largest that fits is 0.823 times the distances given

### angle-chamfer

block with one top edge chamfered 4 mm at 30 degrees.

- STL: 146 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0005/0.0005 mm; 0 residual regions
- Deviation: original → rebuilt 0.0005 mm (at [0.0, 0.0, 22.691]), rebuilt → original 0.0003 mm (at [16.667, 1.333, 23.46])
- Volume 37269.06 → 37269.00 mm³ (-0.0002%), area -0.0003%, bounding box within 0.0000 mm
- Faces: original 7 plane; rebuilt 7 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base
- Dimensions: block_length 50 → base_height; block_width 30 → **not found**; block_height 25 → **not found**; chamfer_distance 4 → **not found**; chamfer_angle 30 → **not found**
- Flex test: 1/1 ok

### hex-cone-chamfer

hex prism 20 across flats whose top corners are turned off by a 30 degree cone, as a nut's are.

- STL: 5848 triangles
- Plugin:     extra        1.94 mm2, max 0.447 mm at [-5.609889, -9.19769, 14.553418], box [-6.350412, -9.77001, 14.394348]..[-3.326459, -8.329392, 14.825283]
- Deviation: original → rebuilt 0.5216 mm (at [-10.9, 0.0, 14.478]), rebuilt → original 0.7760 mm (at [-11.55, -0.0, 15.0])
- Volume 5187.47 → 5197.05 mm³ (+0.1847%), area +0.9585%, bounding box within 0.0030 mm
- Faces: original 6 cone, 8 plane; rebuilt 8 plane
- Features: original 1 extrude, 1 revolve; rebuilt Base
- Dimensions: across_flats 20 → **not found**; prism_height 15 → base_height; chamfer_angle 30 → **not found**
- Flex test: 1/1 ok

### ridge-round

prism with a roof-shaped section (slopes of 30 degrees), its 120 degree ridge rounded R2.

- STL: 3380 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0025/0.0028/0.0028 mm; 0 residual regions
- Deviation: original → rebuilt 0.0033 mm (at [20.295, 21.213, 48.87]), rebuilt → original 0.0035 mm (at [20.356, 21.209, 48.669])
- Volume 31536.25 → 31539.24 mm³ (+0.0095%), area +0.0040%, bounding box within 0.0028 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: prism_length 50 → base_height; prism_width 40 → **not found**; wall_height 10 → **not found**; roof_slope 30 → **not found**; ridge_radius 2 → fillet_1_radius
- Flex test: 2/2 ok

### t-slot-inside-rounds

block with a T-slot along it, the four inside corners of the slot's head filleted R1.

- STL: 12906 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0059 mm (at [16.657, 0.551, 10.067]), rebuilt → original 0.0059 mm (at [16.067, 39.449, 10.657])
- Volume 56034.34 → 56034.34 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 2 cut, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 60 → **not found**; block_width 40 → base_height; block_height 30 → **not found**; neck_width 12 → **not found**; head_width 28 → **not found**; inside_radius 1 → fillet_1_radius
- Flex test: 2/2 ok

### patterned-filleted-bosses

plate with four round bosses, each with a foot fillet R1, the boss and its fillet patterned 2 x 2.

- STL: 14876 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0094 mm (at [12.596, 49.384, 7.389]), rebuilt → original 0.0094 mm (at [12.024, 10.982, 12.833])
- Volume 31341.45 → 31341.45 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 4 other, 10 plane; rebuilt 4 cylinder, 4 other, 10 plane
- Features: original 2 extrude, 1 fillet, 1 pattern; rebuilt Base, Extrude 2, Round 1
- Dimensions: plate_length 80 → **not found**; plate_width 60 → **not found**; plate_thickness 6 → base_height; boss_diameter 10 → **not found**; boss_height 8 → extrude_2_height; foot_radius 1 → round_1_radius; pitch_x 50 → **not found**; pitch_y 30 → **not found**
- Flex test: 3/3 ok

### alternating-top-edges

block whose two long top edges are rounded R3 and two short top edges chamfered 3.

- STL: 5550 triangles
- Plugin:     missing     78.28 mm2, max 2.121 mm at [60.0, 40.0, 16.46875], box [57.079372, 37.254395, 0.0]..[60.0, 40.0, 19.920628]
- Deviation: original → rebuilt 2.1213 mm (at [0.0, 40.0, 15.938]), rebuilt → original 1.5000 mm (at [1.5, 1.5, 11.51])
- Volume 47426.23 → 47099.68 mm³ (-0.6885%), area -1.8607%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 8 plane; rebuilt 4 cone, 2 cylinder, 12 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Round 1, Chamfer 1
- Dimensions: block_length 60 → **not found**; block_width 40 → **not found**; block_height 20 → base_height; edge_radius 3 → round_1_radius; edge_chamfer 3 → round_1_radius
- Flex test: 2/3 ok (failed: chamfer_1_distance +10%)

### cover-block

Part F1's cover: block with vertical edges R6, top outline chamfered 1.5, bottom outline R1, four M6 clearance holes chamfered 0.5.

- STL: 36962 triangles
- Plugin:     beyond tolerance 0.00% of STL vertices; p50/p95/p99 0.0000/0.0000/0.0000 mm; 0 residual regions
- Deviation: original → rebuilt 0.0091 mm (at [-31.103, -18.11, 18.251]), rebuilt → original 0.0096 mm (at [27.828, 12.515, 1.783])
- Volume 76303.44 → 76303.44 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cone, 12 cylinder, 4 other, 10 plane; rebuilt 8 cone, 12 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer; rebuilt Base, Fillet 1, Hole1, RectangularPattern1, Round 1, Chamfer 1
- Dimensions: plate_length 80 → **not found**; plate_width 50 → **not found**; plate_height 20 → base_height; corner_radius 6 → fillet_1_radius; hole_pitch_x 60 → hole_1_spacing_1; hole_pitch_y 30 → hole_1_spacing_2; top_chamfer 1.5 → chamfer_1_distance; bottom_round 1 → round_1_radius; hole_chamfer 0.5 → **not found**
- Flex test: 8/8 ok

