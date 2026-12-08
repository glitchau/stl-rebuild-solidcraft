# Golden parts: rebuilt against the original

96 parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.01 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

## Gates (DESIGN.md §7)

| Gate | Measure | Target | Result |
|---|---|---|---|
| G1 | No retired feature kinds (slab, section, trim, addition) | None, ever | **holds**: 96 of 96 parts |
| G2 | Tree similarity (mean Jaccard of feature kinds) | 0.85 (M1a: 0.8 on the 74 built by extrusion) | 0.802 built by extrusion; 0.677 all |
| G3 | Features at most 1.5 times the original's | Every part | 94 of 96 |
| G4 | Geometry: no gap and a match, or with gaps no extra material | Every part | 85 of 96 |
| G5 | Named key dimensions recovered | 70% | 71.4% |
| G6 | Sketches fully defined | All | 96 of 96 parts |
| G7 | Flex test passes | All | 87 of 96 parts |

Parts with gaps: 25; failed runs: 0.

## The set in numbers

| Measure | Value |
|---|---|
| Match | 71 of 96 |
| Tree similarity (mean Jaccard of feature kinds) | 0.677 |
| Trees the same mix of kinds | 41 of 96 |
| Named dimensions recovered (mean per part) | 71.4% |
| Sketches at 0 degrees of freedom | 142 of 142 (100.0%) |
| Flex test (+10% per parameter) passing | 436 of 452 (96.5%) |
| Slab fallback used | 0 |
| Share of STL vertices beyond tolerance (mean, plugin's check) | 9.697% |
| Share of STL surface beyond tolerance (mean; worst) | 5.651%; 91.270% |
| p95 deviation (mean, plugin's check) | 2.7763 mm |

Tree: the Jaccard index of feature kinds, original against rebuilt. Dof 0: sketches fully
constrained. Beyond: the share of the STL's vertices beyond tolerance in the plugin's check;
Area: the share of its surface beyond tolerance, over every residual region.

| Part | G1 | G2 tree | G3 | G4 | Gaps | Shape match | Plugin's verdict | Max deviation | Volume | Features (original → rebuilt) | Dimensions recovered | Dof 0 | Flex | Area | Time |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| mount-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0000% | 1 extrude, 1 fillet, 2 hole, 1 pattern → 1 extrude, 2 hole, 1 pattern, 1 fillet | 6/7 | 1/1 | 8/8 | 0.00% | 3.6 s |
| l-bracket | yes | 0.67 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | -0.0000% | 1 extrude, 1 fillet, 4 hole → 1 extrude, 2 hole, 1 fillet | 4/7 | 1/1 | 4/4 | 0.00% | 2.1 s |
| flanged-bushing | yes | 0.43 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 1 revolve, 1 chamfer, 1 hole, 1 pattern → 2 extrude, 2 hole, 1 pattern, 1 chamfer | 7/7 | 2/2 | 7/7 | 0.00% | 3.0 s |
| v-pulley | yes | 0.00 | **no** | yes | 1 | differs | outside tolerance | 12.0000 mm | -72.0179% | 1 revolve → 2 extrude, 1 hole | 5/6 | 2/2 | 5/5 | 62.51% | 2.1 s |
| stepped-shaft | yes | 0.29 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 1 revolve, 2 chamfer, 1 fillet → 3 extrude, 1 fillet, 1 chamfer | 8/8 | 3/3 | 8/8 | 0.00% | 2.4 s |
| pillow-block | yes | 0.75 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 1 extrude, 3 hole → 1 extrude, 2 hole | 3/8 | 1/1 | 3/3 | 0.00% | 2.0 s |
| clamp-block | yes | 0.60 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 2 extrude, 2 hole, 1 chamfer → 1 extrude, 1 hole, 1 chamfer | 5/9 | 1/1 | 5/5 | 0.00% | 2.5 s |
| hex-standoff | yes | 0.75 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 1 extrude, 1 hole, 2 chamfer → 1 extrude, 1 hole, 1 chamfer | 3/4 | 1/1 | 3/3 | 0.00% | 1.9 s |
| slotted-link | yes | 0.40 | yes | yes | 0 | **match** | within tolerance | 0.0085 mm | +0.0000% | 2 extrude, 2 hole → 1 extrude, 1 cut, 1 hole | 3/6 | 2/2 | 2/2 | 0.00% | 1.7 s |
| enclosure-lid | yes | 0.43 | yes | **no** | 2 | differs | outside tolerance | 13.0000 mm | +290.0918% | 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole → 1 extrude, 1 hole, 1 fillet | 5/7 | 1/1 | 6/6 | 39.22% | 2.6 s |
| u-channel | yes | 0.62 | yes | yes | 0 | **match** | within tolerance | 0.0087 mm | +0.0000% | 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern → 1 extrude, 2 cut, 1 hole, 1 pattern, 1 fillet | 8/9 | 3/3 | 6/6 | 0.00% | 3.6 s |
| ribbed-tray | yes | 0.29 | yes | yes | 3 | differs | outside tolerance | 14.0281 mm | +13.1693% | 4 extrude, 1 cut → 1 extrude, 3 cut | 3/6 | 4/4 | 8/8 | 0.00% | 1.8 s |
| rail-frame | yes | 0.22 | yes | yes | 4 | differs | outside tolerance | 3.0000 mm | -3.8698% | 3 extrude, 3 rail, 1 window → 1 extrude, 3 cut | 4/8 | 4/4 | 8/9 | 4.79% | 3.1 s |
| arch-rack | yes | 0.12 | yes | yes | 3 | differs | outside tolerance | 47.6149 mm | -16.5267% | 3 extrude, 6 post, 3 rail → 2 extrude, 3 cut, 1 pattern | 5/7 | 5/5 | 12/12 | 21.76% | 4.4 s |
| star-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | -0.0000% | 1 extrude, 1 hole → 1 extrude, 1 hole | 2/4 | 1/1 | 2/2 | 0.00% | 1.5 s |
| keyhole-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0088 mm | -0.0000% | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 cut, 1 fillet | 5/6 | 2/2 | 4/4 | 0.00% | 1.8 s |
| countersunk-strip | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 countersunk hole, 1 pattern → 1 extrude, 1 hole, 1 pattern | 6/6 | 1/1 | 6/6 | 0.00% | 3.2 s |
| pocket-island | yes | 0.67 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 pocket, 1 boss → 1 extrude, 1 cut | 4/5 | 2/2 | 6/6 | 0.00% | 1.6 s |
| stepped-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude → 1 extrude | 1/3 | 1/1 | 1/1 | 0.00% | 1.3 s |
| t-slot-block | yes | 0.50 | yes | yes | 0 | **match** | within tolerance | 0.0083 mm | -0.0000% | 1 extrude, 1 cut, 2 hole → 1 extrude, 1 hole | 2/6 | 1/1 | 3/3 | 0.00% | 1.8 s |
| dovetail-slide | yes | 0.67 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 hole → 1 extrude, 1 hole | 2/5 | 1/1 | 2/2 | 0.00% | 1.8 s |
| gusset-angle | yes | 0.25 | yes | yes | 1 | differs | outside tolerance | 15.0000 mm | -9.0909% | 2 extrude → 1 extrude, 2 cut | 1/4 | 3/3 | 3/3 | 3.27% | 1.4 s |
| cross-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0000% | 1 extrude, 1 fillet, 1 hole, 1 pattern → 1 extrude, 1 hole, 1 pattern, 1 fillet | 3/5 | 1/1 | 3/3 | 0.00% | 2.2 s |
| washer | yes | 0.25 | yes | yes | 0 | **match** | within tolerance | 0.0092 mm | +0.0000% | 1 revolve, 1 chamfer → 1 extrude, 1 hole, 1 chamfer | 4/4 | 1/1 | 4/4 | 0.00% | 1.8 s |
| flatted-spacer | yes | 0.50 | yes | yes | 0 | **match** | within tolerance | 0.0090 mm | +0.0000% | 1 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 2/4 | 1/1 | 2/2 | 0.00% | 2.0 s |
| domed-knob | yes | 0.25 | yes | yes | 1 | differs | outside tolerance | 6.7712 mm | -21.3659% | 1 revolve, 1 hole → 2 extrude, 1 hole | 4/5 | 2/2 | 6/6 | 25.83% | 2.1 s |
| keyed-pulley | yes | 0.25 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 revolve, 1 cut → 2 extrude, 1 cut | 4/6 | 3/3 | 4/4 | 0.00% | 1.9 s |
| keyed-shaft | yes | 0.75 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 extrude, 1 pocket, 2 chamfer → 1 extrude, 1 cut, 1 chamfer | 6/6 | 2/2 | 6/6 | 0.00% | 2.1 s |
| hex-bolt-blank | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | +0.0000% | 2 extrude, 1 chamfer → 2 extrude, 1 chamfer | 4/5 | 2/2 | 4/4 | 0.00% | 1.9 s |
| flanged-pipe | yes | 0.50 | yes | yes | 1 | differs | outside tolerance | 54.0000 mm | -65.5172% | 3 extrude, 3 hole, 2 pattern → 1 extrude, 2 hole, 1 pattern | 5/6 | 1/1 | 4/4 | 69.28% | 2.7 s |
| funnel | yes | 0.00 | yes | **no** | 2 | differs | outside tolerance | 38.4238 mm | -70.4918% | 1 revolve → 1 extrude | 2/5 | 1/1 | 2/2 | 91.27% | 2.1 s |
| round-end-pin | yes | 0.00 | yes | yes | 2 | differs | outside tolerance | 12.0000 mm | -28.1776% | 1 revolve → 1 extrude | 1/4 | 1/1 | 2/2 | 33.30% | 1.6 s |
| open-box | yes | 0.40 | yes | yes | 0 | **match** | within tolerance | 0.0088 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell → 1 extrude, 1 cut, 2 fillet | 4/5 | 2/2 | 6/8 | 0.00% | 3.3 s |
| drafted-boss | yes | 0.33 | yes | yes | 2 | differs | outside tolerance | 15.0000 mm | -14.7554% | 2 extrude, 1 hole → 1 extrude | 3/6 | 1/1 | 3/3 | 15.91% | 1.5 s |
| chamfered-cube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 2/2 | 1/1 | 4/4 | 0.00% | 1.5 s |
| filleted-cube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/2 | 1/1 | 4/4 | 0.00% | 3.0 s |
| hinge-leaf | yes | 0.75 | yes | **no** | 1 | differs | outside tolerance | 5.0000 mm | +3.7670% | 2 extrude, 1 cut, 1 hole → 1 extrude, 1 cut, 1 hole | 4/6 | 2/2 | 5/5 | 0.63% | 2.4 s |
| bearing-housing | yes | 0.60 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 2 extrude, 3 hole → 1 extrude, 2 hole | 4/7 | 1/1 | 3/3 | 0.00% | 2.1 s |
| lattice-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 pocket, 1 pattern → 1 extrude, 1 cut, 1 pattern | 4/4 | 2/2 | 7/7 | 0.00% | 1.8 s |
| slotted-disc | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | +0.0000% | 1 extrude, 1 cut, 1 pattern, 1 hole → 1 extrude, 1 cut, 1 pattern, 1 hole | 3/5 | 2/2 | 3/3 | 0.00% | 2.3 s |
| cable-clip | yes | 0.40 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 4/7 | 1/1 | 2/2 | 0.00% | 1.8 s |
| corner-bracket | yes | 0.57 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 3 extrude, 3 hole → 1 extrude, 1 cut, 3 hole | 2/3 | 2/2 | 9/9 | 0.00% | 2.4 s |
| cross-drilled | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 2 hole → 1 extrude, 2 hole | 3/3 | 1/1 | 4/4 | 0.00% | 3.0 s |
| wedge | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 hole → 1 extrude, 1 hole | 3/5 | 1/1 | 3/3 | 0.00% | 1.6 s |
| rect-tube | yes | 0.40 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell → 1 extrude, 1 cut, 2 fillet | 4/5 | 2/2 | 6/7 | 0.00% | 3.3 s |
| grooved-standoff | yes | 0.17 | yes | **no** | 3 | differs | outside tolerance | 10.0000 mm | -25.5730% | 1 revolve, 2 chamfer, 2 hole → 1 extrude, 1 chamfer | 2/6 | 1/1 | 3/3 | 45.37% | 2.2 s |
| u-handle | yes | 0.75 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 fillet, 2 hole → 1 extrude, 1 hole, 1 fillet | 3/6 | 1/1 | 3/3 | 0.00% | 1.8 s |
| snap-hook | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude → 1 extrude | 1/5 | 1/1 | 1/1 | 0.00% | 1.3 s |
| heat-sink | yes | 0.33 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude, 1 pattern → 1 extrude | 1/6 | 1/1 | 1/1 | 0.00% | 1.5 s |
| sloped-block | yes | 0.67 | yes | **no** | 1 | differs | outside tolerance | 6.0000 mm | +1.8051% | 1 extrude, 1 chamfer, 1 pocket → 1 extrude, 1 chamfer | 4/5 | 1/1 | 4/4 | 3.02% | 1.4 s |
| round-top-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0075 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 5/5 | 1/1 | 3/5 | 0.00% | 2.4 s |
| chamfer-top-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 4/4 | 1/1 | 4/4 | 0.00% | 1.4 s |
| filleted-boss | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 2 fillet → 2 extrude, 2 fillet | 6/6 | 2/2 | 7/7 | 0.00% | 2.2 s |
| chamfered-holes | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 hole, 1 pattern, 1 chamfer → 1 extrude, 1 hole, 1 pattern, 1 chamfer | 5/5 | 1/1 | 7/7 | 0.00% | 3.2 s |
| two-distance-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 1.4 s |
| filleted-pocket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 pocket, 2 fillet → 1 extrude, 1 cut, 2 fillet | 6/6 | 2/2 | 8/8 | 0.00% | 3.6 s |
| round-and-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 1.7 s |
| bent-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 4/5 | 1/1 | 3/3 | 0.00% | 1.8 s |
| rounded-slot | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0063 mm | -0.0000% | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 cut, 1 fillet | 5/6 | 2/2 | 4/4 | 0.00% | 2.0 s |
| round-puck | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 4/4 | 1/1 | 4/4 | 0.00% | 2.1 s |
| block-round-then-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0090 mm | -0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 4/5 | 0.00% | 4.0 s |
| block-chamfer-then-round | yes | 0.60 | **no** | **no** | 0 | differs | outside tolerance | 1.4142 mm | +0.1460% | 1 extrude, 1 chamfer, 1 fillet → 1 extrude, 1 fillet, 3 chamfer | 5/5 | 1/1 | 7/7 | 0.15% | 3.3 s |
| block-all-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 4/4 | 1/1 | 4/4 | 0.00% | 2.9 s |
| block-all-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 4/4 | 1/1 | 4/4 | 0.00% | 1.6 s |
| block-three-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0008 mm | +0.0000% | 1 extrude, 2 fillet, 1 chamfer → 1 extrude, 2 fillet, 1 chamfer | 6/6 | 1/1 | 6/6 | 0.00% | 3.6 s |
| block-setback-corners | yes | 1.00 | yes | **no** | 8 | differs | outside tolerance | 0.2079 mm | +0.0879% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 4/5 | 1/1 | 4/4 | 2.78% | 2.8 s |
| block-variable-round | yes | 1.00 | yes | yes | 1 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 5/5 | 1/1 | 5/5 | 0.00% | 2.1 s |
| pocket-floor-and-rim | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 pocket, 2 fillet, 1 chamfer → 1 extrude, 1 cut, 2 fillet, 1 chamfer | 9/9 | 2/2 | 7/9 | 0.00% | 15.7 s |
| boss-fillet-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0093 mm | -0.0000% | 2 extrude, 1 fillet, 1 chamfer → 2 extrude, 1 fillet, 1 chamfer | 6/6 | 2/2 | 7/7 | 0.00% | 1.9 s |
| turned-pin-blends | yes | 0.29 | yes | yes | 1 | differs | outside tolerance | 17.0000 mm | -26.0343% | 1 revolve, 2 chamfer, 2 fillet → 2 extrude, 1 fillet, 1 chamfer | 6/9 | 2/2 | 6/6 | 29.12% | 2.2 s |
| l-bracket-blends | yes | 0.71 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 extrude, 2 fillet, 2 hole, 1 chamfer → 1 extrude, 1 hole, 2 fillet, 1 chamfer | 6/8 | 1/1 | 5/5 | 0.00% | 2.2 s |
| slot-round-and-chamfer | yes | 1.00 | yes | yes | 1 | **match** | within tolerance | 0.0097 mm | +0.0000% | 1 extrude, 1 cut, 1 fillet, 1 chamfer → 1 extrude, 1 cut, 1 fillet, 1 chamfer | 6/7 | 2/2 | 5/5 | 0.00% | 2.1 s |
| star-plate-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0059 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 3/5 | 1/1 | 3/3 | 0.00% | 3.3 s |
| angle-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0081 mm | +0.0025% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 1.2 s |
| hex-cone-chamfer | yes | 0.00 | yes | yes | 1 | differs | no body | inf mm | -100.0000% | 1 extrude, 1 revolve → - | 0/3 | 0/0 | 0/0 | - | 1.6 s |
| ridge-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0019 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/5 | 1/1 | 2/2 | 0.00% | 1.3 s |
| t-slot-inside-rounds | yes | 0.50 | yes | yes | 0 | **match** | within tolerance | 0.0059 mm | +0.0000% | 1 extrude, 2 cut, 1 fillet → 1 extrude, 1 fillet | 2/6 | 1/1 | 2/2 | 0.00% | 1.7 s |
| patterned-filleted-bosses | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 1 fillet, 1 pattern → 2 extrude, 1 pattern, 1 fillet | 8/8 | 2/2 | 8/8 | 0.00% | 2.7 s |
| alternating-top-edges | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 5/5 | 0.00% | 1.8 s |
| cover-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0083 mm | +0.0000% | 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer → 1 extrude, 1 hole, 1 pattern, 2 fillet, 2 chamfer | 9/9 | 1/1 | 10/10 | 0.00% | 7.9 s |
| drafted-block-foot-fillet | yes | 0.25 | yes | yes | 1 | differs | outside tolerance | 20.0000 mm | -54.7381% | 2 extrude, 1 draft, 1 fillet → 1 extrude | 3/8 | 1/1 | 3/3 | 33.37% | 1.4 s |
| drafted-pocket | yes | 0.33 | yes | **no** | 1 | differs | outside tolerance | 12.0000 mm | +16.8993% | 1 extrude, 1 pocket, 1 draft → 1 extrude | 3/7 | 1/1 | 3/3 | 9.87% | 1.2 s |
| shelled-box | yes | 0.50 | yes | yes | 0 | **match** | within tolerance | 0.0076 mm | +0.0000% | 1 extrude, 2 fillet, 1 shell → 1 extrude, 1 cut, 3 fillet | 6/6 | 2/2 | 7/9 | 0.00% | 4.3 s |
| shelled-box-ribs | yes | 0.33 | yes | yes | 0 | **match** | within tolerance | 0.0075 mm | +0.0000% | 3 extrude, 2 fillet, 1 shell → 1 extrude, 2 cut, 3 fillet | 7/8 | 3/3 | 6/8 | 0.00% | 4.5 s |
| shelled-box-bosses | yes | 0.31 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 5 extrude, 2 fillet, 1 shell, 4 hole → 2 extrude, 1 cut, 2 pattern, 1 hole, 3 fillet | 10/10 | 3/3 | 9/12 | 0.00% | 8.6 s |
| hole-stacks | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 5 hole → 1 extrude, 5 hole | 8/8 | 1/1 | 12/12 | 0.00% | 4.1 s |
| tapped-hole-m6 | yes | 0.50 | yes | **no** | 1 | differs | outside tolerance | 6.0000 mm | +1.4557% | 1 extrude, 1 tapped hole → 1 extrude | 2/2 | 1/1 | 3/3 | 6.06% | 8.6 s |
| threaded-rod-m10 | yes | 0.00 | yes | yes | 1 | differs | no body | inf mm | -100.0000% | 1 extrude, 1 thread → - | 0/2 | 0/0 | 0/0 | - | 7.1 s |
| partial-bolt-circle | yes | 0.67 | yes | yes | 0 | **match** | within tolerance | 0.0093 mm | +0.0000% | 1 extrude, 1 hole, 1 pattern → 1 extrude, 1 hole | 3/6 | 1/1 | 3/3 | 0.00% | 2.1 s |
| slot-row | yes | 0.60 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 1 extrude, 3 cut, 1 pattern → 1 extrude, 1 cut, 1 pattern | 4/7 | 2/2 | 4/4 | 0.00% | 2.1 s |
| mirrored-bracket | yes | 0.50 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 1 hole, 1 mirror → 1 extrude, 1 hole | 3/6 | 1/1 | 2/2 | 0.00% | 1.7 s |
| flange-oring-groove | yes | 0.67 | yes | **no** | 2 | differs | outside tolerance | 2.5000 mm | +3.2963% | 3 extrude, 2 hole, 1 pattern → 1 extrude, 2 hole, 1 pattern | 4/9 | 1/1 | 4/4 | 6.47% | 2.7 s |
| shaft-circlip-groove | yes | 0.33 | yes | yes | 1 | differs | outside tolerance | 15.0000 mm | -24.7597% | 1 revolve, 1 chamfer → 1 extrude, 1 chamfer | 3/6 | 1/1 | 3/3 | 27.25% | 1.8 s |
| bore-keyway-chamfered | yes | 0.75 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 hole, 1 cut, 1 chamfer → 1 extrude, 1 cut, 1 chamfer | 3/6 | 2/2 | 3/3 | 0.00% | 2.1 s |
| side-step | yes | 0.67 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 cut, 1 hole → 1 extrude, 1 hole | 2/6 | 1/1 | 2/2 | 0.00% | 1.5 s |
| boss-on-slope | yes | 1.00 | yes | **no** | 0 | differs | outside tolerance | 5.9920 mm | -0.0000% | 2 extrude → 2 extrude | 4/6 | 2/2 | 3/3 | 0.00% | 1.4 s |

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

### l-bracket

L bracket with an inside bend fillet and two holes in each leg.

- STL: 11978 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8588 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0080 mm (at [12.71, 0.509, 30.468]), rebuilt → original 0.0078 mm (at [27.394, 30.059, 0.273])
- Volume 17567.93 → 17567.93 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cylinder, 8 plane; rebuilt 5 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 4 hole; rebuilt Base, Holes 1, Holes 2, Fillet 1
- Dimensions: bracket_width 40 → base_height; base_length 50 → **not found**; upright_height 45 → **not found**; bracket_thickness 5 → **not found**; bend_radius 4 → fillet_1_radius; base_hole_diameter 6.5 → hole_1_diameter; upright_hole_diameter 5.5 → hole_2_diameter
- Flex test: 4/4 ok

### flanged-bushing

turned bushing with a flange, chamfered bore and four flange holes.

- STL: 22474 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6162 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-10.744, 1.952, -19.198]), rebuilt → original 0.0097 mm (at [-10.744, 3.048, 19.198])
- Volume 12460.87 → 12460.87 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 7 cylinder, 3 plane; rebuilt 1 cone, 7 cylinder, 3 plane
- Features: original 1 revolve, 1 chamfer, 1 hole, 1 pattern; rebuilt Base, Boss 1, Hole 1, Holes 2, Holes 2 pattern, Chamfer 1
- Dimensions: flange_diameter 44 → base_diameter; flange_thickness 5 → base_height; body_diameter 24 → boss_1_diameter; body_length 20 → boss_1_height; bore_diameter 14 → hole_1_diameter; flange_hole_diameter 4.5 → hole_2_diameter; bore_chamfer 1 → chamfer_1_distance
- Flex test: 7/7 ok

### v-pulley

turned V pulley with a 40 degree groove, a hub on one side and a bore.

- STL: 18274 triangles
- Plugin:     missing   5125.68 mm2, max 12.000 mm at [-6.878955, 0.0, 24.034973], box [-25.0, 0.0, -25.0]..[25.0, 11.886852, 25.0]
- Deviation: original → rebuilt 12.0000 mm (at [-25.0, 0.0, 0.0]), rebuilt → original 3.2915 mm (at [-3.474, 12.0, 6.515])
- Volume 21219.29 → 5937.61 mm³ (-72.0179%), area -40.3321%, bounding box within 12.0000 mm
- Faces: original 2 cone, 5 cylinder, 3 plane; rebuilt 3 cylinder, 3 plane
- Features: original 1 revolve; rebuilt Base, Boss 1, Hole 1
- Dimensions: pulley_diameter 50 → base_diameter; rim_width 14 → **not found**; hub_diameter 20 → boss_1_diameter; hub_length 8 → boss_1_height; bore_diameter 8 → boss_1_height; groove_depth 8 → boss_1_height
- Flex test: 5/5 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### stepped-shaft

turned shaft with three diameters, chamfered ends and a shoulder fillet.

- STL: 19190 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5371 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [7.575, 70.0, -2.574]), rebuilt → original 0.0097 mm (at [-7.387, 57.727, -3.07])
- Volume 20271.80 → 20271.80 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 1 other, 4 plane; rebuilt 2 cone, 3 cylinder, 1 other, 4 plane
- Features: original 1 revolve, 2 chamfer, 1 fillet; rebuilt Base, Boss 1, Boss 2, Fillet 1, Chamfer 1
- Dimensions: d1 20 → base_diameter; l1 30 → base_height; d2 16 → boss_1_diameter; l2 40 → boss_1_height; d3 12 → boss_2_diameter; l3 25 → boss_2_height; end_chamfer 1 → chamfer_1_distance; shoulder_radius 1.5 → fillet_1_radius
- Flex test: 8/8 ok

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

### slotted-link

rounded-end link bar with a hole at each end and an adjustment slot.

- STL: 6462 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5322 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0079 mm (at [83.063, 9.519, 5.5]), rebuilt → original 0.0085 mm (at [76.418, -1.781, 3.0])
- Volume 9632.12 → 9632.12 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 6 plane; rebuilt 6 cylinder, 6 plane
- Features: original 2 extrude, 2 hole; rebuilt Base, Cut 1, Holes 1
- Dimensions: link_centres 80 → **not found**; link_width 20 → **not found**; link_thickness 6 → base_height; end_hole_diameter 8 → hole_1_diameter; slot_width 6 → base_height; slot_length 30 → **not found**
- Flex test: 2/2 ok

### enclosure-lid

shelled lid, 2 mm walls, filleted top edges, two screw bosses inside.

- STL: 19010 triangles
- Plugin:     extra     6141.18 mm2, max 3.005 mm at [66.81707, 23.544329, 11.993257], box [2.0, 2.0, 0.238669]..[78.0, 48.0, 13.0]
- Deviation: original → rebuilt 3.0083 mm (at [9.783, 28.492, 11.991]), rebuilt → original 13.0000 mm (at [26.622, 30.392, 0.0])
- Volume 15316.22 → 59747.31 mm³ (+290.0918%), area -23.6941%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 15 plane; rebuilt 3 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole; rebuilt Base, Holes 1, Fillet 1
- Dimensions: lid_length 80 → base_length; lid_width 50 → base_width; lid_height 15 → base_height; wall_thickness 2 → **not found**; top_radius 3 → fillet_1_radius; boss_diameter 7 → **not found**; boss_hole_diameter 2.5 → hole_1_diameter
- Flex test: 6/6 ok
- Notes: Pocket 1 was left out: its sketch has no closed profile. The material it would have removed is still in the solid, and the check counts it as extra / Fillet 2 was left out: invalid input: the edge at (40.000, 3.000, 15.000) is smooth: its faces meet tangentially, so there is nothing to round / 2 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### u-channel

U channel with rounded wall tops, a long slot through both walls and four base holes.

- STL: 19686 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 37838 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0085 mm (at [39.083, 101.81, 15.607]), rebuilt → original 0.0087 mm (at [-36.982, 102.47, 19.703])
- Volume 68460.97 → 68460.97 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 14 plane; rebuilt 12 cylinder, 14 plane
- Features: original 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern; rebuilt Base, Cut 1, Cut 2, Holes 1, Holes 1 pattern, Fillet 1
- Dimensions: channel_width 80 → hole_1_spacing2; channel_length 120 → base_height; base_thickness 4 → hole_1_diameter; wall_thickness 4 → hole_1_diameter; wall_height 40 → hole_1_spacing; top_radius 1.5 → fillet_1_radius; slot_width 6 → **not found**; slot_length 80 → hole_1_spacing2; base_hole_diameter 4 → hole_1_diameter
- Flex test: 6/6 ok

### ribbed-tray

base plate with three cross ribs, each with a V notch cut from the top.

- STL: 1054 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 28086 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 1.3333 mm (at [37.5, 30.667, 27.0]), rebuilt → original 14.0281 mm (at [50.0, 0.0, 30.0])
- Volume 51960.00 → 58802.75 mm³ (+13.1693%), area +9.0461%, bounding box within 0.0000 mm
- Faces: original 27 plane; rebuilt 24 plane
- Features: original 4 extrude, 1 cut; rebuilt Base, Step 1, Step 2, Step 3
- Dimensions: tray_length 100 → base_length; tray_width 60 → base_width; base_thickness 4 → **not found**; rib_thickness 4 → **not found**; rib_height 30 → base_height; notch_depth 18 → **not found**
- Flex test: 8/8 ok
- Notes: 3 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### rail-frame

base plate and two walls with windows, joined by three round rails across their tops.

- STL: 28780 triangles
- Plugin:     missing    470.91 mm2, max 3.000 mm at [52.889156, 19.999321, 37.0], box [4.321662, 17.000917, 37.0]..[55.722221, 22.999573, 39.949322]
- Deviation: original → rebuilt 3.0000 mm (at [50.547, 19.995, 37.0]), rebuilt → original 2.9919 mm (at [56.0, 80.0, 40.0])
- Volume 56990.09 → 54784.69 mm³ (-3.8698%), area -1.5226%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 32 plane; rebuilt 3 cylinder, 35 plane
- Features: original 3 extrude, 3 rail, 1 window; rebuilt Base, Step 1, Cut 1, Cut 2
- Dimensions: frame_width 60 → base_height; frame_length 100 → **not found**; base_thickness 5 → cut_2_depth; wall_thickness 4 → **not found**; wall_height 40 → **not found**; rail_diameter 6 → **not found**; window_length 20 → cut_1_length; window_height 18 → cut_1_width
- Flex test: 8/9 ok (failed: step_1_length +10%)
- Notes: 4 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### arch-rack

U channel with three arches of round bars (posts and a top rail) standing on its walls.

- STL: 79466 triangles
- Plugin:     missing   2122.14 mm2, max 47.579 mm at [-13.604914, 79.722107, 62.987103], box [-40.0, 77.0, 20.066631]..[37.0, 83.0, 62.999989]
- Deviation: original → rebuilt 47.6149 mm (at [-13.523, 79.74, 62.987]), rebuilt → original 2.8757 mm (at [34.124, 79.893, 60.0])
- Volume 64046.74 → 53461.95 mm³ (-16.5267%), area -21.3487%, bounding box within 3.0000 mm
- Faces: original 9 cylinder, 28 plane; rebuilt 2 cylinder, 14 plane
- Features: original 3 extrude, 6 post, 3 rail; rebuilt Base, Boss 1, Step 1, Step 2, Step 3, Step 3 pattern
- Dimensions: channel_width 80 → base_length; channel_length 100 → base_width; base_thickness 4 → **not found**; wall_thickness 6 → boss_1_diameter; wall_height 20 → base_height; bar_diameter 6 → boss_1_diameter; arch_height 60 → **not found**
- Flex test: 12/12 ok
- Notes: 3 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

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

### stepped-block

block with three steps down its length.

- STL: 142 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7800 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [33.333, 0.0, 3.333]), rebuilt → original 0.0000 mm (at [18.0, 0.0, 11.667])
- Volume 36000.00 → 36000.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 plane; rebuilt 10 plane
- Features: original 1 extrude; rebuilt Base
- Dimensions: block_width 30 → base_height; step_length 20 → **not found**; step_rise 10 → **not found**
- Flex test: 1/1 ok

### t-slot-block

block with a T slot running its length and two blind holes from the top.

- STL: 6150 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 17508 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0073 mm (at [8.745, 7.725, 22.674]), rebuilt → original 0.0083 mm (at [8.715, 2.289, 23.454])
- Volume 79961.42 → 79961.42 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 16 plane; rebuilt 2 cylinder, 16 plane
- Features: original 1 extrude, 1 cut, 2 hole; rebuilt Base, Holes 1
- Dimensions: block_length 80 → base_height; block_width 40 → **not found**; block_height 30 → **not found**; slot_width 8 → **not found**; slot_head_width 16 → **not found**; hole_diameter 6 → hole_1_diameter
- Flex test: 3/3 ok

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

### gusset-angle

L angle stiffened by a triangular gusset in the middle.

- STL: 278 triangles
- Plugin:     missing    364.99 mm2, max 15.000 mm at [32.5, 20.0, 20.0], box [27.5, 10.0, 10.0]..[32.5, 30.0, 30.0]
- Deviation: original → rebuilt 15.0000 mm (at [27.5, 20.0, 20.0]), rebuilt → original 2.5000 mm (at [30.0, 5.0, 5.0])
- Volume 24750.00 → 22500.00 mm³ (-9.0909%), area -7.2758%, bounding box within 0.0000 mm
- Faces: original 11 plane; rebuilt 8 plane
- Features: original 2 extrude; rebuilt Base, Step 1, Step 2
- Dimensions: angle_length 60 → base_height; leg 40 → **not found**; thickness 5 → **not found**; gusset_thickness 5 → **not found**
- Flex test: 3/3 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### cross-plate

plus-shaped plate with rounded inside corners and a hole in each arm.

- STL: 8370 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8667 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0089 mm (at [-1.01, -27.175, 0.55]), rebuilt → original 0.0078 mm (at [-27.631, -1.84, 0.603])
- Volume 19034.18 → 19034.18 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 14 plane; rebuilt 8 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 1 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Fillet 1
- Dimensions: arm_length 80 → **not found**; arm_width 24 → **not found**; plate_thickness 6 → base_height; inner_radius 5 → fillet_1_radius; hole_diameter 6 → base_height
- Flex test: 3/3 ok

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

### flatted-spacer

round spacer with two flats across it and a bore.

- STL: 20608 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3049 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [-5.329, -8.462, 1.489]), rebuilt → original 0.0085 mm (at [-7.724, -6.351, 1.722])
- Volume 6935.81 → 6935.81 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 4 plane; rebuilt 3 cylinder, 4 plane
- Features: original 1 extrude, 2 cut, 1 hole; rebuilt Base, Hole 1
- Dimensions: spacer_diameter 20 → **not found**; spacer_length 30 → base_height; across_flats 16 → **not found**; bore_diameter 8 → hole_1_diameter
- Flex test: 2/2 ok

### domed-knob

turned knob with a domed top, a grip step and a blind bore underneath.

- STL: 21326 triangles
- Plugin:     missing    820.89 mm2, max 6.771 mm at [0.0, 24.771244, 0.0], box [-14.698661, 18.192024, -14.697654]..[14.828441, 24.771244, 14.698983]
- Deviation: original → rebuilt 6.7712 mm (at [-0.0, 24.771, 0.0]), rebuilt → original 6.7379 mm (at [-0.712, 18.0, 0.606])
- Volume 11961.64 → 9405.93 mm³ (-21.3659%), area -4.5313%, bounding box within 6.7712 mm
- Faces: original 3 cylinder, 3 plane, 1 sphere; rebuilt 3 cylinder, 4 plane
- Features: original 1 revolve, 1 hole; rebuilt Base, Boss 1, Hole 1
- Dimensions: knob_diameter 30 → base_diameter; grip_height 12 → base_height; dome_radius 20 → **not found**; stem_diameter 16 → boss_1_diameter; bore_diameter 6 → boss_1_height
- Flex test: 6/6 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### keyed-pulley

turned flat-belt pulley with a hub, a bore and a keyway along the bore.

- STL: 12916 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4805 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [-12.595, 3.967, -15.536]), rebuilt → original 0.0098 mm (at [-12.595, 3.651, 15.536])
- Volume 15134.64 → 15134.64 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 6 plane; rebuilt 3 cylinder, 6 plane
- Features: original 1 revolve, 1 cut; rebuilt Base, Boss 1, Cut 1
- Dimensions: pulley_diameter 40 → base_diameter; rim_width 12 → base_height; hub_diameter 18 → boss_1_diameter; hub_length 6 → boss_1_height; bore_diameter 10 → **not found**; key_width 3 → **not found**
- Flex test: 4/4 ok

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

### flanged-pipe

tube with a flange at each end, each with four bolt holes.

- STL: 35538 triangles
- Plugin:     missing  14375.79 mm2, max 54.000 mm at [10.640637, -5.547687, 0.0], box [-29.999077, -29.999027, 0.0]..[29.998911, 29.998806, 53.908051]
- Deviation: original → rebuilt 54.0000 mm (at [-23.742, -18.339, 0.0]), rebuilt → original 1.5002 mm (at [13.183, -2.892, 54.0])
- Volume 39357.87 → 13571.68 mm³ (-65.5172%), area -68.3924%, bounding box within 54.0000 mm
- Faces: original 12 cylinder, 4 plane; rebuilt 6 cylinder, 2 plane
- Features: original 3 extrude, 3 hole, 2 pattern; rebuilt Base, Hole 1, Holes 2, Holes 2 pattern
- Dimensions: pipe_diameter 30 → **not found**; bore_diameter 24 → hole_1_diameter; pipe_length 60 → base_diameter; flange_diameter 60 → base_diameter; flange_thickness 6 → base_height; bolt_hole_diameter 6 → base_height
- Flex test: 4/4 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### funnel

thin-walled turned funnel: a cone of 2 mm wall running into a spout.

- STL: 24086 triangles
- Plugin:     extra      486.18 mm2, max 2.000 mm at [2.81936, 8.442963, 2.837466], box [-3.999962, 0.204481, -3.999959]..[4.0, 19.774889, 4.0]
- Deviation: original → rebuilt 38.4238 mm (at [-22.282, 50.0, -20.087]), rebuilt → original 3.3051 mm (at [-0.665, 20.0, -0.188])
- Volume 7665.49 → 2261.95 mm³ (-70.4918%), area -90.0904%, bounding box within 30.0000 mm
- Faces: original 2 cone, 2 cylinder, 2 plane; rebuilt 1 cylinder, 2 plane
- Features: original 1 revolve; rebuilt Base
- Dimensions: mouth_diameter 60 → **not found**; spout_diameter 12 → base_diameter; wall 2 → **not found**; cone_height 30 → **not found**; spout_length 20 → base_height
- Flex test: 2/2 ok
- Notes: Hole 1 was left out: there is no face to start on at [0.0, 50.0, 0.0] / 2 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### round-end-pin

turned pin with hemispherical ends and a retaining groove.

- STL: 20262 triangles
- Plugin:     missing    151.11 mm2, max 5.000 mm at [0.0, 0.0, 0.0], box [-4.98911, 0.0, -4.987204]..[4.990063, 4.851814, 4.987204]
- Deviation: original → rebuilt 12.0000 mm (at [-0.0, 50.0, 0.0]), rebuilt → original 4.9906 mm (at [-0.0, 5.0, 0.0])
- Volume 3608.64 → 2591.81 mm³ (-28.1776%), area -26.0700%, bounding box within 12.0000 mm
- Faces: original 3 cylinder, 2 plane, 2 sphere; rebuilt 1 cylinder, 2 plane
- Features: original 1 revolve; rebuilt Base
- Dimensions: pin_diameter 10 → base_diameter; pin_length 50 → **not found**; groove_width 2 → **not found**; groove_depth 1 → **not found**
- Flex test: 2/2 ok
- Notes: 2 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### open-box

open-topped box with rounded vertical corners and 2 mm walls.

- STL: 19190 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 15388 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0086 mm (at [54.866, 2.095, 15.06]), rebuilt → original 0.0088 mm (at [0.254, 4.273, 13.747])
- Volume 15009.49 → 15009.49 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 11 plane; rebuilt 8 cylinder, 11 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Pocket 1, Fillet 1, Fillet 2
- Dimensions: box_length 60 → base_length; box_width 40 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; wall 2 → **not found**
- Flex test: 6/8 ok (failed: pocket_1_length +10%, pocket_1_width +10%)

### drafted-boss

plate with a 5 degree drafted round boss and a hole through it.

- STL: 9258 triangles
- Plugin:     missing   1528.34 mm2, max 15.000 mm at [8.68767, 0.0, 20.0], box [-9.9444, -9.931965, 0.208076]..[9.917979, 9.939694, 20.0]
- Deviation: original → rebuilt 15.0000 mm (at [-8.688, 0.0, 20.0]), rebuilt → original 2.9103 mm (at [5.463, -4.5, 5.0])
- Volume 21115.71 → 18000.00 mm³ (-14.7554%), area -12.5827%, bounding box within 15.0000 mm
- Faces: original 1 cone, 1 cylinder, 7 plane; rebuilt 6 plane
- Features: original 2 extrude, 1 hole; rebuilt Base
- Dimensions: plate_size 60 → base_length; plate_thickness 5 → base_height; boss_diameter 20 → **not found**; boss_height 15 → **not found**; draft_angle 5 → base_height; hole_diameter 8 → **not found**
- Flex test: 3/3 ok
- Notes: Hole 1 was left out: there is no face to start on at [0.0, 0.0, 20.0] / 2 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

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

### filleted-cube

cube with all twelve edges rounded.

- STL: 43798 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4926 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [24.356, 29.117, 0.875]), rebuilt → original 0.0098 mm (at [29.117, 5.644, 0.875])
- Volume 26340.85 → 26340.85 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 6 plane, 8 sphere; rebuilt 12 cylinder, 6 plane, 8 sphere
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: cube_size 30 → base_length; edge_radius 3 → fillet_1_radius
- Flex test: 4/4 ok

### hinge-leaf

hinge leaf: a plate with a gapped knuckle along one edge and a pin hole through it.

- STL: 23140 triangles
- Plugin:     extra       13.74 mm2, max 1.252 mm at [30.0, -0.233262, 6.738097], box [30.0, -3.157973, 4.09041]..[30.0, 3.274823, 7.377025]
- Deviation: original → rebuilt 1.2498 mm (at [20.0, 2.091, 5.778]), rebuilt → original 5.0000 mm (at [25.0, -4.0, 4.0])
- Volume 5733.54 → 5949.52 mm³ (+3.7670%), area +4.0404%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 8 plane; rebuilt 2 cylinder, 10 plane
- Features: original 2 extrude, 1 cut, 1 hole; rebuilt Base, Step 1, Hole 1
- Dimensions: leaf_length 50 → base_height; leaf_width 30 → **not found**; leaf_thickness 3 → hole_1_diameter; knuckle_diameter 8 → **not found**; pin_diameter 3 → hole_1_diameter; gap_width 10 → step_1_length
- Flex test: 5/5 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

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

### slotted-disc

disc with six radial slots round a centre hole.

- STL: 15590 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11303 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [-0.14, -40.0, 1.536]), rebuilt → original 0.0096 mm (at [-32.632, -23.133, 1.536])
- Volume 20839.02 → 20839.02 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 14 cylinder, 14 plane; rebuilt 14 cylinder, 14 plane
- Features: original 1 extrude, 1 cut, 1 pattern, 1 hole; rebuilt Base, Cut 1, Cut 1 pattern, Hole 1
- Dimensions: disc_diameter 80 → base_diameter; disc_thickness 5 → base_height; slot_width 6 → **not found**; slot_length 16 → **not found**; centre_hole 12 → hole_1_diameter
- Flex test: 3/3 ok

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

### rect-tube

rectangular tube with rounded corners inside and out.

- STL: 38926 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 16349 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [39.178, 2.253, 65.291]), rebuilt → original 0.0094 mm (at [39.178, 22.747, 4.709])
- Volume 23518.14 → 23518.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 10 plane; rebuilt 8 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Cut 1, Fillet 1, Fillet 2
- Dimensions: tube_width 40 → base_length; tube_height 25 → base_height; tube_length 70 → base_width; wall 3 → **not found**; outer_radius 5 → fillet_1_radius
- Flex test: 6/7 ok (failed: cut_1_length +10%)

### grooved-standoff

turned standoff with a relief groove, chamfered ends and a tapping hole each end.

- STL: 24774 triangles
- Plugin:     extra      143.60 mm2, max 6.000 mm at [0.0, 10.0, 0.0], box [-2.09991, 0.117853, -2.099999]..[2.099999, 10.0, 2.1]
- Deviation: original → rebuilt 10.0000 mm (at [-5.2, 30.0, 0.0]), rebuilt → original 1.4219 mm (at [-1.331, 20.0, 3.318])
- Volume 3023.66 → 2250.42 mm³ (-25.5730%), area -41.3830%, bounding box within 10.0000 mm
- Faces: original 2 cone, 5 cylinder, 6 plane; rebuilt 1 cone, 1 cylinder, 2 plane
- Features: original 1 revolve, 2 chamfer, 2 hole; rebuilt Base, Chamfer 1
- Dimensions: standoff_diameter 12 → base_diameter; standoff_length 30 → **not found**; groove_width 2 → **not found**; groove_depth 1 → **not found**; tap_hole 4.2 → **not found**; end_chamfer 0.8 → chamfer_1_distance
- Flex test: 3/3 ok
- Notes: Hole 1 was left out: there is no face to start on at [0.0, 30.0, 0.0] / 3 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### u-handle

U-shaped handle with rounded inside corners and a screw hole in each foot.

- STL: 6414 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4831 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [74.782, 6.379, 5.0]), rebuilt → original 0.0095 mm (at [74.782, 5.621, 5.0])
- Volume 9107.56 → 9107.56 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 2 hole; rebuilt Base, Holes 1, Fillet 1
- Dimensions: handle_span 80 → **not found**; handle_height 30 → **not found**; bar_thickness 6 → **not found**; handle_width 12 → base_height; inner_radius 4 → fillet_1_radius; screw_hole 4.5 → hole_1_diameter
- Flex test: 3/3 ok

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
- Plugin:     extra      320.00 mm2, max 6.000 mm at [20.0, 34.0, 15.0], box [20.0, 34.0, 5.0]..[40.0, 34.0, 15.0]
- Deviation: original → rebuilt 6.0000 mm (at [20.0, 34.0, 15.0]), rebuilt → original 4.2662 mm (at [28.601, 40.0, 9.266])
- Volume 66480.00 → 67680.00 mm³ (+1.8051%), area -3.3981%, bounding box within 0.0000 mm
- Faces: original 12 plane; rebuilt 7 plane
- Features: original 1 extrude, 1 chamfer, 1 pocket; rebuilt Base, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 30 → base_height; slope 12 → chamfer_1_distance; pocket_depth 6 → **not found**
- Flex test: 4/4 ok
- Notes: Pocket 1 was left out: its sketch has no closed profile. The material it would have removed is still in the solid, and the check counts it as extra / 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### round-top-plate

plate with rounded corners and its whole top edge rounded.

- STL: 16742 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9646 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0075 mm (at [0.832, 45.552, 5.555]), rebuilt → original 0.0061 mm (at [2.055, 47.354, 5.353])
- Volume 31351.51 → 31351.51 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 6 plane; rebuilt 8 cylinder, 4 other, 6 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: plate_length 80 → base_length; plate_width 50 → base_width; plate_thickness 8 → base_height; corner_radius 8 → base_height; top_radius 2 → fillet_2_radius
- Flex test: 3/5 ok (failed: base_length +10%, base_width +10%)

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

### filleted-pocket

block with a pocket whose vertical corners are rounded and whose floor edges are filleted.

- STL: 12204 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13166 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [57.294, 39.012, 12.172]), rebuilt → original 0.0000 mm (at [57.294, 39.012, 12.172])
- Volume 55435.12 → 55435.12 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 11 plane; rebuilt 8 cylinder, 4 other, 11 plane
- Features: original 1 extrude, 1 pocket, 2 fillet; rebuilt Base, Pocket 1, Fillet 1, Fillet 2
- Dimensions: block_length 70 → base_length; block_width 50 → base_width; block_height 20 → base_height; pocket_depth 10 → pocket_1_depth; corner_radius 6 → fillet_1_radius; floor_radius 2 → fillet_2_radius
- Flex test: 8/8 ok

### round-and-chamfer

block with one top edge rounded and the next one chamfered.

- STL: 4676 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9149 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [0.928, 3.064, 29.606]), rebuilt → original 0.0000 mm (at [0.928, 3.064, 29.606])
- Volume 59331.75 → 59331.75 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: block_length 50 → base_length; block_width 40 → base_height; block_height 30 → base_width; edge_radius 5 → fillet_1_radius; edge_chamfer 4 → chamfer_1_distance
- Flex test: 5/5 ok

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
- Deviation: original → rebuilt 0.0063 mm (at [50.0, 14.994, 6.635]), rebuilt → original 0.0050 mm (at [54.99, 19.691, 5.459])
- Volume 19326.52 → 19326.52 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 2 other, 8 plane; rebuilt 4 cylinder, 2 other, 8 plane
- Features: original 1 extrude, 1 cut, 1 fillet; rebuilt Base, Cut 1, Fillet 1
- Dimensions: plate_length 70 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_length 40 → base_width; slot_width 10 → **not found**; slot_edge_radius 1.5 → fillet_1_radius
- Flex test: 4/4 ok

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

### block-round-then-chamfer

block with its vertical edges rounded R5, then its top outline chamfered 2 round the rounds.

- STL: 8532 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8356 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [59.992, 4.721, 1.514]), rebuilt → original 0.0090 mm (at [59.992, 35.279, 16.486])
- Volume 47196.34 → 47196.34 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 4 cylinder, 10 plane; rebuilt 4 cone, 4 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_height; block_height 20 → base_width; corner_radius 5 → fillet_1_radius; top_chamfer 2 → chamfer_1_distance
- Flex test: 4/5 ok (failed: base_height +10%)

### block-chamfer-then-round

block with its top edges chamfered 2, then its vertical edges rounded R5 (B1 in the other order).

- STL: 7542 triangles
- Plugin:     extra        6.24 mm2, max 0.969 mm at [0.96875, 33.125, 18.96875], box [0.317391, 33.125, 18.31739]..[1.557972, 37.838203, 19.557972]
- Deviation: original → rebuilt 1.0000 mm (at [1.0, 5.312, 19.0]), rebuilt → original 1.4142 mm (at [0.0, 5.938, 20.0])
- Volume 47214.71 → 47283.64 mm³ (+0.1460%), area +0.5064%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 10 plane; rebuilt 4 cylinder, 9 plane
- Features: original 1 extrude, 1 chamfer, 1 fillet; rebuilt Base, Fillet 1, Chamfer 1 edge 1, Chamfer 1 edge 2, Chamfer 1 edge 4
- Dimensions: block_length 60 → base_length; block_width 40 → base_height; block_height 20 → base_width; corner_radius 5 → fillet_1_radius; top_chamfer 2 → chamfer_1_distance
- Flex test: 7/7 ok
- Notes: Chamfer 1: SolidCraft refused 1 of its 4 edges, which are left sharp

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

### block-all-chamfer

block with every edge chamfered 2, a small triangle at each corner.

- STL: 508 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4772 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [39.333, 4.889, 18.667]), rebuilt → original 0.0000 mm (at [39.333, 4.889, 18.667])
- Volume 23328.00 → 23328.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 18 plane; rebuilt 18 plane
- Features: original 1 extrude, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: block_length 40 → base_length; block_width 30 → base_height; block_height 20 → base_width; edge_chamfer 2 → chamfer_1_distance
- Flex test: 4/4 ok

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

### block-setback-corners

block with every edge rounded R3 and its corners set back 6 with curvature-continuous patches.

- STL: 43734 triangles
- Plugin:     extra       16.34 mm2, max 0.200 mm at [38.592171, 1.270519, 1.479117], box [36.463314, 0.066487, 0.058965]..[39.938808, 3.493087, 3.492239]
- Deviation: original → rebuilt 0.2057 mm (at [38.717, 1.325, 1.569]), rebuilt → original 0.2079 mm (at [38.798, 1.309, 1.295])
- Volume 23320.35 → 23340.85 mm³ (+0.0879%), area +0.2460%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 8 other, 6 plane; rebuilt 12 cylinder, 6 plane, 8 sphere
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 40 → base_length; block_width 30 → base_height; block_height 20 → base_width; edge_radius 3 → fillet_1_radius; setback 6 → **not found**
- Flex test: 4/4 ok
- Notes: 8 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### block-variable-round

block with one top edge rounded with a radius running from 2 to 6.

- STL: 3734 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8688 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [4.236, 1.168, 19.703]), rebuilt → original 0.0000 mm (at [4.236, 1.168, 19.703])
- Volume 47777.14 → 47777.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 other, 6 plane; rebuilt 1 other, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; start_radius 2 → fillet_1_radius; end_radius 6 → fillet_1_radius2
- Flex test: 5/5 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### pocket-floor-and-rim

plate with a rounded-rectangle pocket, its floor edges filleted R2 and its rim chamfered 1.

- STL: 8402 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12998 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [57.833, 44.108, 5.892]), rebuilt → original 0.0000 mm (at [57.833, 44.108, 5.892])
- Volume 40972.40 → 40972.40 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 8 cylinder, 4 other, 15 plane; rebuilt 4 cone, 8 cylinder, 4 other, 15 plane
- Features: original 1 extrude, 1 pocket, 2 fillet, 1 chamfer; rebuilt Base, Pocket 1, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: plate_length 80 → base_length; plate_width 60 → base_width; plate_thickness 10 → base_height; pocket_length 40 → pocket_1_length; pocket_width 30 → pocket_1_width; pocket_depth 6 → pocket_1_depth; corner_radius 5 → fillet_1_radius; floor_radius 2 → fillet_2_radius; rim_chamfer 1 → chamfer_1_distance
- Flex test: 7/9 ok (failed: pocket_1_length +10%, pocket_1_width +10%)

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

### turned-pin-blends

turned pin: a Ø12 shank and Ø18 head, both ends chamfered 1, the shoulder filleted R1, a groove with R0.5 corners.

- STL: 23746 triangles
- Plugin:     missing    740.81 mm2, max 17.000 mm at [-0.909815, 0.0, -4.916527], box [-6.0, 0.0, -6.0]..[6.0, 16.941532, 6.0]
- Deviation: original → rebuilt 17.0000 mm (at [-1.84, -0.0, -4.649]), rebuilt → original 5.0233 mm (at [-0.0, 17.0, -0.0])
- Volume 6931.72 → 5127.09 mm³ (-26.0343%), area -25.7087%, bounding box within 17.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 5 plane; rebuilt 1 cone, 2 cylinder, 1 other, 3 plane
- Features: original 1 revolve, 2 chamfer, 2 fillet; rebuilt Base, Boss 1, Fillet 1, Chamfer 1
- Dimensions: shank_diameter 12 → boss_1_diameter; head_diameter 18 → base_diameter; shank_length 40 → **not found**; head_length 10 → base_height; groove_depth 1 → fillet_1_radius; groove_width 3 → **not found**; end_chamfer 1 → fillet_1_radius; shoulder_radius 1 → fillet_1_radius; groove_radius 0.5 → **not found**
- Flex test: 6/6 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### l-bracket-blends

L bracket with its inside bend filleted R4 and outside rounded R8, two holes in the base chamfered 0.5.

- STL: 9214 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9924 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [1.702, 18.138, 3.068]), rebuilt → original 0.0097 mm (at [3.068, 21.862, 1.702])
- Volume 24203.70 → 24203.70 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 8 plane; rebuilt 2 cone, 4 cylinder, 8 plane
- Features: original 2 extrude, 2 fillet, 2 hole, 1 chamfer; rebuilt Base, Holes 1, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: base_length 60 → **not found**; bracket_width 40 → base_height; thickness 6 → hole_1_diameter; upright_height 50 → **not found**; inside_radius 4 → fillet_2_radius; outside_radius 8 → fillet_1_radius; hole_diameter 6 → hole_1_diameter; hole_chamfer 0.5 → chamfer_1_distance
- Flex test: 5/5 ok

### slot-round-and-chamfer

plate with a through slot, the slot's top edge rounded R1.5 and its bottom edge chamfered 0.5.

- STL: 7418 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7401 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [21.27, 21.445, 3.5]), rebuilt → original 0.0097 mm (at [46.837, 16.447, 6.5])
- Volume 20677.14 → 20677.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 10 plane; rebuilt 2 cone, 4 cylinder, 2 other, 10 plane
- Features: original 1 extrude, 1 cut, 1 fillet, 1 chamfer; rebuilt Base, Cut 1, Fillet 1, Chamfer 1
- Dimensions: plate_length 70 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_length 28 → **not found**; slot_width 8 → base_height; slot_round 1.5 → fillet_1_radius; slot_chamfer 0.5 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### star-plate-blends

five-point star plate, its vertical corners R2 (convex and concave) and its top edge R1 all round.

- STL: 20608 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3973 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0059 mm (at [-0.178, -15.267, 0.745]), rebuilt → original 0.0059 mm (at [0.178, -15.267, 0.745])
- Volume 10402.24 → 10402.24 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 20 cylinder, 10 other, 12 plane; rebuilt 20 cylinder, 10 other, 12 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: outer_radius 30 → **not found**; inner_radius 15 → **not found**; plate_thickness 8 → base_height; corner_radius 2 → fillet_1_radius; top_radius 1 → fillet_2_radius
- Flex test: 3/3 ok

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

### hex-cone-chamfer

hex prism 20 across flats whose top corners are turned off by a 30 degree cone, as a nut's are.

- STL: 5848 triangles
- Plugin:     1 gap(s), 1715.8 mm2: 1715.77 mm2 cone/cylinder/plane at [0.0, 0.0, 7.5]
- Deviation: original → rebuilt inf mm (at None), rebuilt → original inf mm (at None)
- Volume 5187.47 → 0.00 mm³ (-100.0000%), area -100.0000%, bounding box within inf mm
- Faces: original 6 cone, 8 plane; rebuilt -
- Features: original 1 extrude, 1 revolve; rebuilt 
- Dimensions: across_flats 20 → **not found**; prism_height 15 → **not found**; chamfer_angle 30 → **not found**
- Notes: no designer feature could be made, so there is no body: the reply lists the gaps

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
- Deviation: original → rebuilt 0.0094 mm (at [62.596, 19.384, 7.389]), rebuilt → original 0.0094 mm (at [12.024, 10.982, 12.833])
- Volume 31341.45 → 31341.45 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 4 other, 10 plane; rebuilt 4 cylinder, 4 other, 10 plane
- Features: original 2 extrude, 1 fillet, 1 pattern; rebuilt Base, Boss 1, Boss 1 pattern, Fillet 1
- Dimensions: plate_length 80 → base_length; plate_width 60 → base_width; plate_thickness 6 → base_height; boss_diameter 10 → boss_1_diameter; boss_height 8 → boss_1_height; foot_radius 1 → fillet_1_radius; pitch_x 50 → boss_1_spacing; pitch_y 30 → boss_1_spacing_2
- Flex test: 8/8 ok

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

### cover-block

Part F1's cover: block with vertical edges R6, top outline chamfered 1.5, bottom outline R1, four M6 clearance holes chamfered 0.5.

- STL: 36962 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13963 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0079 mm (at [-36.217, 24.575, 7.445]), rebuilt → original 0.0083 mm (at [-39.801, 18.135, 0.401])
- Volume 76303.44 → 76303.44 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cone, 12 cylinder, 4 other, 10 plane; rebuilt 8 cone, 12 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer; rebuilt Base, Holes 1, Holes 1 pattern, Fillet 1, Chamfer 1, Fillet 2, Chamfer 2
- Dimensions: plate_length 80 → base_length; plate_width 50 → base_width; plate_height 20 → base_height; corner_radius 6 → fillet_1_radius; hole_pitch_x 60 → hole_1_spacing; hole_pitch_y 30 → hole_1_spacing2; top_chamfer 1.5 → chamfer_2_distance; bottom_round 1 → fillet_2_radius; hole_chamfer 0.5 → chamfer_1_distance
- Flex test: 10/10 ok

### drafted-block-foot-fillet

plate with a block on it, the block's sides drafted 2 degrees and its foot filleted R2.

- STL: 8174 triangles
- Plugin:     missing   4642.48 mm2, max 20.000 mm at [64.301582, 15.698416, 25.0], box [13.538191, 13.547391, 5.055905]..[66.461807, 46.45261, 25.0]
- Deviation: original → rebuilt 20.0000 mm (at [15.698, 15.698, 25.0]), rebuilt → original 5.0000 mm (at [22.753, 29.975, 5.0])
- Volume 53024.72 → 24000.00 mm³ (-54.7381%), area -20.9308%, bounding box within 20.0000 mm
- Faces: original 4 cylinder, 11 plane; rebuilt 6 plane
- Features: original 2 extrude, 1 draft, 1 fillet; rebuilt Base
- Dimensions: plate_length 80 → base_height; plate_width 60 → base_length; plate_thickness 5 → base_width; block_length 50 → **not found**; block_width 30 → **not found**; block_height 20 → **not found**; draft_angle 2 → **not found**; foot_radius 2 → **not found**
- Flex test: 3/3 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### drafted-pocket

plate with a rectangular pocket whose walls are drafted 3 degrees, narrowing to its floor.

- STL: 98 triangles
- Plugin:     extra     1654.15 mm2, max 8.000 mm at [59.371105, 44.371105, 8.0], box [20.628893, 15.628893, 8.0]..[59.371105, 44.371105, 8.0]
- Deviation: original → rebuilt 8.0000 mm (at [20.419, 25.21, 12.0]), rebuilt → original 12.0000 mm (at [41.215, 29.406, 20.0])
- Volume 82121.94 → 96000.00 mm³ (+16.8993%), area -9.3382%, bounding box within 0.0000 mm
- Faces: original 11 plane; rebuilt 6 plane
- Features: original 1 extrude, 1 pocket, 1 draft; rebuilt Base
- Dimensions: plate_length 80 → base_height; plate_width 60 → base_length; plate_thickness 20 → base_width; pocket_length 40 → **not found**; pocket_width 30 → **not found**; pocket_depth 12 → **not found**; draft_angle 3 → **not found**
- Flex test: 3/3 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### shelled-box

box 80 x 50 x 30, vertical edges R6 and bottom edges R2, shelled 2 mm with its top open.

- STL: 25026 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 21850 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0072 mm (at [76.74, 46.914, 10.015]), rebuilt → original 0.0076 mm (at [79.992, 44.308, 6.406])
- Volume 21357.55 → 21357.55 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 other, 11 plane; rebuilt 12 cylinder, 4 other, 11 plane
- Features: original 1 extrude, 2 fillet, 1 shell; rebuilt Base, Pocket 1, Fillet 1, Fillet 2, Fillet 3
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_3_radius; wall_thickness 2 → fillet_3_radius
- Flex test: 7/9 ok (failed: pocket_1_length +10%, pocket_1_width +10%)

### shelled-box-ribs

C3's shelled box with two 2 mm ribs across it, 20 mm tall.

- STL: 25370 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 25370 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0075 mm (at [2.319, 45.565, 2.321]), rebuilt → original 0.0072 mm (at [76.74, 46.914, 9.735])
- Volume 25037.55 → 25037.55 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 other, 19 plane; rebuilt 12 cylinder, 4 other, 19 plane
- Features: original 3 extrude, 2 fillet, 1 shell; rebuilt Base, Step 1, Step 2, Fillet 1, Fillet 2, Fillet 3
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_3_radius; wall_thickness 2 → fillet_3_radius; rib_thickness 2 → fillet_3_radius; rib_height 20 → **not found**
- Flex test: 6/8 ok (failed: step_1_depth +10%, step_2_depth +10%)

### shelled-box-bosses

C3's shelled box with four 8 mm screw bosses inside, 20 mm tall, each with a 3 mm hole 15 deep.

- STL: 55674 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24424 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [64.434, 39.811, 3.764]), rebuilt → original 0.0094 mm (at [14.43, 8.823, 3.396])
- Volume 24954.68 → 24954.68 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 20 cylinder, 4 other, 19 plane; rebuilt 20 cylinder, 4 other, 19 plane
- Features: original 5 extrude, 2 fillet, 1 shell, 4 hole; rebuilt Base, Pocket 1, Boss 1, Boss 1 pattern, Holes 1, Holes 1 pattern, Fillet 1, Fillet 2, Fillet 3
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_3_radius; wall_thickness 2 → fillet_3_radius; boss_diameter 8 → boss_1_diameter; boss_height 20 → boss_1_height; hole_diameter 3 → hole_1_diameter; hole_depth 15 → hole_1_depth
- Flex test: 9/12 ok (failed: pocket_1_length +10%, pocket_1_width +10%, pocket_1_depth +10%)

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

### tapped-hole-m6

plate 40 x 40 x 12 with a modelled M6 tapped hole through its middle.

- STL: 17300 triangles
- Plugin:     extra      327.86 mm2, max 6.000 mm at [21.14805, 22.771639, 6.0], box [17.0, 17.0, 0.050075]..[23.0, 23.0, 11.949924]
- Deviation: original → rebuilt 6.0000 mm (at [18.852, 22.772, 6.0]), rebuilt → original 0.0000 mm (at [3.333, 3.333, 0.0])
- Volume 18924.51 → 19200.00 mm³ (+1.4557%), area -5.2952%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 50 other, 6 plane; rebuilt 6 plane
- Features: original 1 extrude, 1 tapped hole; rebuilt Base
- Dimensions: plate_size 40 → base_length; plate_thickness 12 → base_height
- Flex test: 3/3 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### threaded-rod-m10

rod 10 mm across and 30 long with a modelled M10 thread along it.

- STL: 44246 triangles
- Plugin:     1 gap(s), 1529.8 mm2: 1529.85 mm2 cone/cylinder/freeform/plane/torus at [-5e-06, 5.8e-05, 15.0]
- Deviation: original → rebuilt inf mm (at None), rebuilt → original inf mm (at None)
- Volume 1954.25 → 0.00 mm³ (-100.0000%), area -100.0000%, bounding box within inf mm
- Faces: original 2 cylinder, 2 other, 2 plane; rebuilt -
- Features: original 1 extrude, 1 thread; rebuilt 
- Dimensions: rod_diameter 10 → **not found**; rod_length 30 → **not found**
- Notes: the face model stopped at its work budget: the curved regions it left unfitted are reported as gaps / no designer feature could be made, so there is no body: the reply lists the gaps

### partial-bolt-circle

disc 100 across and 10 thick with five 8 mm holes over 120 degrees of an 80 mm bolt circle.

- STL: 13306 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 19598 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [40.315, -29.575, 4.84]), rebuilt → original 0.0093 mm (at [-13.176, -48.233, 2.356])
- Volume 76026.54 → 76026.54 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 2 plane; rebuilt 6 cylinder, 2 plane
- Features: original 1 extrude, 1 hole, 1 pattern; rebuilt Base, Holes 1
- Dimensions: disc_diameter 100 → base_diameter; disc_thickness 10 → base_height; hole_diameter 8 → hole_1_diameter; bolt_circle_diameter 80 → **not found**; hole_count 5 → **not found**; spread_angle 120 → **not found**
- Flex test: 3/3 ok

### slot-row

plate 120 x 40 x 8 with a row of six 6 x 16 slots at 15 mm pitch.

- STL: 12826 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12966 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [67.453, 13.273, 7.213]), rebuilt → original 0.0098 mm (at [66.751, 12.564, 4.0])
- Volume 34162.83 → 34162.83 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 18 plane; rebuilt 12 cylinder, 18 plane
- Features: original 1 extrude, 3 cut, 1 pattern; rebuilt Base, Cut 1, Cut 1 pattern
- Dimensions: plate_length 120 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_width 6 → **not found**; slot_length 16 → **not found**; slot_count 6 → **not found**; slot_pitch 15 → cut_1_spacing
- Flex test: 4/4 ok

### mirrored-bracket

bracket mirrored about its middle: a 100 x 40 x 6 base, a 6 mm upright 40 tall in the middle, a hole in each end.

- STL: 3704 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13461 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-36.119, 16.16, 3.0]), rebuilt → original 0.0094 mm (at [-33.881, 16.16, 3.0])
- Volume 32996.81 → 32996.81 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 10 plane; rebuilt 2 cylinder, 10 plane
- Features: original 2 extrude, 1 hole, 1 mirror; rebuilt Base, Holes 1
- Dimensions: half_length 50 → **not found**; bracket_width 40 → base_height; base_thickness 6 → **not found**; upright_half_thickness 3 → **not found**; upright_height 40 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 2/2 ok

### flange-oring-groove

flange 80 across and 12 thick, a 30 mm bore, an O-ring groove 44 to 52 across and 2.5 deep in its face, six 9 mm holes on a 66 mm circle.

- STL: 23812 triangles
- Plugin:     extra      957.88 mm2, max 2.500 mm at [20.576487, 15.893652, 9.5], box [-25.996119, -25.996119, 9.5]..[25.996119, 25.996119, 10.99178]
- Deviation: original → rebuilt 2.5000 mm (at [-25.996, 0.449, 9.5]), rebuilt → original 1.9968 mm (at [-22.687, -7.816, 12.0])
- Volume 45747.87 → 47255.84 mm³ (+3.2963%), area -5.0901%, bounding box within 0.0000 mm
- Faces: original 10 cylinder, 4 plane; rebuilt 8 cylinder, 2 plane
- Features: original 3 extrude, 2 hole, 1 pattern; rebuilt Base, Hole 1, Holes 3, Holes 3 pattern
- Dimensions: flange_diameter 80 → base_diameter; flange_thickness 12 → base_height; bore_diameter 30 → hole_1_diameter; groove_inner_diameter 44 → **not found**; groove_outer_diameter 52 → **not found**; groove_depth 2.5 → **not found**; hole_diameter 9 → hole_3_diameter; bolt_circle_diameter 66 → **not found**; hole_count 6 → **not found**
- Flex test: 4/4 ok
- Notes: Hole 2 was left out: the body has it already / 2 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

### shaft-circlip-groove

turned shaft 20 across and 60 long, a circlip groove 1.3 wide down to 19 across at 45 mm, both ends chamfered 1.

- STL: 15478 triangles
- Plugin:     missing   1192.95 mm2, max 15.000 mm at [8.849749, 60.0, 1.637667], box [-10.0, 46.299999, -10.0]..[10.0, 60.0, 10.0]
- Deviation: original → rebuilt 15.0000 mm (at [-9.0, 60.0, 0.0]), rebuilt → original 9.4904 mm (at [-0.0, 45.0, 0.0])
- Volume 18749.00 → 14106.80 mm³ (-24.7597%), area -21.9572%, bounding box within 15.0000 mm
- Faces: original 2 cone, 3 cylinder, 4 plane; rebuilt 1 cone, 1 cylinder, 2 plane
- Features: original 1 revolve, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: shaft_diameter 20 → base_diameter; shaft_length 60 → **not found**; groove_diameter 19 → **not found**; groove_width 1.3 → **not found**; groove_position 45 → base_height; end_chamfer 1 → chamfer_1_distance
- Flex test: 3/3 ok
- Notes: 1 gap(s) are left out of the solid, as the reply's gaps list them: the check counts them as off the STL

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

### side-step

block 60 x 40 x 30 with a 10 x 12 step along its top back edge and an 8 mm hole in the step's floor.

- STL: 4644 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 10912 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [32.925, 37.722, 0.875]), rebuilt → original 0.0000 mm (at [32.925, 37.722, 0.875])
- Volume 63895.22 → 63895.22 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 8 plane; rebuilt 1 cylinder, 8 plane
- Features: original 1 extrude, 1 cut, 1 hole; rebuilt Base, Hole 1
- Dimensions: block_length 60 → base_height; block_width 40 → **not found**; block_height 30 → **not found**; step_width 10 → **not found**; step_depth 12 → **not found**; hole_diameter 8 → hole_1_diameter
- Flex test: 2/2 ok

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

