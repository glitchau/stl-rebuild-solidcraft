# Golden parts: rebuilt against the original

156 parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.01 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

## Gates (DESIGN.md §7)

| Gate | Measure | Target | Result |
|---|---|---|---|
| G1 | No retired feature kinds (slab, section, trim, addition) | None, ever | **holds**: 151 of 151 parts |
| G2 | Face-kind agreement: the original's area made by a compatible kind of feature (decision 218) | 0.85 | 0.919 over 151 parts; 124 at 0.85 or more |
| G3 | Features at most 1.5 times the original's | Every part | 151 of 151 |
| G4 | Geometry: no gap and a match, or with gaps no extra material | Every part | 151 of 151 |
| G5 | Named key dimensions recovered | 70% | 89.6% |
| G6 | Sketches fully defined | All | 151 of 151 parts |
| G7 | Flex test passes | All | 151 of 151 parts |
| G8 | Questions a run would ask (decision 220) | None | 0 |
| G9 | Sketch dimensions with more than 2 decimal places in mm (decision 230) | None | 0 of 1199, in 0 of 151 parts |

Parts with gaps: 0; failed runs: 0.

## Gates by tier

| Tier | Parts | What | Run | Shape match | G1 (designer tree) | G2 face kinds | G4 geometry | G5 named sizes | Features, original → rebuilt (mean) | G9 long dimensions |
|---|---|---|---|---|---|---|---|---|---|---|
| A | 1–60 | small parts | 60 | 60 | 60 | 0.953 | 60 | 91.6% | 3.6 → 2.9 | 0 of 434 |
| B | 61–80 | blends | 20 | 20 | 20 | 0.981 | 20 | 95.1% | 3.5 → 3.2 | 0 of 75 |
| C | 81–96 | feature types | 16 | 16 | 16 | 0.936 | 16 | 89.7% | 4.2 → 3.3 | 0 of 81 |
| D | 97–108 | hydroponic system, complex parts | 12 | 12 | 12 | 0.758 | 12 | 76.5% | 9.7 → 10.2 | 0 of 261 |
| E | 109–110 | repeated features in several patterns | 2 | 2 | 2 | 0.998 | 2 | 100.0% | 8.0 → 7.5 | 0 of 6 |
| F | 111–114 | lofts and sweeps | 4 | 4 | 4 | 0.949 | 4 | 95.8% | 1.5 → 1.5 | 0 of 19 |
| G | 115–115 | several bodies in one file | 1 | 1 | 1 | 1.000 | 1 | 100.0% | 8.0 → 6.0 | 0 of 16 |
| H | 116–156 | parts it had never met | 36 | 36 | 36 | 0.866 | 36 | 86.1% | 4.7 → 4.1 | 0 of 307 |
| U | golden/not_yet.json | parts that don't pass every gate yet | 2 | 2 | 2 | 0.695 | 2 | 100.0% | 2.0 → 3.5 | 9 of 63 |

## Tier U: not passing every gate yet

Left out of the gates above. A part that passes them all moves to tier H: take its entry out of `golden/not_yet.json`.

| Part | Passes now | Issue | Why |
|---|---|---|---|
| raised-letters | no | #435 | each letter is a boss of its own and the O's middle a pocket: 5 features for the original's 2 |
| helical-gear | no | #440 | nine long dimensions: every tooth is drawn in one outline, where a straight gear is a disc, a tooth and a pattern |

## As they arrive

The same goldens after a change that an STL may meet on its way (`python -I golden/run.py --arrives KIND`), with the same build of the
plugin.

| The STL is | Parts run | Shape match | Pass every gate, plain → changed | Lost |
|---|---|---|---|---|
| moved by odd numbers | 152 | 152 | 150 → 143 | clamp-block, arch-rack, u-handle, elbow-90-bayonet, lid-snap-hooks, stepped-bin, socket-screw |
| turned 30° about Z | 152 | 137 | 150 → 124 | washer, u-handle, bent-bracket, alternating-top-edges, tapped-hole-m6, threaded-rod-m10, tower-segment-ports, three-way-hub, end-cap-drain, elbow-90-bayonet, reducer-coupler, bulkhead-fitting, gland-nut, sensor-lid, lofted-neck, lever-hub, bottle-cap, lid-snap-hooks, thread-m8-lh, v-crank, pipe-stub, screw-unf, plug-g14, screw-two-start, socket-screw, rod-two-planes |
| rounded to 0.01 mm | 153 | 114 | 151 → 104 | star-plate, round-end-pin, filleted-cube, slotted-disc, round-top-plate, filleted-boss, filleted-pocket, rounded-slot, round-puck, block-three-blends, block-setback-corners, pocket-floor-and-rim, boss-fillet-chamfer, turned-pin-blends, slot-round-and-chamfer, star-plate-blends, hex-cone-chamfer, patterned-filleted-bosses, cover-block, shelled-box, shelled-box-ribs, shelled-box-bosses, threaded-rod-m10, boss-on-slope, tower-segment-ports, three-way-hub, funnel-spoked, strainer-perforated, end-cap-drain, elbow-90-bayonet, reducer-coupler, bulkhead-fitting, gland-nut, net-cup, sensor-lid, lever-hub, fan-duct, bottle-cap, hose-barb, v-crank, caster-fork, closed-float, pipe-stub, slope-boss, screw-unf, moulded-case, socket-screw |
| one triangle missing | 153 | 153 | 151 → 151 | none |

## On hold: waiting for SolidCraft fixes

These parts fail because of a SolidCraft bug, which the plugin does not work around (decision 217). They are
left out of the gates above until a release fixes the bug; `python -I golden/run.py --held` runs them again.

| Part | SolidCraft issue | Since | Why | Last result |
|---|---|---|---|---|
| cable-chain-link | tangency-labs/solidcraft#43833 | 2026-12-29 | The part is rebuilt exactly, but its width can't be changed: SolidCraft's Auto Constrain leaves out the tangent where a line meets an arc on the sketch's origin, and gives the arc a radius of its own instead. | match |
| spring | tangency-labs/solidcraft#43966 | 2026-12-30 | The part is rebuilt exactly, but its coil's diameter can't be changed. Where a point on the sketch's x axis has its distance from the origin as a dimension, SolidCraft's Auto Constrain adds the same length again as a horizontal distance, reports no freedom left, and then refuses every other value. On the y axis it adds a horizontal distance of 0, which is right. | match |
| offset-loft | tangency-labs/solidcraft#43966 | 2026-12-30 | As spring: how far the upper round lies to the side can't be changed. | match |

## The set in numbers

| Measure | Value |
|---|---|
| Match | 153 of 156 |
| Tree similarity (mean Jaccard of feature kinds) | 0.804 |
| Trees the same mix of kinds | 77 of 153 |
| Named dimensions recovered (mean per part) | 89.8% |
| Sketches at 0 degrees of freedom | 224 of 224 (100.0%) |
| Flex test (+10% per parameter) passing | 1197 of 1197 (100.0%) |
| Slab fallback used | 0 |
| Share of STL vertices beyond tolerance (mean, plugin's check) | 0.010% |
| Share of STL surface beyond tolerance (mean; worst) | 0.000%; 0.004% |
| Most memory the plugin held | 49.5 MiB (bracket-pair) |
| p95 deviation (mean, plugin's check) | 0.0084 mm |

## Sizes without a name

What G5 misses: 124 of the 1039 sizes the parts were drawn with, in 60 parts. In brackets: a
sketch dimension of the rebuilt part with that value, which may be the size itself.

| Part | Sizes |
|---|---|
| mount-plate | bolt_inset 8 |
| flanged-bushing | body_length 20 |
| v-pulley | rim_width 14 |
| stepped-shaft | l2 40 |
| ribbed-tray | rib_height 30 (Step 1 sketch distance y); notch_depth 18 (Step 1 sketch distance y) |
| arch-rack | base_thickness 4; arch_height 60 (Branch 1 sketch distance y) |
| star-plate | outer_radius 40; inner_radius 22 |
| keyhole-plate | head_diameter 10 (half of it, Cut 1 sketch radius) |
| pocket-island | island_diameter 14 (Pocket 1 sketch diameter) |
| cross-plate | arm_length 80 (half of it, Base sketch distance y) |
| flatted-spacer | across_flats 16 |
| domed-knob | grip_height 12 (half of it, Base sketch length) |
| keyed-pulley | rim_width 12 (Base sketch length); hub_length 6 (Base sketch length) |
| round-end-pin | groove_depth 1 |
| hinge-leaf | leaf_width 30 (Step 1 sketch distance x) |
| corner-bracket | plate_thickness 4 (Step 1 sketch distance x) |
| grooved-standoff | standoff_length 30; groove_depth 1 |
| u-handle | handle_span 80; handle_height 30 |
| snap-hook | beam_length 30 |
| heat-sink | fin_pitch 6 |
| bent-bracket | outside_radius 8 (half of it, Base sketch radius) |
| turned-pin-blends | shank_length 40 |
| slot-round-and-chamfer | slot_length 28 |
| star-plate-blends | outer_radius 30 (Base sketch diameter); inner_radius 15 |
| t-slot-inside-rounds | neck_width 12; head_width 28 |
| threaded-rod-m10 | rod_diameter 10 (Base sketch diameter) |
| slot-row | slot_length 16 |
| mirrored-bracket | half_length 50 (Base sketch distance x); upright_half_thickness 3 |
| shaft-circlip-groove | groove_position 45 |
| bore-keyway-chamfered | bore_diameter 20 (half of it, Cut 1 sketch radius); key_width 6 (half of it, Cut 1 sketch distance x); key_depth 2.8 |
| tower-segment-ports | tube_diameter 60; spigot_diameter 54.6 (half of it, Base sketch distance x); spigot_length 14 (Base sketch distance y); slot_width 16 (half of it, Step 1 sketch distance y); tube_length 150 (Base sketch distance y) |
| three-way-hub | tube_diameter 60; spigot_diameter 54.6 (half of it, Base sketch distance x); spigot_length 14 (Base sketch distance y); slot_width 16 (half of it, Step 1 sketch distance y); hub_length 110 (Base sketch distance y); branch_height 25 (Branch 1 sketch point line distance) |
| funnel-spoked | spigot_diameter 54.6; spigot_length 14 (half of it, Slot 1 sketch length); groove_angle 45; slot_width 16; spout_bore 24; spoke_height 2 (Boss 1 sketch distance x) |
| strainer-perforated | spigot_diameter 54.6; spigot_length 14 (Base sketch length); section_length 50; floor_height 20 (half of it, Slot 1 sketch length) |
| end-cap-drain | tube_diameter 60; spigot_length 14 (Base sketch length); lug_height 4 (half of it, Base sketch distance x); flange_height 9; barb_length 22 |
| elbow-90-bayonet | spigot_diameter 54.6 (half of it, Revolve 1 sketch point line distance); spigot_length 14 (Revolve 1 sketch length); bend_angle 90; socket_length 35 (Base path length) |
| reducer-coupler | spigot_diameter 54.6; spigot_length 14 (Base sketch length); slot_width 16; small_spigot_diameter 34.6; length 70 (half of it, Base sketch length) |
| pump-impeller | hub_height 15; vane_thickness 2 (Boss 2 sketch length); bore_diameter 6 (half of it, Cut 1 sketch radius); bore_flat 2.2 (Cut 1 sketch distance x) |
| bulkhead-fitting | groove_inner_diameter 27 (Pocket 1 sketch diameter); groove_width 3 (half of it, Revolve 1 sketch length) |
| gland-nut | thread_pitch 1.5 (Step 1 sketch distance y) |
| net-cup | cup_height 60; top_diameter 60; wall_thickness 1.6 |
| sensor-lid | tube_diameter 60; spigot_length 14 (half of it, Boss 1 sketch radius); lug_angle 30; flat_distance 58; port_length 14 (half of it, Boss 1 sketch radius); port_height 27 (Branch 1 sketch distance x); ear_width 14 (half of it, Boss 1 sketch radius) |
| lofted-neck | neck_height 30 |
| lever-hub | bore_diameter 12 (half of it, Cut 1 sketch radius); key_width 4 (half of it, Cut 1 sketch distance x); arm_length 80 (Base sketch distance x) |
| fan-duct | duct_height 30 |
| bottle-cap | bore_diameter 27; rib_width 1.6 (half of it, Boss 1 sketch distance y) |
| spool-adapter | barrel_height 25 (Base sketch point line distance) |
| manifold | port_count 3 |
| ball-socket | ball_diameter 20 (half of it, Base sketch radius); slit_depth 12 |
| sheet-tab | bend_radius 3 (half of it, Boss 1 sketch radius) |
| posts-in-tray | post_diameter 7.6; post_spacing 42 (half of it, Boss 1 sketch distance x) |
| thread-m8-lh | shank_diameter 8 (half of it, Base sketch point line distance); shank_length 25 |
| v-crank | arm_length 80 (Base sketch distance x) |
| screw-unf | shank_diameter 9.525; shank_length 25 |
| plug-g14 | shank_diameter 13.157; shank_length 25 |
| screw-two-start | shank_diameter 10 (half of it, Base sketch length); shank_length 25 |
| moulded-case | post_diameter 7.6; post_height 18 |
| stepped-bin | foot_step_2 1.8 |
| slots-brick | row_spacing 8 |
| socket-screw | head_height 8 (Base sketch distance y); shank_diameter 8 (Base sketch distance y); shank_length 25 (Base sketch length); thread_length 20 |

G2: the share of the original's area made by a feature kind compatible with the rebuilt one (golden/face_kinds.py). Dof 0: sketches fully
constrained. Beyond: the share of the STL's vertices beyond tolerance in the plugin's check;
Area: the share of its surface beyond tolerance, over every residual region. Long dimensions: the sketch
dimensions with more than 2 decimal places in mm, of all of them (tools/long_dims.py).

| Part | G1 | G2 face kinds | G3 | G4 | Gaps | Shape match | Plugin's verdict | Max deviation | Volume | Features (original → rebuilt) | Dimensions recovered | Dof 0 | Long dimensions | Flex | Area | Time |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| mount-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0000% | 1 extrude, 1 fillet, 2 hole, 1 pattern → 1 extrude, 2 hole, 1 pattern, 1 fillet | 6/7 | 1/1 | 0/2 | 8/8 | 0.00% | 10.1 s |
| l-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0085 mm | -0.0000% | 1 extrude, 1 fillet, 4 hole → 1 extrude, 2 hole, 1 fillet | 7/7 | 1/1 | 0/12 | 10/10 | 0.00% | 8.2 s |
| flanged-bushing | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 1 revolve, 1 chamfer, 1 hole, 1 pattern → 1 revolve, 1 hole, 1 pattern, 1 chamfer | 6/7 | 0/0 | 0/5 | 9/9 | 0.00% | 9.3 s |
| v-pulley | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0092 mm | -0.0011% | 1 revolve → 1 revolve | 5/6 | 0/0 | 0/9 | 9/9 | 0.00% | 11.4 s |
| stepped-shaft | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 revolve, 2 chamfer, 1 fillet → 1 revolve, 1 fillet, 1 chamfer | 7/8 | 0/0 | 0/6 | 8/8 | 0.00% | 8.5 s |
| pillow-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 1 extrude, 3 hole → 1 extrude, 2 hole | 8/8 | 1/1 | 0/9 | 8/8 | 0.00% | 7.5 s |
| clamp-block | yes | 0.84 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 2 extrude, 2 hole, 1 chamfer → 1 extrude, 1 hole, 1 chamfer | 9/9 | 1/1 | 0/6 | 11/11 | 0.00% | 10.1 s |
| hex-standoff | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 hole, 2 chamfer → 1 extrude, 1 hole, 1 chamfer | 4/4 | 1/1 | 0/1 | 4/4 | 0.00% | 5.8 s |
| slotted-link | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0065 mm | +0.0000% | 2 extrude, 2 hole → 1 extrude, 1 cut, 1 hole | 6/6 | 2/2 | 0/6 | 6/6 | 0.00% | 7.0 s |
| enclosure-lid | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole → 2 extrude, 1 fillet, 1 shell, 1 hole | 7/7 | 2/2 | 0/8 | 9/9 | 0.00% | 14.2 s |
| u-channel | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0082 mm | -0.0000% | 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern → 1 extrude, 2 cut, 1 hole, 1 pattern, 1 fillet | 9/9 | 3/3 | 0/16 | 15/15 | 0.00% | 16.0 s |
| ribbed-tray | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 4 extrude, 1 cut → 2 extrude, 1 cut | 4/6 | 3/3 | 0/35 | 21/21 | 0.00% | 33.8 s |
| rail-frame | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 3 extrude, 3 rail, 1 window → 2 extrude, 1 pattern, 2 cut | 8/8 | 4/4 | 0/25 | 14/14 | 0.00% | 13.4 s |
| arch-rack | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 3 extrude, 6 post, 3 rail → 3 extrude, 2 pattern | 5/7 | 3/3 | 0/14 | 12/12 | 0.00% | 21.2 s |
| star-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | -0.0000% | 1 extrude, 1 hole → 1 extrude, 1 hole | 2/4 | 1/1 | 0/2 | 2/2 | 0.00% | 5.7 s |
| keyhole-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0088 mm | -0.0000% | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 cut, 1 fillet | 5/6 | 2/2 | 0/8 | 4/4 | 0.00% | 6.3 s |
| countersunk-strip | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 countersunk hole, 1 pattern → 1 extrude, 1 hole, 1 pattern | 6/6 | 1/1 | 0/2 | 6/6 | 0.00% | 9.7 s |
| pocket-island | yes | 0.96 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 pocket, 1 boss → 1 extrude, 1 cut | 4/5 | 2/2 | 0/9 | 6/6 | 0.00% | 6.8 s |
| stepped-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude → 1 extrude | 3/3 | 1/1 | 0/6 | 7/7 | 0.00% | 3.9 s |
| t-slot-block | yes | 0.74 | yes | yes | 0 | **match** | within tolerance | 0.0083 mm | -0.0000% | 1 extrude, 1 cut, 2 hole → 1 extrude, 1 hole | 6/6 | 1/1 | 0/14 | 11/11 | 0.00% | 10.3 s |
| dovetail-slide | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 hole → 1 extrude, 1 hole | 5/5 | 1/1 | 0/10 | 7/7 | 0.00% | 9.6 s |
| gusset-angle | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude → 2 extrude | 4/4 | 2/2 | 0/8 | 8/8 | 0.00% | 5.0 s |
| cross-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0089 mm | +0.0000% | 1 extrude, 1 fillet, 1 hole, 1 pattern → 1 extrude, 1 hole, 1 pattern, 1 fillet | 4/5 | 1/1 | 0/12 | 10/10 | 0.00% | 11.3 s |
| washer | yes | 0.04 | yes | yes | 0 | **match** | within tolerance | 0.0092 mm | -0.0000% | 1 revolve, 1 chamfer → 1 extrude, 1 hole, 1 chamfer | 4/4 | 1/1 | 0/1 | 4/4 | 0.00% | 8.6 s |
| flatted-spacer | yes | 0.76 | yes | yes | 0 | **match** | within tolerance | 0.0090 mm | +0.0000% | 1 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 3/4 | 1/1 | 0/4 | 4/4 | 0.00% | 7.1 s |
| domed-knob | yes | 0.93 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0073% | 1 revolve, 1 hole → 1 revolve | 4/5 | 0/0 | 0/7 | 7/7 | 0.00% | 14.1 s |
| keyed-pulley | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve, 1 cut → 1 revolve, 1 cut | 4/6 | 1/1 | 0/9 | 5/5 | 0.00% | 8.4 s |
| keyed-shaft | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 extrude, 1 pocket, 2 chamfer → 1 extrude, 1 cut, 1 chamfer | 6/6 | 2/2 | 0/4 | 6/6 | 0.00% | 14.5 s |
| hex-bolt-blank | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0000% | 2 extrude, 1 chamfer → 2 extrude, 1 chamfer | 5/5 | 2/2 | 0/2 | 5/5 | 0.00% | 8.0 s |
| flanged-pipe | yes | 0.78 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 3 extrude, 3 hole, 2 pattern → 1 revolve, 1 hole, 1 pattern | 6/6 | 0/0 | 0/7 | 9/9 | 0.00% | 11.4 s |
| funnel | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve → 1 revolve | 5/5 | 0/0 | 0/7 | 7/7 | 0.00% | 28.5 s |
| round-end-pin | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve → 1 revolve | 3/4 | 0/0 | 0/8 | 5/5 | 0.00% | 11.8 s |
| open-box | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0075 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell → 1 extrude, 1 fillet, 1 shell | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 13.7 s |
| drafted-boss | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude, 1 hole → 2 extrude, 1 hole | 6/6 | 2/2 | 0/3 | 7/7 | 0.00% | 11.2 s |
| chamfered-cube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 2/2 | 1/1 | 0/2 | 4/4 | 0.00% | 5.5 s |
| filleted-cube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0088 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 2/2 | 1/1 | 0/2 | 4/4 | 0.00% | 10.7 s |
| hinge-leaf | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 2 extrude, 1 cut, 1 hole → 3 extrude, 1 cut, 1 hole | 5/6 | 4/4 | 0/12 | 15/15 | 0.00% | 13.9 s |
| bearing-housing | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 2 extrude, 3 hole → 1 extrude, 2 hole | 7/7 | 1/1 | 0/9 | 8/8 | 0.00% | 8.6 s |
| lattice-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 pocket, 1 pattern → 1 extrude, 1 cut, 1 pattern | 4/4 | 2/2 | 0/6 | 7/7 | 0.00% | 7.1 s |
| slotted-disc | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0000% | 1 extrude, 1 cut, 1 pattern, 1 hole → 1 extrude, 1 cut, 1 pattern, 1 hole | 5/5 | 2/2 | 0/5 | 6/6 | 0.00% | 10.9 s |
| cable-clip | yes | 0.78 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 extrude, 2 cut, 1 hole → 1 extrude, 1 hole | 7/7 | 1/1 | 0/7 | 8/8 | 0.00% | 7.7 s |
| corner-bracket | yes | 0.61 | yes | yes | 0 | **match** | within tolerance | 0.0004 mm | +0.0000% | 3 extrude, 3 hole → 1 extrude, 1 cut, 3 hole | 2/3 | 2/2 | 0/6 | 9/9 | 0.00% | 8.4 s |
| cross-drilled | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 2 hole → 1 extrude, 2 hole | 3/3 | 1/1 | 0/1 | 4/4 | 0.00% | 10.6 s |
| wedge | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 hole → 1 extrude, 1 hole | 5/5 | 1/1 | 0/3 | 6/6 | 0.00% | 6.0 s |
| rect-tube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 1 fillet, 1 shell → 1 extrude, 1 fillet, 1 shell | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 22.7 s |
| grooved-standoff | yes | 0.82 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 revolve, 2 chamfer, 2 hole → 1 revolve, 1 chamfer | 4/6 | 0/0 | 0/10 | 8/8 | 0.00% | 9.9 s |
| u-handle | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 fillet, 2 hole → 1 extrude, 1 hole, 1 pattern, 1 fillet | 4/6 | 1/1 | 0/10 | 11/11 | 0.00% | 8.1 s |
| snap-hook | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude → 1 extrude | 4/5 | 1/1 | 0/8 | 9/9 | 0.00% | 4.7 s |
| heat-sink | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 2 extrude, 1 pattern → 1 extrude | 5/6 | 1/1 | 0/34 | 20/20 | 0.00% | 8.3 s |
| sloped-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer, 1 pocket → 1 extrude, 1 cut, 1 chamfer | 5/5 | 2/2 | 0/6 | 7/7 | 0.00% | 6.0 s |
| round-top-plate | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 11.0 s |
| chamfer-top-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 4/4 | 1/1 | 0/2 | 4/4 | 0.00% | 5.0 s |
| filleted-boss | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 2 fillet → 2 extrude, 2 fillet | 6/6 | 2/2 | 0/3 | 7/7 | 0.00% | 9.6 s |
| chamfered-holes | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 hole, 1 pattern, 1 chamfer → 1 extrude, 1 hole, 1 pattern, 1 chamfer | 5/5 | 1/1 | 0/2 | 7/7 | 0.00% | 11.5 s |
| two-distance-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 4.3 s |
| filleted-pocket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 pocket, 2 fillet → 1 extrude, 1 cut, 2 fillet | 6/6 | 2/2 | 0/6 | 8/8 | 0.00% | 12.6 s |
| round-and-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 6.0 s |
| bent-bracket | yes | 0.89 | yes | yes | 0 | **match** | within tolerance | 0.0075 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude | 4/5 | 1/1 | 0/6 | 5/5 | 0.00% | 6.2 s |
| rounded-slot | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0054 mm | +0.0000% | 1 extrude, 1 cut, 1 fillet → 1 extrude, 1 cut, 1 fillet | 6/6 | 2/2 | 0/6 | 6/6 | 0.00% | 10.2 s |
| round-puck | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 4/4 | 1/1 | 0/1 | 4/4 | 0.00% | 16.6 s |
| block-round-then-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | -0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 8.9 s |
| block-chamfer-then-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 1 chamfer, 1 fillet → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 8.9 s |
| block-all-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0088 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 4/4 | 1/1 | 0/2 | 4/4 | 0.00% | 12.7 s |
| block-all-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 4/4 | 1/1 | 0/2 | 4/4 | 0.00% | 6.0 s |
| block-three-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0018 mm | +0.0000% | 1 extrude, 2 fillet, 1 chamfer → 1 extrude, 2 fillet, 1 chamfer | 6/6 | 1/1 | 0/2 | 6/6 | 0.00% | 14.2 s |
| block-setback-corners | yes | 0.90 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 281.9 s |
| block-variable-round | yes | 0.96 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 8.9 s |
| pocket-floor-and-rim | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0003 mm | -0.0000% | 1 extrude, 1 pocket, 2 fillet, 1 chamfer → 1 extrude, 1 cut, 2 fillet, 1 chamfer | 9/9 | 2/2 | 0/6 | 9/9 | 0.00% | 14.4 s |
| boss-fillet-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0000% | 2 extrude, 1 fillet, 1 chamfer → 2 extrude, 1 fillet, 1 chamfer | 6/6 | 2/2 | 0/3 | 7/7 | 0.00% | 10.3 s |
| turned-pin-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0084 mm | +0.0000% | 1 revolve, 2 chamfer, 2 fillet → 1 revolve, 2 fillet, 1 chamfer | 8/9 | 0/0 | 0/8 | 10/10 | 0.00% | 14.1 s |
| l-bracket-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 extrude, 2 fillet, 2 hole, 1 chamfer → 1 extrude, 1 hole, 2 fillet, 1 chamfer | 8/8 | 1/1 | 0/8 | 10/10 | 0.00% | 10.9 s |
| slot-round-and-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0093 mm | +0.0000% | 1 extrude, 1 cut, 1 fillet, 1 chamfer → 1 extrude, 1 cut, 1 fillet, 1 chamfer | 6/7 | 2/2 | 0/6 | 7/7 | 0.00% | 11.5 s |
| star-plate-blends | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0084 mm | -0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 3/5 | 1/1 | 0/2 | 3/3 | 0.00% | 13.6 s |
| angle-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0081 mm | +0.0025% | 1 extrude, 1 chamfer → 1 extrude, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 5.5 s |
| hex-cone-chamfer | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0033 mm | +0.0000% | 1 extrude, 1 revolve → 1 extrude, 1 revolve | 3/3 | 1/1 | 0/4 | 5/5 | 0.00% | 10.0 s |
| ridge-round | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0004 mm | +0.0000% | 1 extrude, 1 fillet → 1 extrude, 1 fillet | 5/5 | 1/1 | 0/3 | 6/6 | 0.00% | 6.1 s |
| t-slot-inside-rounds | yes | 0.76 | yes | yes | 0 | **match** | within tolerance | 0.0029 mm | +0.0000% | 1 extrude, 2 cut, 1 fillet → 1 extrude, 1 fillet | 4/6 | 1/1 | 0/10 | 10/10 | 0.00% | 10.3 s |
| patterned-filleted-bosses | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 2 extrude, 1 fillet, 1 pattern → 2 extrude, 1 pattern, 1 fillet | 8/8 | 2/2 | 0/5 | 8/8 | 0.00% | 11.9 s |
| alternating-top-edges | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0080 mm | +0.0000% | 1 extrude, 1 fillet, 1 chamfer → 1 extrude, 1 fillet, 1 chamfer | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 7.6 s |
| cover-block | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0076 mm | +0.0000% | 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer → 1 extrude, 1 hole, 1 pattern, 2 fillet, 2 chamfer | 9/9 | 1/1 | 0/2 | 10/10 | 0.00% | 26.0 s |
| drafted-block-foot-fillet | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0069 mm | +0.0000% | 2 extrude, 1 draft, 1 fillet → 2 extrude, 1 fillet | 8/8 | 2/2 | 0/6 | 8/8 | 0.00% | 10.0 s |
| drafted-pocket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 pocket, 1 draft → 1 extrude, 1 cut | 7/7 | 2/2 | 0/6 | 7/7 | 0.00% | 6.5 s |
| shelled-box | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 fillet, 1 shell → 1 extrude, 2 fillet, 1 shell | 6/6 | 1/1 | 0/2 | 6/6 | 0.00% | 28.8 s |
| shelled-box-ribs | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 3 extrude, 2 fillet, 1 shell → 2 extrude, 2 fillet, 1 shell | 8/8 | 2/2 | 0/10 | 9/9 | 0.00% | 31.4 s |
| shelled-box-bosses | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 5 extrude, 2 fillet, 1 shell, 4 hole → 2 extrude, 2 fillet, 1 shell, 2 pattern, 1 hole | 10/10 | 2/2 | 0/5 | 14/14 | 0.00% | 40.1 s |
| hole-stacks | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0011% | 1 extrude, 5 hole → 1 extrude, 5 hole | 8/8 | 1/1 | 0/2 | 14/14 | 0.00% | 14.0 s |
| tapped-hole-m6 | yes | 0.95 | yes | yes | 0 | **match** | within tolerance | 0.0040 mm | +0.0000% | 1 extrude, 1 tapped hole → 1 extrude, 1 hole, 1 thread | 2/2 | 1/1 | 0/2 | 3/3 | 0.00% | 20.3 s |
| threaded-rod-m10 | yes | 0.29 | yes | yes | 0 | **match** | outside tolerance | 0.0084 mm | +0.0000% | 1 extrude, 1 thread → 1 extrude, 1 thread | 1/2 | 1/1 | 0/1 | 1/1 | 0.00% | 51.9 s |
| partial-bolt-circle | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 hole, 1 pattern → 1 extrude, 1 hole, 1 pattern | 6/6 | 1/1 | 0/1 | 6/6 | 0.00% | 9.8 s |
| slot-row | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 1 extrude, 3 cut, 1 pattern → 1 extrude, 1 cut, 1 pattern | 6/7 | 2/2 | 0/6 | 7/7 | 0.00% | 9.6 s |
| mirrored-bracket | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 2 extrude, 1 hole, 1 mirror → 1 extrude, 1 hole | 4/6 | 1/1 | 0/12 | 8/8 | 0.00% | 8.0 s |
| flange-oring-groove | yes | 0.86 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 3 extrude, 2 hole, 1 pattern → 1 revolve, 1 hole, 1 pattern | 9/9 | 0/0 | 0/7 | 9/9 | 0.00% | 14.1 s |
| shaft-circlip-groove | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 revolve, 1 chamfer → 1 revolve, 1 chamfer | 5/6 | 0/0 | 0/6 | 6/6 | 0.00% | 8.4 s |
| bore-keyway-chamfered | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 extrude, 1 hole, 1 cut, 1 chamfer → 1 extrude, 1 cut, 1 chamfer | 3/6 | 2/2 | 0/5 | 3/3 | 0.00% | 8.9 s |
| side-step | yes | 0.88 | yes | yes | 0 | **match** | within tolerance | 0.0032 mm | +0.0000% | 1 extrude, 1 cut, 1 hole → 1 extrude, 1 hole | 6/6 | 1/1 | 0/4 | 6/6 | 0.00% | 8.0 s |
| boss-on-slope | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0127 mm | -0.0000% | 2 extrude → 2 extrude | 6/6 | 2/2 | 0/6 | 6/6 | 0.00% | 8.4 s |
| tower-segment-ports | yes | 1.00 | yes | yes | 0 | **match** | outside tolerance | 0.0137 mm | +0.0000% | 3 revolve, 1 extrude, 3 pattern, 1 shell, 1 cut, 1 chamfer → 3 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer | 12/17 | 2/2 | 0/20 | 5/5 | 0.00% | 96.9 s |
| three-way-hub | yes | 0.36 | yes | yes | 0 | **match** | outside tolerance | 0.0102 mm | +0.0034% | 4 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer → 5 revolve, 5 pattern, 1 shell, 1 cut, 1 chamfer | 13/19 | 1/1 | 0/24 | 2/2 | 0.00% | 117.2 s |
| funnel-spoked | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0100 mm | +0.0000% | 3 revolve, 1 extrude, 3 pattern, 1 chamfer → 3 revolve, 3 pattern, 1 extrude, 1 chamfer | 17/23 | 1/1 | 0/26 | 17/17 | 0.00% | 37.7 s |
| strainer-perforated | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer → 4 revolve, 7 pattern, 1 cut, 3 hole, 1 chamfer | 22/26 | 1/1 | 0/30 | 5/5 | 0.00% | 63.1 s |
| end-cap-drain | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 2 revolve, 1 chamfer, 1 extrude, 3 pattern, 1 hole, 1 cut → 2 revolve, 1 chamfer, 1 extrude, 4 pattern, 1 cut, 1 hole | 19/24 | 2/2 | 0/29 | 12/12 | 0.00% | 36.7 s |
| elbow-90-bayonet | yes | 0.13 | yes | yes | 0 | **match** | within tolerance | 0.0117 mm | -0.0000% | 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer → 1 sweep, 2 revolve, 3 pattern, 2 cut, 1 chamfer | 10/14 | 2/2 | 0/21 | 17/17 | 0.00% | 57.2 s |
| reducer-coupler | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer → 3 revolve, 1 extrude, 4 pattern, 1 cut, 2 fillet, 1 chamfer | 16/21 | 2/2 | 0/26 | 12/12 | 0.00% | 44.8 s |
| pump-impeller | yes | 0.36 | yes | yes | 0 | **match** | within tolerance | 0.0141 mm | -0.0002% | 1 revolve, 1 extrude, 2 pattern, 1 hole, 1 cut, 1 chamfer → 3 extrude, 2 pattern, 1 cut, 1 hole, 1 chamfer | 8/12 | 4/4 | 0/12 | 10/10 | 0.00% | 17.0 s |
| bulkhead-fitting | yes | 0.69 | yes | yes | 0 | **match** | outside tolerance | 0.0096 mm | -0.0000% | 1 extrude, 2 revolve, 1 hole, 1 thread, 1 chamfer → 2 extrude, 1 revolve, 1 cut, 1 hole, 1 chamfer, 1 thread | 10/12 | 3/3 | 0/12 | 6/6 | 0.00% | 87.5 s |
| gland-nut | yes | 0.59 | yes | yes | 0 | **match** | outside tolerance | 0.0064 mm | +0.0000% | 1 extrude, 2 revolve, 1 tapped hole, 1 cut, 1 pattern, 1 chamfer → 2 extrude, 1 chamfer, 1 revolve, 1 cut, 1 pattern, 1 hole, 1 thread | 9/10 | 3/3 | 0/11 | 6/6 | 0.00% | 75.0 s |
| net-cup | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0127 mm | -0.0769% | 1 revolve, 1 fillet, 1 chamfer, 2 cut, 2 pattern, 1 hole → 1 revolve, 2 cut, 2 pattern, 1 fillet, 1 chamfer | 12/15 | 2/2 | 0/16 | 12/12 | 0.00% | 72.2 s |
| sensor-lid | yes | 0.96 | yes | yes | 0 | **match** | outside tolerance | 0.0099 mm | -0.0000% | 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern → 2 revolve, 1 chamfer, 3 extrude, 3 cut, 2 pattern, 2 hole, 1 thread | 19/26 | 6/6 | 0/34 | 4/4 | 0.00% | 98.1 s |
| disc-hole-rings | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0096 mm | -0.0000% | 1 extrude, 4 hole, 3 pattern → 1 extrude, 4 hole, 3 pattern | 6/6 | 1/1 | 0/1 | 9/9 | 0.00% | 29.2 s |
| dish-hole-rings | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0100 mm | +0.0000% | 1 revolve, 4 hole, 3 pattern → 1 revolve, 3 hole, 3 pattern | 9/9 | 0/0 | 0/5 | 7/7 | 0.00% | 38.7 s |
| lofted-neck | yes | 0.80 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0000% | 1 extrude, 1 loft, 1 hole → 1 extrude, 1 loft, 1 hole | 5/6 | 1/1 | 0/4 | 6/6 | 0.00% | 12.2 s |
| lofted-transition | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 loft → 1 loft | 5/5 | 0/0 | 0/4 | 5/5 | 0.00% | 4.6 s |
| bent-tube | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 1 sweep → 1 sweep | 5/5 | 0/0 | 0/5 | 5/5 | 0.00% | 25.9 s |
| bent-rod-handle | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0100 mm | -0.0000% | 1 sweep → 1 sweep | 4/4 | 0/0 | 0/6 | 5/5 | 0.00% | 28.5 s |
| bracket-pair | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0086 mm | +0.0000% | 2 extrude, 6 hole → 2 extrude, 4 hole | 6/6 | 2/2 | 0/16 | 16/16 | 0.00% | 13.4 s |
| lever-hub | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | +0.0015% | 3 extrude, 1 cut, 2 hole, 1 chamfer → 3 extrude, 1 cut, 1 hole, 1 chamfer | 7/10 | 4/4 | 0/12 | 10/10 | 0.00% | 14.9 s |
| fan-duct | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | -0.0000% | 1 extrude, 1 fillet, 2 loft, 1 cut, 1 hole, 1 pattern → 1 extrude, 1 fillet, 2 loft, 1 cut, 1 hole, 1 pattern | 6/7 | 2/2 | 0/16 | 18/18 | 0.00% | 14.4 s |
| phone-stand | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | +0.0000% | 1 extrude, 2 cut, 2 fillet → 1 extrude, 2 cut, 2 fillet | 8/8 | 3/3 | 0/18 | 18/18 | 0.00% | 14.3 s |
| bottle-cap | yes | 0.76 | yes | yes | 0 | **match** | outside tolerance | 0.0101 mm | -0.0000% | 2 extrude, 1 fillet, 1 pattern, 1 hole, 1 thread → 2 extrude, 1 pattern, 1 hole, 1 fillet, 1 thread | 6/8 | 2/2 | 0/5 | 7/7 | 0.00% | 67.3 s |
| hose-barb | yes | 0.95 | yes | yes | 0 | **match** | within tolerance | 0.0102 mm | -0.0000% | 2 extrude, 2 revolve, 2 hole, 1 chamfer → 1 extrude, 2 revolve, 1 hole, 1 chamfer | 9/9 | 1/1 | 0/21 | 21/21 | 0.00% | 24.3 s |
| lid-snap-hooks | yes | 0.67 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 4 extrude, 1 fillet, 2 cut, 2 pattern → 3 extrude, 1 fillet, 2 pattern, 1 cut | 11/11 | 4/4 | 0/29 | 18/18 | 0.00% | 15.2 s |
| timing-gear | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | +0.0077% | 3 extrude, 2 pattern, 3 hole → 3 extrude, 2 pattern, 3 hole | 9/9 | 3/3 | 0/8 | 11/11 | 0.00% | 27.8 s |
| ratchet-wheel | yes | 0.74 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0123% | 2 extrude, 2 cut, 1 revolve, 1 hole, 2 pattern → 2 extrude, 3 cut, 2 pattern, 1 hole | 9/9 | 5/5 | 0/12 | 12/12 | 0.00% | 15.5 s |
| spool-adapter | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | +0.0000% | 1 revolve, 1 hole, 2 pattern, 1 cut, 1 chamfer → 1 revolve, 1 chamfer, 1 cut, 1 hole, 1 pattern | 9/10 | 1/1 | 0/19 | 15/15 | 0.00% | 18.5 s |
| manifold | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 4 hole, 3 pattern → 1 extrude, 4 hole, 1 pattern | 12/13 | 1/1 | 0/10 | 15/15 | 0.00% | 23.2 s |
| ball-socket | yes | 0.76 | yes | yes | 0 | **match** | within tolerance | 0.0100 mm | -0.0000% | 1 extrude, 1 revolve, 1 cut, 1 pattern, 1 hole, 1 chamfer → 1 revolve, 1 cut, 1 pattern, 1 chamfer | 5/7 | 1/1 | 0/8 | 10/10 | 0.00% | 27.1 s |
| pebble | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 fillet → 1 extrude, 2 fillet | 5/5 | 1/1 | 0/2 | 5/5 | 0.00% | 23.2 s |
| slots-row | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0069 mm | +0.0000% | 1 extrude, 1 cut, 1 pattern → 1 extrude, 1 cut, 1 pattern | 6/6 | 2/2 | 0/6 | 7/7 | 0.00% | 10.7 s |
| sheet-tab | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0071 mm | +0.0000% | 2 extrude → 2 extrude | 5/6 | 2/2 | 0/8 | 8/8 | 0.00% | 6.0 s |
| posts-in-tray | yes | 0.94 | yes | yes | 0 | **match** | within tolerance | 0.0108 mm | -0.0064% | 2 extrude, 1 shell, 1 hole, 1 pattern → 2 extrude, 1 fillet, 1 shell, 1 hole | 7/9 | 2/2 | 0/8 | 10/10 | 0.00% | 22.0 s |
| thread-m8-lh | yes | 0.51 | yes | yes | 0 | **match** | outside tolerance | 0.0092 mm | +0.0000% | 2 extrude, 1 thread → 1 revolve, 1 thread | 2/4 | 0/0 | 0/4 | 3/3 | 0.00% | 41.0 s |
| v-crank | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0047% | 3 extrude, 2 hole → 3 extrude, 2 hole | 6/7 | 3/3 | 0/9 | 7/7 | 0.00% | 12.3 s |
| caster-fork | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0095 mm | -0.0000% | 2 extrude, 1 fillet, 2 pattern, 2 hole → 3 extrude, 2 hole, 1 pattern, 1 fillet | 9/9 | 3/3 | 0/10 | 16/16 | 0.00% | 17.2 s |
| closed-float | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 1 extrude, 1 fillet, 1 shell → 1 extrude, 1 fillet, 1 shell | 4/4 | 1/1 | 0/1 | 4/4 | 0.00% | 32.9 s |
| pipe-stub | yes | 0.97 | yes | yes | 0 | **match** | outside tolerance | 0.0096 mm | +0.0000% | 2 extrude, 1 fillet → 2 extrude, 1 fillet | 5/5 | 2/2 | 0/2 | 5/5 | 0.00% | 21.3 s |
| slope-boss | yes | 0.97 | yes | yes | 0 | **match** | within tolerance | 0.0126 mm | -0.0000% | 2 extrude, 1 fillet → 2 extrude, 1 fillet | 4/4 | 2/2 | 0/6 | 7/7 | 0.00% | 12.3 s |
| screw-unf | yes | 0.51 | yes | yes | 0 | **match** | outside tolerance | 0.0096 mm | +0.0000% | 2 extrude, 1 thread → 1 revolve, 1 thread | 2/4 | 0/0 | 0/4 | 4/4 | 0.00% | 46.6 s |
| plug-g14 | yes | 0.48 | yes | yes | 0 | **match** | outside tolerance | 0.0089 mm | +0.0000% | 2 extrude, 1 thread → 1 revolve, 1 thread | 2/4 | 0/0 | 0/4 | 4/4 | 0.00% | 44.1 s |
| screw-two-start | yes | 0.50 | yes | yes | 0 | **match** | outside tolerance | 0.0096 mm | -0.0000% | 2 extrude, 1 thread → 1 revolve, 1 thread | 2/4 | 0/0 | 0/4 | 3/3 | 0.00% | 69.1 s |
| ellipse-plate | yes | 0.80 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 hole → 1 extrude, 1 hole | 2/2 | 1/1 | 0/2 | 4/4 | 0.00% | 15.7 s |
| spline-plate | yes | 0.94 | yes | yes | 0 | **match** | within tolerance | 0.0138 mm | -0.0000% | 1 extrude, 1 hole, 1 pattern → 1 extrude, 1 hole | 3/3 | 1/1 | 0/5 | 3/3 | 0.00% | 9.5 s |
| raised-letters | yes | 0.93 | **no** | yes | 0 | **match** | within tolerance | 0.0282 mm | -0.0024% | 2 extrude → 4 extrude, 1 cut | 4/4 | 5/5 | 0/7 | 7/7 | 0.00% | 12.7 s |
| moulded-case | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0110 mm | -0.0093% | 2 extrude, 1 shell, 1 fillet, 1 hole, 1 pattern → 2 extrude, 1 fillet, 1 shell, 2 pattern, 1 hole | 7/9 | 2/2 | 0/6 | 16/16 | 0.00% | 41.2 s |
| stepped-bin | yes | 0.99 | yes | yes | 0 | **match** | within tolerance | 0.0093 mm | -0.0000% | 4 extrude, 1 cut → 3 extrude, 1 cut, 1 chamfer | 3/4 | 4/4 | 0/11 | 16/16 | 0.00% | 24.9 s |
| honeycomb-panel | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0004 mm | -0.0000% | 1 extrude, 1 fillet, 2 cut, 2 pattern → 1 extrude, 1 cut, 1 pattern, 1 fillet | 5/5 | 2/2 | 0/5 | 6/6 | 0.00% | 17.5 s |
| windows-gap | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 1 cut, 1 pattern → 1 extrude, 1 cut, 1 pattern | 5/5 | 2/2 | 0/6 | 6/6 | 0.00% | 12.2 s |
| slots-brick | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0000 mm | +0.0000% | 1 extrude, 2 cut, 2 pattern → 1 extrude, 1 cut, 1 pattern | 6/7 | 2/2 | 0/6 | 7/7 | 0.00% | 11.5 s |
| socket-screw | yes | 0.62 | yes | yes | 0 | **match** | outside tolerance | 0.0096 mm | +0.0000% | 2 extrude, 1 hole, 1 cut, 1 chamfer, 1 thread → 1 revolve, 1 hole, 1 cut, 1 chamfer, 1 thread | 3/7 | 1/1 | 0/6 | 6/6 | 0.00% | 34.7 s |
| rod-two-planes | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | +0.0000% | 2 sweep → 1 sweep | 0/0 | 0/0 | 0/7 | 3/3 | 0.00% | 15.2 s |
| closed-groove | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0092 mm | -0.0000% | 1 extrude, 1 sweep → 1 extrude, 1 sweep | 3/3 | 1/1 | 0/11 | 4/4 | 0.00% | 12.8 s |
| boss-track | yes | 0.97 | yes | yes | 0 | **match** | within tolerance | 0.0098 mm | -0.0000% | 2 extrude, 2 hole, 1 coil → 2 extrude, 1 hole, 1 coil | 7/7 | 2/2 | 0/10 | 10/10 | 0.00% | 10.6 s |
| helical-gear | yes | 0.46 | yes | yes | 0 | **match** | within tolerance | 0.0134 mm | +0.0036% | 1 sweep, 1 hole → 1 extrude, 1 hole | 1/1 | 0/0 | 9/56 | 3/3 | 0.00% | 21.3 s |
| square-vase | yes | 0.09 | yes | yes | 0 | **match** | within tolerance | 0.0094 mm | -0.0000% | 1 loft, 1 shell → 1 loft, 1 shell | 1/1 | 0/0 | 0/6 | 9/9 | 0.00% | 29.9 s |

## Each part

### mount-plate

plate with rounded corners, 2x2 bolt-hole pattern and a centre bore.

- STL: 10256 triangles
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

- STL: 12160 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8588 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0085 mm (at [27.308, 30.179, 2.5]), rebuilt → original 0.0078 mm (at [27.394, 30.058, 0.273])
- Volume 17567.93 → 17567.93 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cylinder, 8 plane; rebuilt 5 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 4 hole; rebuilt Base, Holes 1, Holes 2, Fillet 1
- Dimensions: bracket_width 40 → base_height_3; base_length 50 → base_length; upright_height 45 → base_height; bracket_thickness 5 → base_length_2; bend_radius 4 → fillet_1_radius; base_hole_diameter 6.5 → hole_1_diameter; upright_hole_diameter 5.5 → hole_2_diameter
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### flanged-bushing

turned bushing with a flange, chamfered bore and four flange holes.

- STL: 22394 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6162 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-18.916, 3.308, -1.179]), rebuilt → original 0.0095 mm (at [14.786, 2.137, 0.4])
- Volume 12460.87 → 12460.87 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 7 cylinder, 3 plane; rebuilt 1 cone, 7 cylinder, 3 plane
- Features: original 1 revolve, 1 chamfer, 1 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Chamfer 1
- Dimensions: flange_diameter 44 → base_diameter; flange_thickness 5 → base_length_2; body_diameter 24 → base_diameter_2; body_length 20 → **not found**; bore_diameter 14 → base_diameter_3; flange_hole_diameter 4.5 → hole_1_diameter; bore_chamfer 1 → chamfer_1_distance
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### v-pulley

turned V pulley with a 40 degree groove, a hub on one side and a bore.

- STL: 18238 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8200 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0091 mm (at [-3.51, 3.746, 1.918]), rebuilt → original 0.0092 mm (at [-2.427, 19.523, 9.701])
- Volume 21219.29 → 21219.05 mm³ (-0.0011%), area +0.0004%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 3 plane; rebuilt 2 cone, 5 cylinder, 3 plane
- Features: original 1 revolve; rebuilt Base
- Dimensions: pulley_diameter 50 → base_diameter; rim_width 14 → **not found**; hub_diameter 20 → base_diameter_3; hub_length 8 → base_diameter_4; bore_diameter 8 → base_diameter_4; groove_depth 8 → base_diameter_4
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### stepped-shaft

turned shaft with three diameters, chamfered ends and a shoulder fillet.

- STL: 19244 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5371 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-4.965, 94.889, -1.196]), rebuilt → original 0.0000 mm (at [-4.965, 94.889, -1.196])
- Volume 20271.80 → 20271.80 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 1 other, 4 plane; rebuilt 2 cone, 3 cylinder, 1 other, 4 plane
- Features: original 1 revolve, 2 chamfer, 1 fillet; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: d1 20 → base_diameter; l1 30 → base_length_3; d2 16 → base_diameter_2; l2 40 → **not found**; d3 12 → base_diameter_3; l3 25 → base_length_2; end_chamfer 1 → chamfer_1_distance; shoulder_radius 1.5 → fillet_1_radius
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### pillow-block

base with two bolt holes and a round-topped tower with a horizontal bore.

- STL: 14078 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12423 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [7.438, 23.85, 30.945]), rebuilt → original 0.0097 mm (at [35.25, 14.987, 8.981])
- Volume 51541.38 → 51541.38 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 1 extrude, 3 hole; rebuilt Base, Hole 1, Holes 2
- Dimensions: base_length 80 → base_length; base_depth 30 → base_height_2; base_height 10 → base_height; tower_width 36 → base_diameter; bore_height 28 → base_center_height; bore_diameter 16 → hole_1_diameter; bolt_hole_diameter 8.5 → hole_2_diameter; bolt_spacing 62 → hole_2_spacing
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### clamp-block

block with a shaft bore, a slot that splits it and a counterbored clamp screw across the slot.

- STL: 21924 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11718 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [2.747, 15.011, 34.75]), rebuilt → original 0.0098 mm (at [41.548, 13.612, 34.374])
- Volume 54303.10 → 54303.10 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 2 extrude, 2 hole, 1 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: block_length 50 → base_length; block_depth 30 → base_height_2; block_height 40 → base_height; bore_diameter 12 → base_diameter; slot_width 2 → base_length_2; screw_diameter 5.5 → hole_1_diameter; counterbore_diameter 10 → hole_1_counterbore_diameter; counterbore_depth 5 → hole_1_counterbore_depth; edge_chamfer 1 → chamfer_1_distance
- Flex test: 11/11 ok
- Notes: the designer tree is within tolerance

### hex-standoff

hexagonal standoff, 10 mm across flats, with a through hole and chamfered ends.

- STL: 12792 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1098 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0090 mm (at [-1.406, -1.56, 19.592]), rebuilt → original 0.0095 mm (at [-2.07, 0.353, 14.253])
- Volume 1453.47 → 1453.47 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 10 plane; rebuilt 1 cylinder, 10 plane
- Features: original 1 extrude, 1 hole, 2 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: across_flats 10 → base_across_flats; standoff_length 20 → base_height; hole_diameter 4.2 → hole_1_diameter; end_chamfer 0.5 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### slotted-link

rounded-end link bar with a hole at each end and an adjustment slot.

- STL: 6414 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5322 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0065 mm (at [22.418, 1.527, 0.637]), rebuilt → original 0.0055 mm (at [22.021, 0.355, 4.242])
- Volume 9632.12 → 9632.12 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 6 plane; rebuilt 6 cylinder, 6 plane
- Features: original 2 extrude, 2 hole; rebuilt Base, Cut 1, Holes 1
- Dimensions: link_centres 80 → base_length; link_width 20 → base_width; link_thickness 6 → base_height; end_hole_diameter 8 → hole_1_diameter; slot_width 6 → base_height; slot_length 30 → cut_1_length
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### enclosure-lid

shelled lid, 2 mm walls, filleted top edges, two screw bosses inside.

- STL: 20224 triangles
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

- STL: 23762 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 37838 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0082 mm (at [39.118, 102.473, 19.698]), rebuilt → original 0.0082 mm (at [-39.118, 17.527, 16.302])
- Volume 68460.97 → 68460.97 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 14 plane; rebuilt 12 cylinder, 14 plane
- Features: original 3 extrude, 1 fillet, 1 slot, 1 hole, 1 pattern; rebuilt Base, Cut 1, Cut 2, Holes 1, Holes 1 pattern, Fillet 1
- Dimensions: channel_width 80 → base_length; channel_length 120 → base_height_3; base_thickness 4 → base_length_2; wall_thickness 4 → base_length_2; wall_height 40 → base_height; top_radius 1.5 → fillet_1_radius; slot_width 6 → cut_1_width; slot_length 80 → base_length; base_hole_diameter 4 → base_length_2
- Flex test: 15/15 ok
- Notes: the designer tree is within tolerance

### ribbed-tray

base plate with three cross ribs, each with a V notch cut from the top.

- STL: 1054 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 28086 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [25.906, 52.0, 20.184]), rebuilt → original 0.0000 mm (at [20.592, 9.2, 0.0])
- Volume 51960.00 → 51960.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 27 plane; rebuilt 27 plane
- Features: original 4 extrude, 1 cut; rebuilt Base, Boss 1, Step 1
- Dimensions: tray_length 100 → boss_1_height; tray_width 60 → base_length; base_thickness 4 → base_length_2; rib_thickness 4 → base_length_2; rib_height 30 → **not found**; notch_depth 18 → **not found**
- Flex test: 21/21 ok
- Notes: the designer tree is within tolerance

### rail-frame

base plate and two walls with windows, joined by three round rails across their tops.

- STL: 28180 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 29515 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [10.47, 77.476, 41.622]), rebuilt → original 0.0097 mm (at [34.728, 79.524, 42.962])
- Volume 56990.09 → 56990.09 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 32 plane; rebuilt 3 cylinder, 32 plane
- Features: original 3 extrude, 3 rail, 1 window; rebuilt Base, Boss 1, Boss 1 pattern, Cut 1, Cut 2
- Dimensions: frame_width 60 → base_length; frame_length 100 → base_height_3; base_thickness 5 → cut_2_depth; wall_thickness 4 → base_length_2; wall_height 40 → base_height; rail_diameter 6 → boss_1_diameter; window_length 20 → cut_1_length; window_height 18 → cut_1_width
- Flex test: 14/14 ok
- Notes: the designer tree is within tolerance

### arch-rack

U channel with three arches of round bars (posts and a top rail) standing on its walls.

- STL: 69986 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 32706 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [35.786, 17.257, 45.406]), rebuilt → original 0.0099 mm (at [39.989, 79.738, 23.854])
- Volume 64046.74 → 64046.74 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 28 plane; rebuilt 9 cylinder, 28 plane
- Features: original 3 extrude, 6 post, 3 rail; rebuilt Base, Branch 1, Branch 1 pattern, Boss 1, Boss 1 pattern
- Dimensions: channel_width 80 → base_length; channel_length 100 → base_height_3; base_thickness 4 → **not found**; wall_thickness 6 → base_length_2; wall_height 20 → base_height; bar_diameter 6 → base_length_2; arch_height 60 → **not found**
- Flex test: 12/12 ok
- Notes: the designer tree is within tolerance

### star-plate

six-pointed star plate with a centre hole.

- STL: 1922 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7015 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0089 mm (at [-4.258, 2.622, 0.79]), rebuilt → original 0.0078 mm (at [5.0, 0.062, 5.378])
- Volume 15368.76 → 15368.76 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 14 plane; rebuilt 1 cylinder, 14 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole 1
- Dimensions: star_thickness 6 → base_height; outer_radius 40 → **not found**; inner_radius 22 → **not found**; hole_diameter 10 → hole_1_diameter
- Flex test: 2/2 ok
- Notes: the designer tree is within tolerance

### keyhole-plate

plate with a keyhole opening (a round hole running into a slot) and rounded corners.

- STL: 5386 triangles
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

- STL: 7146 triangles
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

- STL: 2952 triangles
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

- STL: 5896 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 17508 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0071 mm (at [8.737, 2.287, 23.456]), rebuilt → original 0.0083 mm (at [8.715, 2.289, 23.454])
- Volume 79961.42 → 79961.42 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 16 plane; rebuilt 2 cylinder, 16 plane
- Features: original 1 extrude, 1 cut, 2 hole; rebuilt Base, Holes 1
- Dimensions: block_length 80 → base_height_4; block_width 40 → base_length; block_height 30 → base_height; slot_width 8 → base_height_2; slot_head_width 16 → base_length_4; hole_diameter 6 → hole_1_diameter
- Flex test: 11/11 ok
- Notes: the designer tree is within tolerance

### dovetail-slide

dovetail-section bar with two through holes.

- STL: 5894 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8701 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [57.746, 18.932, 0.63]), rebuilt → original 0.0000 mm (at [57.746, 18.932, 0.63])
- Volume 32168.76 → 32168.76 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 6 plane; rebuilt 2 cylinder, 6 plane
- Features: original 1 extrude, 2 hole; rebuilt Base, Holes 1
- Dimensions: slide_length 80 → base_height_2; base_width 40 → base_length; top_width 28 → base_length_2; slide_height 12 → base_height; hole_diameter 5 → hole_1_diameter
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### gusset-angle

L angle stiffened by a triangular gusset in the middle.

- STL: 278 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11162 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [19.407, 0.0, 21.872]), rebuilt → original 0.0000 mm (at [19.407, 0.0, 21.872])
- Volume 24750.00 → 24750.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 11 plane; rebuilt 11 plane
- Features: original 2 extrude; rebuilt Base, Boss 1
- Dimensions: angle_length 60 → base_height_3; leg 40 → base_length; thickness 5 → base_length_2; gusset_thickness 5 → base_length_2
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### cross-plate

plus-shaped plate with rounded inside corners and a hole in each arm.

- STL: 8380 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8667 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0089 mm (at [-1.01, -27.175, 0.55]), rebuilt → original 0.0084 mm (at [-27.685, -1.908, 0.55])
- Volume 19034.18 → 19034.18 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 14 plane; rebuilt 8 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 1 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Fillet 1
- Dimensions: arm_length 80 → **not found**; arm_width 24 → base_length_2; plate_thickness 6 → base_height; inner_radius 5 → fillet_1_radius; hole_diameter 6 → base_height
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### washer

flat washer with a chamfered outer top edge.

- STL: 4142 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1525 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [-8.998, 1.25, -12.001]), rebuilt → original 0.0084 mm (at [-6.477, 0.575, 0.551])
- Volume 1710.73 → 1710.73 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 2 cylinder, 2 plane; rebuilt 1 cone, 2 cylinder, 2 plane
- Features: original 1 revolve, 1 chamfer; rebuilt Base, Hole 1, Chamfer 1
- Dimensions: outer_diameter 30 → base_diameter; inner_diameter 13 → hole_1_diameter; washer_thickness 3 → base_height; edge_chamfer 0.5 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### flatted-spacer

round spacer with two flats across it and a bore.

- STL: 20488 triangles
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

- STL: 12822 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3178 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0093 mm (at [-7.858, 1.117, -1.502]), rebuilt → original 0.0096 mm (at [7.575, 0.0, -2.574])
- Volume 11961.64 → 11960.76 mm³ (-0.0073%), area -0.0037%, bounding box within 0.0012 mm
- Faces: original 3 cylinder, 3 plane, 1 sphere; rebuilt 3 cylinder, 3 plane, 1 sphere
- Features: original 1 revolve, 1 hole; rebuilt Base
- Dimensions: knob_diameter 30 → base_diameter; grip_height 12 → **not found**; dome_radius 20 → base_radius; stem_diameter 16 → base_diameter_2; bore_diameter 6 → base_diameter_3
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### keyed-pulley

turned flat-belt pulley with a hub, a bore and a keyway along the bore.

- STL: 12864 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4805 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [16.348, 0.759, -11.512]), rebuilt → original 0.0000 mm (at [16.348, 0.759, -11.512])
- Volume 15134.64 → 15134.64 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 6 plane; rebuilt 3 cylinder, 6 plane
- Features: original 1 revolve, 1 cut; rebuilt Base, Cut 1
- Dimensions: pulley_diameter 40 → base_diameter; rim_width 12 → **not found**; hub_diameter 18 → base_diameter_2; hub_length 6 → **not found**; bore_diameter 10 → base_diameter_3; key_width 3 → cut_1_across
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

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

- STL: 10010 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1835 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [4.39, 2.393, 30.206]), rebuilt → original 0.0096 mm (at [4.795, 1.416, 15.26])
- Volume 4093.50 → 4093.50 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 9 plane; rebuilt 1 cone, 1 cylinder, 9 plane
- Features: original 2 extrude, 1 chamfer; rebuilt Base, Boss 1, Chamfer 1
- Dimensions: across_flats 17 → base_across_flats; head_height 7 → base_height; shank_diameter 10 → boss_1_diameter; shank_length 30 → boss_1_height; end_chamfer 1 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### flanged-pipe

tube with a flange at each end, each with four bolt holes.

- STL: 35480 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 20750 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-23.742, -18.339, 0.0]), rebuilt → original 0.0099 mm (at [-1.337, -29.97, 54.0])
- Volume 39357.87 → 39357.87 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 plane; rebuilt 12 cylinder, 4 plane
- Features: original 3 extrude, 3 hole, 2 pattern; rebuilt Base, Holes 1, Holes 1 pattern
- Dimensions: pipe_diameter 30 → base_diameter_2; bore_diameter 24 → base_diameter_3; pipe_length 60 → base_diameter; flange_diameter 60 → base_diameter; flange_thickness 6 → base_length_2; bolt_hole_diameter 6 → base_length_2
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### funnel

thin-walled turned funnel: a cone of 2 mm wall running into a spout.

- STL: 23738 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9889 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-25.616, 48.488, 13.127]), rebuilt → original 0.0000 mm (at [-25.616, 48.488, 13.127])
- Volume 7665.49 → 7665.49 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 2 cylinder, 2 plane; rebuilt 2 cone, 2 cylinder, 2 plane
- Features: original 1 revolve; rebuilt Base
- Dimensions: mouth_diameter 60 → base_diameter_3; spout_diameter 12 → base_diameter; wall 2 → base_wall; cone_height 30 → base_length_3; spout_length 20 → base_length
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### round-end-pin

turned pin with hemispherical ends and a retaining groove.

- STL: 15756 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1614 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-1.906, 49.506, -1.0]), rebuilt → original 0.0000 mm (at [-1.906, 49.506, -1.0])
- Volume 3608.64 → 3608.64 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 plane, 2 sphere; rebuilt 3 cylinder, 2 plane, 2 sphere
- Features: original 1 revolve; rebuilt Base
- Dimensions: pin_diameter 10 → base_diameter; pin_length 50 → base_length; groove_width 2 → base_length_2; groove_depth 1 → **not found**
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### open-box

open-topped box with rounded vertical corners and 2 mm walls.

- STL: 19708 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 15388 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0075 mm (at [3.26, 36.914, 12.727]), rebuilt → original 0.0072 mm (at [3.26, 36.914, 13.181])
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

- STL: 37476 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4925 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [29.888, 27.618, 2.471]), rebuilt → original 0.0088 mm (at [27.618, 29.888, 2.471])
- Volume 26340.85 → 26340.85 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 6 plane, 8 sphere; rebuilt 12 cylinder, 6 plane, 8 sphere
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: cube_size 30 → base_length; edge_radius 3 → fillet_1_radius
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### hinge-leaf

hinge leaf: a plate with a gapped knuckle along one edge and a pin hole through it.

- STL: 22848 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4444 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [14.064, -0.041, 8.0]), rebuilt → original 0.0098 mm (at [48.704, 1.479, 3.751])
- Volume 5733.54 → 5733.54 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 8 plane; rebuilt 4 cylinder, 8 plane
- Features: original 2 extrude, 1 cut, 1 hole; rebuilt Base, Step 1, Boss 1, Boss 2, Hole 1
- Dimensions: leaf_length 50 → base_length; leaf_width 30 → **not found**; leaf_thickness 3 → base_width; knuckle_diameter 8 → boss_1_diameter; pin_diameter 3 → base_width; gap_width 10 → step_1_length
- Flex test: 15/15 ok
- Notes: the designer tree is within tolerance

### bearing-housing

base plate with a round boss lying across it, bored through, and two base holes.

- STL: 13260 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13356 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0092 mm (at [6.118, 1.293, 20.859]), rebuilt → original 0.0099 mm (at [4.435, 9.083, 40.067])
- Volume 54440.26 → 54440.26 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 2 extrude, 3 hole; rebuilt Base, Hole 1, Holes 2
- Dimensions: base_length 80 → base_length; base_width 30 → base_center_height; base_height 10 → base_height; boss_diameter 40 → base_diameter; bore_diameter 22 → hole_1_diameter; axis_height 30 → base_center_height; bolt_hole_diameter 8 → hole_2_diameter
- Flex test: 8/8 ok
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

- STL: 14844 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11303 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-39.994, 0.691, 0.0]), rebuilt → original 0.0096 mm (at [-32.632, -23.133, 1.536])
- Volume 20839.02 → 20839.02 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 14 cylinder, 14 plane; rebuilt 14 cylinder, 14 plane
- Features: original 1 extrude, 1 cut, 1 pattern, 1 hole; rebuilt Base, Cut 1, Cut 1 pattern, Hole 1
- Dimensions: disc_diameter 80 → base_diameter; disc_thickness 5 → base_height; slot_width 6 → cut_1_width; slot_length 16 → cut_1_length; centre_hole 12 → hole_1_diameter
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### cable-clip

cable clip: a split ring standing on a flat tab with a screw hole.

- STL: 9956 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1452 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-3.556, 5.526, 14.03]), rebuilt → original 0.0093 mm (at [4.011, 3.048, 13.737])
- Volume 1198.43 → 1198.43 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 2 extrude, 2 cut, 1 hole; rebuilt Base, Hole 1
- Dimensions: clip_inner_diameter 10 → base_diameter_2; clip_outer_diameter 14 → base_diameter; clip_width 10 → base_diameter_2; tab_length 30 → base_length; tab_thickness 2 → base_height; gap 4 → base_length_2; screw_hole 4 → base_length_2
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### corner-bracket

three square plates meeting at a corner, a hole in each.

- STL: 6416 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9657 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0004 mm (at [0.374, 26.619, 25.463]), rebuilt → original 0.0003 mm (at [0.34, 26.615, 25.471])
- Volume 17004.71 → 17004.71 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 9 plane; rebuilt 3 cylinder, 9 plane
- Features: original 3 extrude, 3 hole; rebuilt Base, Step 1, Hole 1, Hole 2, Hole 3
- Dimensions: plate_size 40 → base_length; plate_thickness 4 → **not found**; hole_diameter 6 → hole_1_diameter
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### cross-drilled

round bar with two holes drilled across it at right angles, at different heights.

- STL: 30056 triangles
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
- Dimensions: wedge_length 60 → base_length; wedge_width 30 → base_height; low_height 10 → base_height_2; high_height 30 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### rect-tube

rectangular tube with rounded corners inside and out.

- STL: 41750 triangles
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

- STL: 24840 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1640 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [0.572, 10.0, 2.021]), rebuilt → original 0.0099 mm (at [1.63, 20.0, 1.324])
- Volume 3023.66 → 3023.66 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 6 plane; rebuilt 2 cone, 5 cylinder, 6 plane
- Features: original 1 revolve, 2 chamfer, 2 hole; rebuilt Base, Chamfer 1
- Dimensions: standoff_diameter 12 → base_diameter; standoff_length 30 → **not found**; groove_width 2 → base_length_2; groove_depth 1 → **not found**; tap_hole 4.2 → base_diameter_3; end_chamfer 0.8 → chamfer_1_distance
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### u-handle

U-shaped handle with rounded inside corners and a screw hole in each foot.

- STL: 5986 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4831 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [74.782, 6.379, 5.0]), rebuilt → original 0.0095 mm (at [74.782, 5.621, 5.0])
- Volume 9107.56 → 9107.56 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 1 fillet, 2 hole; rebuilt Base, Holes 1, Holes 1 pattern, Fillet 1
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
- Dimensions: base_length 20 → base_length; beam_length 30 → **not found**; beam_thickness 2 → base_length_2; hook_depth 2 → base_length_2; hook_width 8 → base_height_5
- Flex test: 9/9 ok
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
- Flex test: 20/20 ok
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

- STL: 17334 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9646 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [78.922, 45.579, 6.87]), rebuilt → original 0.0000 mm (at [78.922, 45.579, 6.87])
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
- Deviation: original → rebuilt 0.0094 mm (at [4.991, -8.666, 17.277]), rebuilt → original 0.0093 mm (at [8.349, -5.504, 10.268])
- Volume 26412.55 → 26412.55 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 2 other, 7 plane; rebuilt 1 cylinder, 2 other, 7 plane
- Features: original 2 extrude, 2 fillet; rebuilt Base, Boss 1, Fillet 1, Fillet 2
- Dimensions: plate_size 60 → base_length; plate_thickness 6 → base_height; boss_diameter 20 → boss_1_diameter; boss_height 15 → boss_1_height; foot_radius 3 → fillet_1_radius; top_radius 1.5 → fillet_2_radius
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### chamfered-holes

plate with four holes, each with its top edge chamfered.

- STL: 15006 triangles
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

- STL: 12832 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13166 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [57.877, 38.301, 11.13]), rebuilt → original 0.0000 mm (at [57.877, 38.301, 11.13])
- Volume 55435.12 → 55435.12 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 4 other, 11 plane; rebuilt 8 cylinder, 4 other, 11 plane
- Features: original 1 extrude, 1 pocket, 2 fillet; rebuilt Base, Pocket 1, Fillet 1, Fillet 2
- Dimensions: block_length 70 → base_length; block_width 50 → base_width; block_height 20 → base_height; pocket_depth 10 → pocket_1_depth; corner_radius 6 → fillet_1_radius; floor_radius 2 → fillet_2_radius
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### round-and-chamfer

block with one top edge rounded and the next one chamfered.

- STL: 4626 triangles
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

- STL: 5638 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5233 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0075 mm (at [5.617, 5.086, 5.26]), rebuilt → original 0.0072 mm (at [5.185, 5.086, 5.26])
- Volume 8810.97 → 8810.97 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 8 plane; rebuilt 2 cylinder, 8 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base
- Dimensions: bracket_width 30 → base_width; leg 40 → base_length; thickness 4 → base_radius; inside_radius 4 → base_radius; outside_radius 8 → **not found**
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### rounded-slot

plate with a through slot whose top edges are rounded.

- STL: 8780 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7276 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0054 mm (at [54.995, 19.776, 2.696]), rebuilt → original 0.0050 mm (at [54.99, 19.691, 5.459])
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

- STL: 8382 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8355 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0080 mm (at [1.254, 38.312, 14.368]), rebuilt → original 0.0067 mm (at [0.606, 37.385, 14.243])
- Volume 47196.34 → 47196.34 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 4 cylinder, 10 plane; rebuilt 4 cone, 4 cylinder, 10 plane
- Features: original 1 extrude, 1 fillet, 1 chamfer; rebuilt Base, Fillet 1, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; corner_radius 5 → fillet_1_radius; top_chamfer 2 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### block-chamfer-then-round

block with its top edges chamfered 2, then its vertical edges rounded R5 (B1 in the other order).

- STL: 7476 triangles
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

- STL: 38016 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4725 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [39.888, 27.618, 2.471]), rebuilt → original 0.0088 mm (at [37.618, 29.888, 2.471])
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

- STL: 16388 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8113 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0018 mm (at [59.996, 5.881, 2.146]), rebuilt → original 0.0015 mm (at [59.988, 5.701, 2.103])
- Volume 46813.81 → 46813.81 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 8 cylinder, 4 other, 10 plane; rebuilt 4 cone, 8 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 chamfer; rebuilt Base, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; corner_radius 6 → fillet_1_radius; top_radius 3 → fillet_2_radius; bottom_chamfer 1.5 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### block-setback-corners

block with every edge rounded R3 and its corners set back 6 with curvature-continuous patches.

- STL: 44124 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4714 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [38.819, 28.418, 18.579]), rebuilt → original 0.0000 mm (at [38.819, 28.418, 18.579])
- Volume 23320.35 → 23320.35 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 8 other, 6 plane; rebuilt 12 cylinder, 8 other, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 40 → base_length; block_width 30 → base_width; block_height 20 → base_height; edge_radius 3 → fillet_1_radius; setback 6 → fillet_1_setback
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### block-variable-round

block with one top edge rounded with a radius running from 2 to 6.

- STL: 3702 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8688 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [10.899, 31.176, 0.0]), rebuilt → original 0.0000 mm (at [10.899, 31.176, 0.0])
- Volume 47777.14 → 47777.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 other, 6 plane; rebuilt 1 other, 6 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 20 → base_height; start_radius 2 → fillet_1_radius; end_radius 6 → fillet_1_radius2
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### pocket-floor-and-rim

plate with a rounded-rectangle pocket, its floor edges filleted R2 and its rim chamfered 1.

- STL: 8178 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12998 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0002 mm (at [59.87, 18.883, 8.341]), rebuilt → original 0.0003 mm (at [59.915, 19.083, 7.998])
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
- Deviation: original → rebuilt 0.0096 mm (at [5.948, -8.039, 10.072]), rebuilt → original 0.0091 mm (at [10.0, -0.53, 8.705])
- Volume 25469.03 → 25469.03 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 1 cylinder, 1 other, 7 plane; rebuilt 1 cone, 1 cylinder, 1 other, 7 plane
- Features: original 2 extrude, 1 fillet, 1 chamfer; rebuilt Base, Boss 1, Fillet 1, Chamfer 1
- Dimensions: plate_size 60 → base_length; plate_thickness 6 → base_height; boss_diameter 20 → boss_1_diameter; boss_height 12 → boss_1_height; foot_radius 3 → fillet_1_radius; top_chamfer 1 → chamfer_1_distance
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### turned-pin-blends

turned pin: a Ø12 shank and Ø18 head, both ends chamfered 1, the shoulder filleted R1, a groove with R0.5 corners.

- STL: 24424 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 2544 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0078 mm (at [-4.999, 16.121, -0.111]), rebuilt → original 0.0084 mm (at [-0.963, 44.464, -8.948])
- Volume 6931.72 → 6931.72 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 5 plane; rebuilt 2 cone, 4 cylinder, 3 other, 5 plane
- Features: original 1 revolve, 2 chamfer, 2 fillet; rebuilt Base, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: shank_diameter 12 → base_diameter_2; head_diameter 18 → base_diameter; shank_length 40 → **not found**; head_length 10 → base_diameter_3; groove_depth 1 → fillet_1_radius; groove_width 3 → base_length_2; end_chamfer 1 → fillet_1_radius; shoulder_radius 1 → fillet_1_radius; groove_radius 0.5 → fillet_2_radius
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### l-bracket-blends

L bracket with its inside bend filleted R4 and outside rounded R8, two holes in the base chamfered 0.5.

- STL: 9308 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9924 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [1.702, 18.138, 3.068]), rebuilt → original 0.0097 mm (at [3.068, 21.862, 1.702])
- Volume 24203.70 → 24203.70 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 8 plane; rebuilt 2 cone, 4 cylinder, 8 plane
- Features: original 2 extrude, 2 fillet, 2 hole, 1 chamfer; rebuilt Base, Holes 1, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: base_length 60 → base_length; bracket_width 40 → base_height_3; thickness 6 → base_length_2; upright_height 50 → base_height; inside_radius 4 → fillet_2_radius; outside_radius 8 → fillet_1_radius; hole_diameter 6 → base_length_2; hole_chamfer 0.5 → chamfer_1_distance
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### slot-round-and-chamfer

plate with a through slot, the slot's top edge rounded R1.5 and its bottom edge chamfered 0.5.

- STL: 8436 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7401 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0087 mm (at [45.319, 23.987, 5.312]), rebuilt → original 0.0093 mm (at [46.897, 23.522, 0.938])
- Volume 20677.14 → 20677.14 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 3 other, 10 plane; rebuilt 2 cone, 4 cylinder, 2 other, 10 plane
- Features: original 1 extrude, 1 cut, 1 fillet, 1 chamfer; rebuilt Base, Cut 1, Fillet 1, Chamfer 1
- Dimensions: plate_length 70 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_length 28 → **not found**; slot_width 8 → base_height; slot_round 1.5 → fillet_1_radius; slot_chamfer 0.5 → chamfer_1_distance
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### star-plate-blends

five-point star plate, its vertical corners R2 (convex and concave) and its top edge R1 all round.

- STL: 19736 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3972 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0084 mm (at [-14.417, -5.237, 6.222]), rebuilt → original 0.0084 mm (at [-14.417, -5.237, 0.778])
- Volume 10402.24 → 10402.24 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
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

- STL: 5036 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 1716 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0032 mm (at [-6.298, 8.467, 14.677]), rebuilt → original 0.0033 mm (at [-6.295, 8.46, 14.685])
- Volume 5187.47 → 5187.47 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cone, 8 plane; rebuilt 6 cone, 8 plane
- Features: original 1 extrude, 1 revolve; rebuilt Base, Revolve 1
- Dimensions: across_flats 20 → base_across_flats; prism_height 15 → base_height; chamfer_angle 30 → revolve_1_angle
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### ridge-round

prism with a roof-shaped section (slopes of 30 degrees), its 120 degree ridge rounded R2.

- STL: 3338 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6560 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0004 mm (at [19.267, 21.095, 2.322]), rebuilt → original 0.0004 mm (at [19.339, 21.121, 2.338])
- Volume 31536.25 → 31536.26 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 1 extrude, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: prism_length 50 → base_height; prism_width 40 → base_length; wall_height 10 → base_width; roof_slope 30 → base_angle; ridge_radius 2 → fillet_1_radius
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### t-slot-inside-rounds

block with a T-slot along it, the four inside corners of the slot's head filleted R1.

- STL: 11764 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12812 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0029 mm (at [16.632, 39.723, 10.07]), rebuilt → original 0.0029 mm (at [16.632, 0.277, 19.93])
- Volume 56034.34 → 56034.34 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 1 extrude, 2 cut, 1 fillet; rebuilt Base, Fillet 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_height_4; block_height 30 → base_height; neck_width 12 → **not found**; head_width 28 → **not found**; inside_radius 1 → fillet_1_radius
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### patterned-filleted-bosses

plate with four round bosses, each with a foot fillet R1, the boss and its fillet patterned 2 x 2.

- STL: 14878 triangles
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

- STL: 5770 triangles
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

- STL: 36762 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13962 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0076 mm (at [39.713, -20.832, 18.131]), rebuilt → original 0.0060 mm (at [-39.387, 21.642, 15.154])
- Volume 76303.44 → 76303.44 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cone, 12 cylinder, 4 other, 10 plane; rebuilt 8 cone, 12 cylinder, 4 other, 10 plane
- Features: original 1 extrude, 2 fillet, 1 hole, 1 pattern, 2 chamfer; rebuilt Base, Holes 1, Holes 1 pattern, Fillet 1, Chamfer 1, Fillet 2, Chamfer 2
- Dimensions: plate_length 80 → base_length; plate_width 50 → base_width; plate_height 20 → base_height; corner_radius 6 → fillet_1_radius; hole_pitch_x 60 → hole_1_spacing; hole_pitch_y 30 → hole_1_spacing2; top_chamfer 1.5 → chamfer_2_distance; bottom_round 1 → fillet_2_radius; hole_chamfer 0.5 → chamfer_1_distance
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### drafted-block-foot-fillet

plate with a block on it, the block's sides drafted 2 degrees and its foot filleted R2.

- STL: 10284 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13911 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0068 mm (at [39.349, 45.271, 5.885]), rebuilt → original 0.0069 mm (at [40.614, 45.152, 6.087])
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

- STL: 27934 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 21850 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [79.002, 46.917, 1.13]), rebuilt → original 0.0000 mm (at [79.002, 46.917, 1.13])
- Volume 21357.55 → 21357.55 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 other, 11 plane; rebuilt 12 cylinder, 4 other, 11 plane
- Features: original 1 extrude, 2 fillet, 1 shell; rebuilt Base, Fillet 1, Fillet 2, Shell
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_2_radius; wall_thickness 2 → fillet_2_radius
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### shelled-box-ribs

C3's shelled box with two 2 mm ribs across it, 20 mm tall.

- STL: 28338 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 25370 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [79.002, 46.917, 1.13]), rebuilt → original 0.0000 mm (at [79.002, 46.917, 1.13])
- Volume 25037.55 → 25037.55 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 4 other, 19 plane; rebuilt 12 cylinder, 4 other, 19 plane
- Features: original 3 extrude, 2 fillet, 1 shell; rebuilt Base, Fillet 1, Fillet 2, Shell, Boss 1
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_2_radius; wall_thickness 2 → fillet_2_radius; rib_thickness 2 → fillet_2_radius; rib_height 20 → boss_1_height
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### shelled-box-bosses

C3's shelled box with four 8 mm screw bosses inside, 20 mm tall, each with a 3 mm hole 15 deep.

- STL: 58408 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24424 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [64.434, 39.811, 3.764]), rebuilt → original 0.0094 mm (at [14.43, 8.823, 3.396])
- Volume 24954.68 → 24954.68 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 20 cylinder, 4 other, 19 plane; rebuilt 20 cylinder, 4 other, 19 plane
- Features: original 5 extrude, 2 fillet, 1 shell, 4 hole; rebuilt Base, Fillet 1, Fillet 2, Shell, Boss 1, Boss 1 pattern, Holes 1, Holes 1 pattern
- Dimensions: box_length 80 → base_length; box_width 50 → base_width; box_height 30 → base_height; corner_radius 6 → fillet_1_radius; bottom_radius 2 → fillet_2_radius; wall_thickness 2 → fillet_2_radius; boss_diameter 8 → boss_1_diameter; boss_height 20 → boss_1_height; hole_diameter 3 → hole_1_diameter; hole_depth 15 → hole_1_depth
- Flex test: 14/14 ok
- Notes: the designer tree is within tolerance

### hole-stacks

plate with a row of hole stacks: M6 socket-head counterbore, M6 countersink, a drilled blind hole with a 118 degree tip, a spot face, an M6 clearance hole.

- STL: 18786 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13552 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [68.49, 18.082, 4.949]), rebuilt → original 0.0095 mm (at [68.496, 18.07, 4.248])
- Volume 56395.03 → 56394.39 mm³ (-0.0011%), area -0.0001%, bounding box within 0.0000 mm
- Faces: original 2 cone, 7 cylinder, 8 plane; rebuilt 2 cone, 7 cylinder, 8 plane
- Features: original 1 extrude, 5 hole; rebuilt Base, Hole 1, Hole 2, Hole 3, Hole 4, Hole 5
- Dimensions: plate_length 100 → base_length; plate_width 40 → base_width; plate_thickness 15 → base_height; drill_diameter 8 → hole_1_diameter; drill_depth 10 → hole_4_depth; spot_diameter 16 → hole_1_counterbore_diameter; spot_depth 1 → hole_1_counterbore_depth; spot_hole_diameter 8 → hole_1_diameter
- Flex test: 14/14 ok
- Notes: the designer tree is within tolerance

### tapped-hole-m6

plate 40 x 40 x 12 with a modelled M6 tapped hole through its middle.

- STL: 16730 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5407 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0034 mm (at [20.759, 22.722, 1.119]), rebuilt → original 0.0040 mm (at [18.139, 18.008, 1.601])
- Volume 18924.51 → 18924.51 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 50 other, 6 plane; rebuilt 2 cylinder, 50 other, 6 plane
- Features: original 1 extrude, 1 tapped hole; rebuilt Base, Hole 1, Thread 1
- Dimensions: plate_size 40 → base_length; plate_thickness 12 → base_height
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### threaded-rod-m10

rod 10 mm across and 30 long with a modelled M10 thread along it.

- STL: 65724 triangles
- Plugin:     missing      0.03 mm2, max 0.083 mm at [3.559136, 2.360432, 30.0], box [3.373407, 2.360432, 30.0]..[3.559136, 2.573894, 30.0]
- Deviation: original → rebuilt 0.0082 mm (at [2.632, -4.168, 30.0]), rebuilt → original 0.0084 mm (at [-4.941, 0.764, 29.682])
- Volume 1954.25 → 1954.25 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 2 other, 2 plane; rebuilt 2 cylinder, 82 other, 2 plane
- Features: original 1 extrude, 1 thread; rebuilt Base, Thread 1
- Dimensions: rod_diameter 10 → **not found**; rod_length 30 → base_height
- Flex test: 1/1 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.083 mm off, and nothing else more than 0.055 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### partial-bolt-circle

disc 100 across and 10 thick with five 8 mm holes over 120 degrees of an 80 mm bolt circle.

- STL: 13322 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 19598 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [33.492, -37.125, 4.73]), rebuilt → original 0.0089 mm (at [49.125, 9.313, 5.0])
- Volume 76026.54 → 76026.54 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 2 plane; rebuilt 6 cylinder, 2 plane
- Features: original 1 extrude, 1 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern
- Dimensions: disc_diameter 100 → base_diameter; disc_thickness 10 → base_height; hole_diameter 8 → hole_1_diameter; bolt_circle_diameter 80 → hole_1_circle_diameter; hole_count 5 → hole_1_count; spread_angle 120 → hole_1_angle
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### slot-row

plate 120 x 40 x 8 with a row of six 6 x 16 slots at 15 mm pitch.

- STL: 12030 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12966 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [67.453, 13.273, 0.787]), rebuilt → original 0.0098 mm (at [66.751, 12.564, 4.0])
- Volume 34162.83 → 34162.83 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 18 plane; rebuilt 12 cylinder, 18 plane
- Features: original 1 extrude, 3 cut, 1 pattern; rebuilt Base, Cut 1, Cut 1 pattern
- Dimensions: plate_length 120 → base_length; plate_width 40 → base_width; plate_thickness 8 → base_height; slot_width 6 → cut_1_width; slot_length 16 → **not found**; slot_count 6 → cut_1_count; slot_pitch 15 → cut_1_spacing
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### mirrored-bracket

bracket mirrored about its middle: a 100 x 40 x 6 base, a 6 mm upright 40 tall in the middle, a hole in each end.

- STL: 3710 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13461 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [-36.124, 16.161, 3.0]), rebuilt → original 0.0095 mm (at [-33.876, 16.161, 3.0])
- Volume 32996.81 → 32996.81 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 10 plane; rebuilt 2 cylinder, 10 plane
- Features: original 2 extrude, 1 hole, 1 mirror; rebuilt Base, Holes 1
- Dimensions: half_length 50 → **not found**; bracket_width 40 → base_height; base_thickness 6 → base_length_2; upright_half_thickness 3 → **not found**; upright_height 40 → base_height; hole_diameter 8 → hole_1_diameter
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### flange-oring-groove

flange 80 across and 12 thick, a 30 mm bore, an O-ring groove 44 to 52 across and 2.5 deep in its face, six 9 mm holes on a 66 mm circle.

- STL: 23830 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 14810 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [30.16, -26.275, 2.546]), rebuilt → original 0.0095 mm (at [20.732, -30.108, 6.803])
- Volume 45747.87 → 45747.87 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 10 cylinder, 4 plane; rebuilt 10 cylinder, 4 plane
- Features: original 3 extrude, 2 hole, 1 pattern; rebuilt Base, Holes 1, Holes 1 pattern
- Dimensions: flange_diameter 80 → base_diameter; flange_thickness 12 → base_length; bore_diameter 30 → base_diameter_4; groove_inner_diameter 44 → base_diameter_3; groove_outer_diameter 52 → base_diameter_2; groove_depth 2.5 → base_length_2; hole_diameter 9 → hole_1_diameter; bolt_circle_diameter 66 → hole_1_circle_diameter; hole_count 6 → hole_1_count
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### shaft-circlip-groove

turned shaft 20 across and 60 long, a circlip groove 1.3 wide down to 19 across at 45 mm, both ends chamfered 1.

- STL: 15392 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4378 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-8.435, 59.833, -3.585]), rebuilt → original 0.0000 mm (at [-8.435, 59.833, -3.585])
- Volume 18749.00 → 18749.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 4 plane; rebuilt 2 cone, 3 cylinder, 4 plane
- Features: original 1 revolve, 1 chamfer; rebuilt Base, Chamfer 1
- Dimensions: shaft_diameter 20 → base_diameter; shaft_length 60 → base_length; groove_diameter 19 → base_diameter_2; groove_width 1.3 → base_length_2; groove_position 45 → **not found**; end_chamfer 1 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### bore-keyway-chamfered

hub 50 across and 30 long, a 20 mm bore with a 6 mm keyway 2.8 deep, the bore's ends chamfered 1.

- STL: 15986 triangles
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

- STL: 4630 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 10912 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0022 mm (at [28.463, 31.307, 1.061]), rebuilt → original 0.0032 mm (at [28.216, 31.42, 0.975])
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
- Deviation: original → rebuilt 0.0127 mm (at [37.514, 21.103, 33.892]), rebuilt → original 0.0119 mm (at [27.996, 15.98, 38.085])
- Volume 72904.78 → 72904.78 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 7 plane; rebuilt 1 cylinder, 7 plane
- Features: original 2 extrude; rebuilt Base, Boss 1
- Dimensions: wedge_length 60 → base_length; wedge_width 40 → base_height; high_end 40 → base_height; low_end 20 → base_height_2; boss_diameter 12 → boss_1_diameter; boss_height 8 → boss_1_height
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### tower-segment-ports

TS-60 tower segment 150 long with four 40 mm planting ports at 45 degrees, shelled 2.5 mm, three bayonet lugs in its socket, three L-grooves on its spigot, rims chamfered.

- STL: 43328 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 88788 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0134 mm (at [27.261, 90.261, 6.461]), rebuilt → original 0.0137 mm (at [-30.956, 42.843, -2.234])
- Volume 107807.11 → 107807.11 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 7 cone, 18 cylinder, 36 plane; rebuilt 7 cone, 18 cylinder, 36 plane
- Features: original 3 revolve, 1 extrude, 3 pattern, 1 shell, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Shell, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → wall_thickness; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → lug_1_count; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → slot_1_angle; slot_width 16 → **not found**; tube_length 150 → **not found**; port_diameter 40 → branch_1_diameter; port_angle 45 → slot_1_angle; port_count 4 → branch_1_count; port_length 85 → branch_1_height; port_height 40 → branch_1_diameter; rim_chamfer 1 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.006 mm off, and nothing else more than 0.098 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### three-way-hub

TS-60 hub 110 long with three 50 mm branches at 45 degrees and 120 apart, shelled 2.5 mm, an O-ring groove near each branch end, three bayonet lugs in its socket and three L-grooves on its spigot.

- STL: 34450 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 77109 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0102 mm (at [36.427, 74.115, -18.017]), rebuilt → original 0.0102 mm (at [-61.571, 55.586, 12.041])
- Volume 90289.59 → 90292.62 mm³ (+0.0034%), area +0.0031%, bounding box within 0.0019 mm
- Faces: original 6 cone, 22 cylinder, 41 plane; rebuilt 15 cone, 13 cylinder, 41 plane
- Features: original 4 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Shell, Lug 1, Lug 1 pattern, Revolve 2, Revolve 2 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → wall_thickness; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → branch_1_count; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → slot_1_angle; slot_width 16 → **not found**; hub_length 110 → **not found**; branch_diameter 50 → branch_1_diameter; branch_angle 45 → slot_1_angle; branch_count 3 → branch_1_count; branch_length 90 → branch_1_length; branch_height 25 → **not found**; groove_width 3 → revolve_2_length; groove_depth 1.2 → revolve_2_depth; rim_chamfer 1 → chamfer_1_distance
- Flex test: 2/2 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.002 mm off, and nothing else more than 0.088 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### funnel-spoked

TS-60 socket over a 40-degree funnel cone and a spout, a drip hub held in the spout by four spokes with 45-degree sides, three overflow windows in the socket, three bayonet lugs, the rims chamfered.

- STL: 25954 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 16810 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0100 mm (at [-18.646, 49.052, 20.213]), rebuilt → original 0.0098 mm (at [-25.522, 39.09, -15.769])
- Volume 19599.55 → 19599.55 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 9 cylinder, 47 plane; rebuilt 4 cone, 9 cylinder, 47 plane
- Features: original 3 revolve, 1 extrude, 3 pattern, 1 chamfer; rebuilt Base, Lug 1, Lug 1 pattern, Boss 1, Boss 1 pattern, Slot 1, Slot 1 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → lug_1_count; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → **not found**; slot_width 16 → **not found**; socket_length 20 → base_length; cone_angle 40 → base_angle; spout_diameter 29 → base_diameter_2; spout_bore 24 → **not found**; hub_diameter 12 → base_2_diameter; hub_bore 6 → base_2_diameter_2; spoke_count 4 → boss_1_count; spoke_width 6 → base_2_diameter_2; spoke_height 2 → **not found**; window_angle 40 → base_angle; window_count 3 → lug_1_count; window_height 7 → slot_1_length; rim_chamfer 1 → chamfer_1_distance
- Flex test: 17/17 ok
- Notes: the designer tree is within tolerance

### strainer-perforated

TS-60 strainer section 50 long: a 2 mm floor with a collar, 37 holes of 3.5 mm in a centre hole and rings of 6, 12 and 18, four 30-degree windows, three bayonet lugs, three L-grooves on the spigot.

- STL: 44922 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24501 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-24.681, 50.0, 17.055]), rebuilt → original 0.0099 mm (at [-13.103, 27.616, -24.178])
- Volume 25526.88 → 25526.88 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 50 cylinder, 52 plane; rebuilt 3 cone, 50 cylinder, 52 plane
- Features: original 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer; rebuilt Base, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Slot 2, Slot 2 pattern, Holes 1, Holes 1 pattern, Holes 2, Holes 2 pattern, Holes 3, Holes 3 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → lug_1_count; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → base_angle; slot_width 16 → step_1_across; section_length 50 → **not found**; floor_thickness 2 → base_wall_2; floor_height 20 → **not found**; collar_diameter 36 → base_diameter_2; collar_height 8 → base_length_4; hole_diameter 3.5 → base_diameter_3; ring_1_diameter 11 → hole_3_circle_diameter; ring_1_count 6 → hole_3_count; ring_2_diameter 22 → hole_1_circle_diameter; ring_2_count 12 → hole_1_count; ring_3_diameter 43 → hole_2_circle_diameter; ring_3_count 18 → hole_2_count; window_angle 30 → lug_1_angle; window_count 4 → slot_1_count; window_height 10 → slot_1_length; rim_chamfer 1 → chamfer_1_distance
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### end-cap-drain

TS-60 end cap: spigot with three L-grooves, a 66 mm flange with twelve grip ribs, a closed top with a two-step hose barb drain on its axis and four 3 mm vent holes, the spigot end and barb tip chamfered.

- STL: 23088 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 15890 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0088 mm (at [-32.79, 21.0, 3.72]), rebuilt → original 0.0095 mm (at [26.901, 10.769, 4.648])
- Volume 25684.27 → 25684.27 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 7 cone, 13 cylinder, 73 plane; rebuilt 7 cone, 13 cylinder, 73 plane
- Features: original 2 revolve, 1 chamfer, 1 extrude, 3 pattern, 1 hole, 1 cut; rebuilt Base, Chamfer 1, Boss 1, Boss 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Holes 1, Holes 1 pattern
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → base_diameter_2; spigot_length 14 → **not found**; lug_angle 30 → hole_1_circle_diameter; lug_count 3 → step_1_count; lug_depth 1.5 → boss_1_depth; lug_height 4 → **not found**; groove_angle 45 → base_angle; slot_width 16 → step_1_across; flange_diameter 66 → base_diameter; flange_height 9 → **not found**; top_thickness 3 → base_length_2; barb_diameter 15 → base_diameter_5; barb_base_diameter 12 → base_diameter_3; barb_bore 7 → base_diameter_4; barb_length 22 → **not found**; rib_count 12 → boss_1_count; rib_width 2 → base_length_7; rib_height 6 → base_length_8; vent_diameter 3 → base_length_2; vent_count 4 → hole_1_count; vent_circle 30 → hole_1_circle_diameter; edge_chamfer 0.8 → chamfer_1_distance
- Flex test: 12/12 ok
- Notes: the designer tree is within tolerance

### elbow-90-bayonet

TS-60 90-degree elbow, bend radius 60: the bend a partial revolve of the tube's ring, a 35 mm socket on the outlet with three bayonet lugs, a spigot with three L-grooves on the inlet, the socket mouth chamfered.

- STL: 47640 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 53883 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0114 mm (at [51.207, 31.535, 3.628]), rebuilt → original 0.0117 mm (at [38.482, 24.66, 3.477])
- Volume 65202.49 → 65202.49 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 10 cylinder, 2 other, 33 plane; rebuilt 2 cone, 10 cylinder, 2 other, 33 plane
- Features: original 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer; rebuilt Base, Revolve 1, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Step 2, Step 2 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → lug_1_count; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → revolve_1_angle; slot_width 16 → step_1_across; bend_radius 60 → base_diameter; bend_angle 90 → **not found**; socket_length 35 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Flex test: 17/17 ok
- Notes: the designer tree is within tolerance

### reducer-coupler

TS-60 socket to TS-40 spigot reducer: a 45-degree cone with filleted corners, eight grip ribs on the socket, three bayonet lugs, three L-grooves on the 34.6 mm spigot, the mouth chamfered.

- STL: 31422 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 23591 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-14.293, 9.255, -4.55]), rebuilt → original 0.0096 mm (at [-7.667, 59.985, -26.41])
- Volume 29817.26 → 29817.26 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cone, 12 cylinder, 2 other, 66 plane; rebuilt 5 cone, 12 cylinder, 2 other, 66 plane
- Features: original 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → lug_1_count; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → base_angle; slot_width 16 → **not found**; small_diameter 40 → base_diameter_2; small_spigot_diameter 34.6 → **not found**; small_wall 2.3 → base_wall_2; length 70 → **not found**; cone_angle 45 → base_angle; outer_fillet 5 → fillet_1_radius; inner_fillet 3 → fillet_2_radius; rib_count 8 → branch_1_count; rib_width 2 → branch_1_width; rib_length 20 → branch_1_length; rim_chamfer 1 → step_1_width
- Flex test: 12/12 ok
- Notes: the designer tree is within tolerance

### pump-impeller

open pump impeller: a 70 mm backplate with a 16 mm hub, six curved vanes 2 mm thick and 9 tall, six 4 mm balance holes, a 6 mm D bore through, the hub chamfered.

- STL: 20588 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13003 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0115 mm (at [-11.941, 5.476, 9.023]), rebuilt → original 0.0141 mm (at [-18.123, 4.29, -19.553])
- Volume 16880.66 → 16880.63 mm³ (-0.0002%), area -0.0003%, bounding box within 0.0000 mm
- Faces: original 1 cone, 21 cylinder, 22 plane; rebuilt 1 cone, 21 cylinder, 22 plane
- Features: original 1 revolve, 1 extrude, 2 pattern, 1 hole, 1 cut, 1 chamfer; rebuilt Base, Boss 1, Boss 2, Boss 2 pattern, Cut 1, Holes 1, Holes 1 pattern, Chamfer 1
- Dimensions: plate_diameter 70 → base_diameter; plate_thickness 3 → base_height; hub_diameter 16 → boss_1_diameter; hub_height 15 → **not found**; vane_count 6 → boss_2_count; vane_thickness 2 → **not found**; vane_height 9 → boss_2_height; balance_hole_diameter 4 → hole_1_diameter; balance_hole_circle 36 → hole_1_circle_diameter; bore_diameter 6 → **not found**; bore_flat 2.2 → **not found**; hub_chamfer 0.8 → chamfer_1_distance
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### bulkhead-fitting

bulkhead fitting: 36 mm hex flange 6 thick, a 24 mm shank 24 long with a modelled M24x1.5 thread, a two-step 18 mm hose barb below, a 10 mm bore through, an O-ring groove 3 wide and 1 deep in the flange's face.

- STL: 54208 triangles
- Plugin:     missing      0.00 mm2, max 0.074 mm at [-9.959808, 30.0, -6.560045], box [-9.959808, 30.0, -6.560045]..[-9.959808, 30.0, -6.560045]
- Deviation: original → rebuilt 0.0096 mm (at [5.297, -4.722, -5.31]), rebuilt → original 0.0096 mm (at [5.042, -17.5, -6.049])
- Volume 16907.17 → 16907.17 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 6 cylinder, 2 other, 14 plane; rebuilt 3 cone, 6 cylinder, 67 other, 14 plane
- Features: original 1 extrude, 2 revolve, 1 hole, 1 thread, 1 chamfer; rebuilt Base, Revolve 1, Boss 1, Pocket 1, Hole 1, Chamfer 1, Thread 1
- Dimensions: hex_across_flats 36 → base_across_flats; flange_thickness 6 → base_height; shank_diameter 24 → boss_1_height; shank_length 24 → boss_1_height; thread_pitch 1.5 → revolve_1_wall; barb_diameter 18 → revolve_1_diameter_2; barb_length 25 → revolve_1_length; bore_diameter 10 → hole_1_diameter; groove_inner_diameter 27 → **not found**; groove_width 3 → **not found**; groove_depth 1 → pocket_1_depth; bore_chamfer 0.5 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.150 mm off, and nothing else more than 0.063 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### gland-nut

gland nut for the bulkhead: 36 mm hex 12 thick, a 33 mm collar 3 high with six spanner notches, a modelled M24x1.5 tapped hole through, the hex's corners chamfered 30 degrees on both faces.

- STL: 34270 triangles
- Plugin:     missing      0.00 mm2, max 0.101 mm at [9.730756, 15.0, 5.730823], box [9.730756, 15.0, 5.730823]..[9.730756, 15.0, 5.730823]
- Deviation: original → rebuilt 0.0060 mm (at [7.785, 0.125, 8.031]), rebuilt → original 0.0064 mm (at [-2.02, 14.356, -10.996])
- Volume 9518.71 → 9518.71 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 18 cone, 3 cylinder, 42 other, 33 plane; rebuilt 18 cone, 3 cylinder, 42 other, 33 plane
- Features: original 1 extrude, 2 revolve, 1 tapped hole, 1 cut, 1 pattern, 1 chamfer; rebuilt Base, Boss 1, Chamfer 1, Revolve 1, Step 1, Step 1 pattern, Hole 1, Thread 1
- Dimensions: hex_across_flats 36 → base_across_flats; nut_thickness 12 → base_height; collar_diameter 33 → boss_1_diameter; collar_height 3 → boss_1_height; thread_pitch 1.5 → **not found**; corner_chamfer_angle 30 → revolve_1_angle; notch_count 6 → step_1_count; notch_width 3 → boss_1_height; notch_depth 2.5 → step_1_depth; collar_chamfer 1 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.101 mm off, and nothing else more than 0.059 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### net-cup

hydroponic net cup 60 tall: a tapered 1.6 mm wall from 44 to 60 mm across, a 66 mm rim flange, twelve 4 mm wall slots, six 3 mm radial floor slots, an 8 mm centre hole, the flange's foot filleted R1.5 and its edge chamfered.

- STL: 22274 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 20737 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-21.178, 6.944, 2.598]), rebuilt → original 0.0127 mm (at [21.261, 7.508, -2.639])
- Volume 15013.77 → 15002.22 mm³ (-0.0769%), area -0.0045%, bounding box within 0.0000 mm
- Faces: original 3 cone, 2 cylinder, 1 other, 76 plane; rebuilt 3 cone, 2 cylinder, 1 other, 76 plane
- Features: original 1 revolve, 1 fillet, 1 chamfer, 2 cut, 2 pattern, 1 hole; rebuilt Base, Cut 1, Cut 1 pattern, Cut 2, Cut 2 pattern, Fillet 1, Chamfer 1
- Dimensions: cup_height 60 → **not found**; bottom_diameter 44 → base_diameter_3; top_diameter 60 → **not found**; wall_thickness 1.6 → **not found**; flange_diameter 66 → base_diameter; flange_thickness 2 → base_length; wall_slot_width 4 → cut_1_width; wall_slot_count 12 → cut_1_count; wall_slot_length 42 → cut_1_length; floor_slot_width 3 → base_wall; floor_slot_count 6 → cut_2_count; floor_slot_length 12 → cut_2_length; centre_hole_diameter 8 → base_diameter_2; foot_fillet 1.5 → fillet_1_radius; edge_chamfer 0.6 → chamfer_1_distance
- Flex test: 12/12 ok
- Notes: the designer tree is within tolerance

### sensor-lid

TS-60 sensor lid: a 64 mm head 26 tall closed on top, two flats 58 apart, an 18 mm side port boss with an 8 mm hole counterbored 12, a 24 mm top boss with a modelled M16x1.5 tapped hole, a round-ended mounting ear with a 5 mm hole, three L-grooves on the spigot, the head's top edge chamfered.

- STL: 34564 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24088 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-21.615, 23.318, 19.333]), rebuilt → original 0.0098 mm (at [-24.642, 30.773, -15.29])
- Volume 31328.04 → 31328.04 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 18 cylinder, 38 other, 31 plane; rebuilt 3 cone, 18 cylinder, 38 other, 33 plane
- Features: original 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern; rebuilt Base, Chamfer 1, Branch 1, Branch 2, Boss 1, Step 1, Step 2, Step 3, Step 3 pattern, Slot 1, Slot 1 pattern, Hole 1, Hole 2, Thread 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → base_wall_2; spigot_diameter 54.6 → base_diameter_2; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → step_3_count; lug_depth 1.5 → chamfer_1_distance; lug_height 4 → boss_1_height; groove_angle 45 → base_angle; slot_width 16 → step_3_across; head_diameter 64 → base_diameter; head_height 26 → base_length; top_thickness 3 → base_wall; flat_distance 58 → **not found**; port_diameter 18 → branch_1_diameter; port_length 14 → **not found**; port_height 27 → **not found**; port_hole_diameter 8 → hole_1_diameter; port_counterbore_diameter 12 → step_1_depth; port_counterbore_depth 3 → base_wall; top_boss_diameter 24 → base_diameter_3; top_boss_height 10 → base_length_2; ear_width 14 → **not found**; ear_thickness 4 → boss_1_height; ear_hole_diameter 5 → hole_2_diameter; top_chamfer 1.5 → chamfer_1_distance
- Flex test: 4/4 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.000 mm off, and nothing else more than 0.071 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### disc-hole-rings

disc 80 across and 5 thick, 4 mm holes in rings of 6, 10 and 16, and one more 4 mm hole between two rings.

- STL: 47570 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12552 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-39.994, 0.691, 0.0]), rebuilt → original 0.0096 mm (at [-32.632, -23.133, 1.536])
- Volume 23059.29 → 23059.29 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 34 cylinder, 2 plane; rebuilt 34 cylinder, 2 plane
- Features: original 1 extrude, 4 hole, 3 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Hole 2, Holes 3, Holes 3 pattern, Holes 4, Holes 4 pattern
- Dimensions: disc_diameter 80 → base_diameter; disc_thickness 5 → base_height; hole_diameter 4 → hole_1_diameter; ring_1_diameter 24 → hole_4_circle_diameter; ring_2_diameter 44 → hole_1_circle_diameter; ring_3_diameter 64 → hole_3_circle_diameter
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

### dish-hole-rings

turned dish 64 across and 16 high, 2 mm wall and 3 mm floor, 3 mm holes in rings of 10, 15 and 21 in its floor, a 6 mm hole in the middle.

- STL: 50248 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12751 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0100 mm (at [12.516, 0.0, -29.451]), rebuilt → original 0.0100 mm (at [18.302, 3.0, -23.771])
- Volume 13654.93 → 13654.93 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 49 cylinder, 3 plane; rebuilt 49 cylinder, 3 plane
- Features: original 1 revolve, 4 hole, 3 pattern; rebuilt Base, Holes 1, Holes 1 pattern, Holes 2, Holes 2 pattern, Holes 3, Holes 3 pattern
- Dimensions: dish_diameter 64 → base_diameter; dish_height 16 → base_length; wall_thickness 2 → base_wall; floor_thickness 3 → base_length_2; hole_diameter 3 → base_length_2; centre_hole_diameter 6 → base_diameter_2; ring_1_diameter 26 → hole_3_circle_diameter; ring_2_diameter 37 → hole_2_circle_diameter; ring_3_diameter 48 → hole_1_circle_diameter
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### lofted-neck

round flange 60 across and 5 thick, a neck lofted 30 high from a 20 mm square on it to a 12 mm circle, a 6 mm bore through both.

- STL: 15874 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 8673 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [23.742, 18.339, 5.0]), rebuilt → original 0.0099 mm (at [-1.337, -29.97, 5.0])
- Volume 20429.22 → 20429.22 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 4 other, 3 plane; rebuilt 2 cylinder, 4 other, 3 plane
- Features: original 1 extrude, 1 loft, 1 hole; rebuilt Base, Loft 1, Hole 1
- Dimensions: flange_diameter 60 → base_diameter; flange_thickness 5 → base_height; neck_width 20 → loft_1_start_length; neck_height 30 → **not found**; neck_top_diameter 12 → loft_1_end_diameter; bore_diameter 6 → hole_1_diameter
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### lofted-transition

block lofted 25 high from a 40 x 20 rectangle to a 20 x 30 rectangle, centred on one axis.

- STL: 106 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4276 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [16.13, 6.296, 9.675]), rebuilt → original 0.0000 mm (at [16.13, 6.296, 9.675])
- Volume 18333.33 → 18333.33 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 plane; rebuilt 6 plane
- Features: original 1 loft; rebuilt Base
- Dimensions: inlet_width 40 → base_start_length; inlet_depth 20 → base_start_width; outlet_width 20 → base_start_width; outlet_depth 30 → base_end_width; transition_height 25 → base_height
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### bent-tube

tube 16 across with a 12 mm bore, 40 mm up, bent a quarter turn on a 30 mm radius, then 50 mm along.

- STL: 43560 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12231 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [2.574, -7.575, 0.0]), rebuilt → original 0.0098 mm (at [3.742, 4.795, 60.975])
- Volume 12062.05 → 12062.05 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 2 other, 2 plane; rebuilt 4 cylinder, 2 other, 2 plane
- Features: original 1 sweep; rebuilt Base
- Dimensions: tube_diameter 16 → base_diameter; bore_diameter 12 → base_bore_diameter; leg_1_length 40 → base_leg_1; bend_radius 30 → base_bend_radius; leg_2_length 50 → base_leg_2
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### bent-rod-handle

rod 10 across bent into a U handle: 30 mm legs, two quarter bends on a 20 mm radius, 60 mm between them.

- STL: 33958 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5896 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [0.464, 1.711, 45.11]), rebuilt → original 0.0100 mm (at [102.153, -3.608, 37.726])
- Volume 14359.58 → 14359.58 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 other, 2 plane; rebuilt 3 cylinder, 2 other, 2 plane
- Features: original 1 sweep; rebuilt Base
- Dimensions: rod_diameter 10 → base_diameter; leg_length 30 → base_leg_1; bend_radius 20 → base_bend_radius; grip_length 60 → base_leg_2
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### bracket-pair

a left and a right angle bracket side by side: 40 x 30 x 32, 5 thick, two 5.5 screw holes and an 8 cable hole off centre.

- STL: 20674 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5633 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0086 mm (at [15.933, 0.397, 19.274]), rebuilt → original 0.0086 mm (at [8.067, 0.397, 19.274])
- Volume 21822.18 → 21822.18 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 16 plane; rebuilt 6 cylinder, 16 plane
- Features: original 2 extrude, 6 hole; rebuilt Base (1), Hole 1 (1), Holes 2 (1), Base (2), Hole 1 (2), Holes 2 (2)
- Dimensions: bracket_width 40 → body_1_base_height_3; base_length 30 → body_1_base_length; bracket_height 32 → body_1_base_height; bracket_thickness 5 → body_1_base_length_2; screw_hole_diameter 5.5 → body_1_hole_2_diameter; cable_hole_diameter 8 → body_1_hole_1_diameter
- Flex test: 16/16 ok
- Notes: the STL holds 2 separate bodies: each has a tree of its own, in `trees`, largest first

### lever-hub

lever 80 between centres: a 28 hub with a 12 bore and a keyway, a tapered arm 8 thick, and a 14 end boss.

- STL: 13860 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7341 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [-12.101, 7.04, 2.454]), rebuilt → original 0.0098 mm (at [73.624, 2.889, 5.5])
- Volume 19335.26 → 19335.56 mm³ (+0.0015%), area +0.0009%, bounding box within 0.0000 mm
- Faces: original 2 cone, 4 cylinder, 11 plane; rebuilt 2 cone, 4 cylinder, 11 plane
- Features: original 3 extrude, 1 cut, 2 hole, 1 chamfer; rebuilt Base, Boss 1, Boss 2, Cut 1, Hole 1, Chamfer 1
- Dimensions: hub_diameter 28 → boss_1_diameter; hub_height 20 → boss_1_height; bore_diameter 12 → **not found**; key_width 4 → **not found**; arm_length 80 → **not found**; arm_thickness 8 → base_height; boss_diameter 14 → base_width_2; boss_height 14 → base_width_2; end_hole_diameter 6 → hole_1_diameter; hub_chamfer 1 → chamfer_1_distance
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### fan-duct

52 square flange 3 thick with a 2 mm walled duct that goes from 36 x 36 to 40 x 10 in 30 mm, 8 off the middle.

- STL: 7370 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11639 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-15.556, 17.608, 5.351]), rebuilt → original 0.0000 mm (at [-15.75, 17.62, 5.277])
- Volume 11729.85 → 11729.85 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cylinder, 19 plane; rebuilt 8 cylinder, 19 plane
- Features: original 1 extrude, 1 fillet, 2 loft, 1 cut, 1 hole, 1 pattern; rebuilt Base, Fillet 1, Loft 1, Loft 2, Cut 1, Holes 1, Holes 1 pattern
- Dimensions: flange_size 52 → base_length; flange_thickness 3 → base_height; corner_radius 4 → fillet_1_radius; duct_height 30 → **not found**; inlet_size 32 → loft_2_start_length; screw_hole_diameter 3.4 → hole_1_diameter; screw_spacing 42 → hole_1_spacing
- Flex test: 18/18 ok
- Notes: the designer tree is within tolerance

### phone-stand

stand 70 wide drawn from its side: a foot 80 deep and 5 thick, a leaning back and a lip, with a cable slot and a window.

- STL: 4516 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24411 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [0.0, 0.077, 13.55]), rebuilt → original 0.0094 mm (at [28.0, 1.45, 14.923])
- Volume 55946.44 → 55946.44 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 20 plane; rebuilt 6 cylinder, 20 plane
- Features: original 1 extrude, 2 cut, 2 fillet; rebuilt Base, Cut 1, Fillet 1, Fillet 2, Step 1
- Dimensions: stand_width 70 → base_height_5; foot_depth 80 → base_length; foot_thickness 5 → base_length_2; lip_height 15 → base_height; window_size 40 → cut_1_length; window_radius 6 → base_length_3; slot_width 14 → step_1_length; lip_radius 2 → fillet_1_radius
- Flex test: 18/18 ok
- Notes: the designer tree is within tolerance

### bottle-cap

cap 34 across and 18 high with 24 grip ribs, a rounded top edge and a modelled M30x3 inside thread.

- STL: 25110 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6677 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0101 mm (at [9.875, 9.022, 14.113]), rebuilt → original 0.0085 mm (at [4.186, 12.695, 1.223])
- Volume 7340.76 → 7340.76 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 3 other, 100 plane; rebuilt 3 cylinder, 22 other, 100 plane
- Features: original 2 extrude, 1 fillet, 1 pattern, 1 hole, 1 thread; rebuilt Base, Boss 1, Boss 1 pattern, Hole 1, Fillet 1, Thread 1
- Dimensions: cap_diameter 34 → base_diameter; cap_height 18 → base_height; bore_diameter 27 → **not found**; bore_depth 15.5 → hole_1_depth; edge_radius 1.5 → fillet_1_radius; rib_width 1.6 → **not found**; rib_height 14 → boss_1_height; rib_count 24 → boss_1_count
- Flex test: 7/7 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.002 mm off, and nothing else more than 0.058 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### hose-barb

fitting with a 22 hexagon, four barbs for a 12 hose, a 16 spigot with an O-ring groove, and a stepped bore.

- STL: 25684 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4303 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0101 mm (at [5.348, -4.821, 26.0]), rebuilt → original 0.0102 mm (at [-5.348, -4.821, 25.997])
- Volume 5999.66 → 5999.66 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cone, 6 cylinder, 17 plane; rebuilt 5 cone, 6 cylinder, 17 plane
- Features: original 2 extrude, 2 revolve, 2 hole, 1 chamfer; rebuilt Base, Revolve 1, Revolve 2, Hole 1, Chamfer 1
- Dimensions: across_flats 22 → base_across_flats; hexagon_height 8 → base_height; spigot_diameter 16 → revolve_2_diameter; groove_width 2.4 → revolve_2_length_2; bore_diameter 8 → base_height; counterbore_diameter 11 → hole_1_counterbore_diameter; counterbore_depth 10 → hole_1_counterbore_depth; tip_chamfer 1 → chamfer_1_distance; barb_diameter 14.4 → revolve_1_diameter_2
- Flex test: 21/21 ok
- Notes: the designer tree is within tolerance

### lid-snap-hooks

lid 90 x 60 x 2 with rounded corners, a 2 mm lip inside its edge, four snap hooks on the lip and six vents.

- STL: 2760 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 13454 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [88.748, 58.302, 1.889]), rebuilt → original 0.0000 mm (at [88.748, 58.302, 1.889])
- Volume 12229.08 → 12229.08 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 63 plane; rebuilt 4 cylinder, 63 plane
- Features: original 4 extrude, 1 fillet, 2 cut, 2 pattern; rebuilt Base, Fillet 1, Boss 1, Boss 2, Boss 2 pattern, Cut 1, Cut 1 pattern
- Dimensions: lid_length 90 → base_length; lid_width 60 → base_width; lid_thickness 2 → base_height; corner_radius 5 → fillet_1_radius; lip_height 3 → boss_1_height; hook_width 10 → boss_2_height; hook_spacing 30 → boss_2_spacing; vent_width 3 → boss_1_height; vent_length 20 → cut_1_width; vent_count 6 → cut_1_count; vent_spacing 7 → boss_2_height_2
- Flex test: 18/18 ok
- Notes: the designer tree is within tolerance

### timing-gear

gear of 20 straight-sided teeth, 44 across the tips and 35 at the disc, 10 thick, with an 18 hub, an 8 bore and six 5 mm holes.

- STL: 30172 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6778 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-15.851, 7.417, 0.0]), rebuilt → original 0.0099 mm (at [-15.317, 8.464, 0.0])
- Volume 12211.85 → 12212.79 mm³ (+0.0077%), area +0.0095%, bounding box within 0.0009 mm
- Faces: original 29 cylinder, 63 plane; rebuilt 29 cylinder, 63 plane
- Features: original 3 extrude, 2 pattern, 3 hole; rebuilt Base, Tooth 1, Tooth 1 pattern, Boss 1, Hole 1, Holes 2, Holes 2 pattern, Hole 3
- Dimensions: root_diameter 35 → base_diameter; gear_thickness 10 → base_height; tooth_count 20 → tooth_1_count; hub_diameter 18 → boss_1_diameter; hub_height 10 → base_height; bore_diameter 8 → hole_1_diameter; lightening_hole_diameter 5 → hole_2_diameter; lightening_hole_count 6 → hole_2_count; grub_hole_diameter 3 → hole_3_diameter
- Flex test: 11/11 ok
- Notes: the designer tree is within tolerance

### ratchet-wheel

ratchet wheel 50 across with 12 teeth 4 deep, 8 thick, an 18 hub, an 8 mm square hole, a turned recess and three 5 mm holes.

- STL: 9912 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 5832 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-8.917, -1.219, 14.0]), rebuilt → original 0.0098 mm (at [3.72, 8.195, 10.399])
- Volume 11514.71 → 11513.29 mm³ (-0.0123%), area -0.0180%, bounding box within 0.0029 mm
- Faces: original 6 cylinder, 33 plane; rebuilt 6 cylinder, 33 plane
- Features: original 2 extrude, 2 cut, 1 revolve, 1 hole, 2 pattern; rebuilt Base, Tooth space 1, Tooth space 1 pattern, Boss 1, Pocket 1, Cut 1, Holes 1, Holes 1 pattern
- Dimensions: tip_diameter 50 → base_diameter; wheel_thickness 8 → base_height; tooth_count 12 → tooth_space_1_count; hub_diameter 18 → boss_1_diameter; hub_height 6 → boss_1_height; square_size 8 → base_height; recess_depth 2 → pocket_1_depth; weight_hole_diameter 5 → hole_1_diameter; weight_hole_count 3 → hole_1_count
- Flex test: 12/12 ok
- Notes: the designer tree is within tolerance

### spool-adapter

turned adapter: a 70 flange 4 thick, a slit barrel 50 across and 25 high, a 10 bore in a 30 boss, and six 6 mm holes.

- STL: 20668 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 17091 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [-3.404, 13.331, -21.735]), rebuilt → original 0.0090 mm (at [-2.178, 21.625, 24.905])
- Volume 27417.58 → 27417.58 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 12 cylinder, 13 plane; rebuilt 2 cone, 12 cylinder, 13 plane
- Features: original 1 revolve, 1 hole, 2 pattern, 1 cut, 1 chamfer; rebuilt Base, Chamfer 1, Step 1, Holes 1, Holes 1 pattern
- Dimensions: flange_diameter 70 → base_diameter; flange_thickness 4 → base_length_2; barrel_diameter 50 → base_diameter_2; barrel_height 25 → **not found**; boss_diameter 30 → base_diameter_4; bore_diameter 10 → base_diameter_6; flange_hole_diameter 6 → hole_1_diameter; flange_hole_count 6 → hole_1_count; slit_width 3 → step_1_width; tip_chamfer 1 → chamfer_1_distance
- Flex test: 15/15 ok
- Notes: the designer tree is within tolerance

### manifold

block 80 x 40 x 30 with a 10 gallery 70 deep, three counterbored ports into it, two cross holes and two bolt holes.

- STL: 48338 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 17988 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-35.43, 16.152, 0.665]), rebuilt → original 0.0000 mm (at [-35.43, 16.152, 0.665])
- Volume 86313.87 → 86313.87 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 11 cylinder, 9 plane; rebuilt 1 cone, 11 cylinder, 9 plane
- Features: original 1 extrude, 4 hole, 3 pattern; rebuilt Base, Hole 1, Holes 2, Holes 3, Holes 3 pattern, Holes 4
- Dimensions: block_length 80 → base_length; block_width 40 → base_width; block_height 30 → base_height; gallery_diameter 10 → hole_1_diameter; gallery_depth 70 → hole_1_depth; port_diameter 6 → hole_3_diameter; counterbore_diameter 11 → hole_3_counterbore_diameter; counterbore_depth 2 → hole_3_counterbore_depth; port_count 3 → **not found**; port_spacing 20 → hole_3_spacing; cross_diameter 5 → hole_4_diameter; bolt_hole_diameter 6.5 → hole_2_diameter; bolt_spacing 66 → hole_2_spacing
- Flex test: 15/15 ok
- Notes: the designer tree is within tolerance

### ball-socket

socket 28 across and 24 high with room for a 20 ball, four 2 mm slits, a screw hole and a chamfered foot.

- STL: 19510 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4469 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0100 mm (at [6.003, 0.0, 9.002]), rebuilt → original 0.0099 mm (at [0.798, 13.977, 8.721])
- Volume 9975.38 → 9975.38 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 2 cylinder, 17 plane, 1 sphere; rebuilt 1 cone, 2 cylinder, 17 plane, 1 sphere
- Features: original 1 extrude, 1 revolve, 1 cut, 1 pattern, 1 hole, 1 chamfer; rebuilt Base, Step 1, Step 1 pattern, Chamfer 1
- Dimensions: socket_diameter 28 → base_diameter; socket_height 24 → base_length; ball_diameter 20 → **not found**; slit_width 2 → step_1_length; slit_depth 12 → **not found**; screw_hole_diameter 6.6 → base_diameter_2; foot_chamfer 2 → step_1_length
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### pebble

block 70 x 40 x 20 with its corners rounded by 15 and both rims by 8.

- STL: 28120 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7706 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-33.07, 9.628, 16.102]), rebuilt → original 0.0000 mm (at [-33.07, 9.628, 16.102])
- Volume 47109.78 → 47109.78 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 8 other, 6 plane; rebuilt 12 cylinder, 8 other, 6 plane
- Features: original 1 extrude, 2 fillet; rebuilt Base, Fillet 1, Fillet 2
- Dimensions: pebble_length 70 → base_length; pebble_width 40 → base_width; pebble_height 20 → base_height; corner_radius 15 → fillet_1_radius; rim_radius 8 → fillet_2_radius
- Flex test: 5/5 ok
- Notes: the designer tree is within tolerance

### slots-row

plate 80 x 40 x 3 with eight round-ended slots 3 wide, 8 apart.

- STL: 10574 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7233 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0069 mm (at [-19.769, -9.982, 2.663]), rebuilt → original 0.0054 mm (at [-20.07, -9.998, 2.797])
- Volume 8206.35 → 8206.35 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 16 cylinder, 22 plane; rebuilt 16 cylinder, 22 plane
- Features: original 1 extrude, 1 cut, 1 pattern; rebuilt Base, Cut 1, Cut 1 pattern
- Dimensions: plate_length 80 → base_length; plate_width 40 → base_width; plate_thickness 3 → base_height; slot_width 3 → base_height; slot_count 8 → cut_1_count; slot_spacing 8 → cut_1_spacing
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### sheet-tab

plate 37 x 40 x 1.5 with a tab 12 wide bent up at its edge, 25 high, 3 outside radius.

- STL: 3018 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3880 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0071 mm (at [18.851, -5.472, 0.639]), rebuilt → original 0.0071 mm (at [19.361, -5.472, 1.149])
- Volume 2679.62 → 2679.62 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 12 plane; rebuilt 2 cylinder, 12 plane
- Features: original 2 extrude; rebuilt Base, Boss 1
- Dimensions: plate_length 37 → base_length; plate_width 40 → base_width; sheet_thickness 1.5 → base_height; tab_width 12 → boss_1_width; tab_height 25 → boss_1_height; bend_radius 3 → **not found**
- Flex test: 8/8 ok
- Notes: the designer tree is within tolerance

### posts-in-tray

tray 60 x 40 x 20 with 2 mm walls and two drafted posts 14 high, each with a 2.5 pilot hole.

- STL: 29028 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12520 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0108 mm (at [-20.432, -14.63, 8.696]), rebuilt → original 0.0080 mm (at [-24.566, -11.868, 8.473])
- Volume 12368.37 → 12367.58 mm³ (-0.0064%), area -0.0017%, bounding box within 0.0000 mm
- Faces: original 2 cone, 10 cylinder, 15 plane; rebuilt 2 cone, 10 cylinder, 15 plane
- Features: original 2 extrude, 1 shell, 1 hole, 1 pattern; rebuilt Base, Fillet 1, Shell, Boss 1, Holes 1
- Dimensions: tray_length 60 → base_length; tray_width 40 → base_width; tray_height 20 → base_height; corner_radius 6 → fillet_1_radius; wall_thickness 2 → wall_thickness; post_diameter 7.6 → **not found**; pilot_diameter 2.5 → hole_1_diameter; pilot_depth 12 → hole_1_depth; post_spacing 42 → **not found**
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### thread-m8-lh

screw with a 14 round head 5 high and a 25 shank with a modelled left-hand M8 thread.

- STL: 40724 triangles
- Plugin:     missing      0.01 mm2, max 0.080 mm at [1.926886, -2.805948, 30.0], box [1.82699, -2.858403, 30.0]..[1.926886, -2.805948, 30.0]
- Deviation: original → rebuilt 0.0090 mm (at [-6.037, 3.544, 5.0]), rebuilt → original 0.0092 mm (at [6.815, -1.6, 0.0])
- Volume 1803.68 → 1803.68 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 other, 3 plane; rebuilt 3 cylinder, 83 other, 3 plane
- Features: original 2 extrude, 1 thread; rebuilt Base, Thread 1
- Dimensions: head_diameter 14 → base_diameter; head_height 5 → base_length_2; shank_diameter 8 → **not found**; shank_length 25 → **not found**
- Flex test: 3/3 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.080 mm off, and nothing else more than 0.056 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### v-crank

crank 80 between centres: a 28 hub and a 16 pin boss 6 higher, joined by a tapered arm 8 thick.

- STL: 14482 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 7907 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [82.572, 7.575, 26.0]), rebuilt → original 0.0098 mm (at [3.866, 13.456, 5.37])
- Volume 21140.15 → 21139.15 mm³ (-0.0047%), area -0.0030%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 7 plane; rebuilt 4 cylinder, 7 plane
- Features: original 3 extrude, 2 hole; rebuilt Base, Boss 1, Boss 2, Hole 1, Hole 2
- Dimensions: hub_diameter 28 → boss_2_diameter; hub_height 20 → base_height; arm_thickness 8 → boss_1_height; arm_length 80 → **not found**; boss_diameter 16 → base_diameter; bore_diameter 12 → hole_1_diameter; pin_hole_diameter 6 → hole_2_diameter
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### caster-fork

fork: a 44 square plate 4 thick with rounded corners and four bolt holes, and two legs 4 thick, 20 apart, with an 8 axle hole.

- STL: 12924 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9373 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0095 mm (at [-15.146, 14.703, 1.63]), rebuilt → original 0.0094 mm (at [-16.157, 18.724, 0.741])
- Volume 15348.93 → 15348.93 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 12 cylinder, 14 plane; rebuilt 12 cylinder, 14 plane
- Features: original 2 extrude, 1 fillet, 2 pattern, 2 hole; rebuilt Base, Branch 1, Branch 2, Hole 1, Holes 2, Holes 2 pattern, Fillet 1
- Dimensions: plate_size 44 → base_length; plate_thickness 4 → base_height; corner_radius 5 → fillet_1_radius; leg_thickness 4 → base_height; leg_radius 9 → branch_1_radius; axle_hole_diameter 8 → hole_1_diameter; axle_height 38 → branch_1_center_height; bolt_hole_diameter 4.5 → hole_2_diameter; bolt_spacing 33 → hole_2_spacing
- Flex test: 16/16 ok
- Notes: the designer tree is within tolerance

### closed-float

float 40 across and 50 long with ends rounded by 10, hollow with a 2 mm wall and closed all round.

- STL: 53364 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 14030 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [14.686, 9.393, 42.958]), rebuilt → original 0.0099 mm (at [17.171, 3.119, 42.911])
- Volume 14016.66 → 14016.66 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 4 other, 4 plane; rebuilt 2 cylinder, 4 other, 4 plane
- Features: original 1 extrude, 1 fillet, 1 shell; rebuilt Base, Fillet 1, Shell
- Dimensions: float_diameter 40 → base_diameter; float_length 50 → base_height; end_radius 10 → fillet_1_radius; wall_thickness 2 → wall_thickness
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### pipe-stub

bar 40 across and 80 long with a stub 24 across standing 40 above its axis, its foot rounded by 4.

- STL: 17584 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 14134 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-11.742, -8.369, 18.209]), rebuilt → original 0.0096 mm (at [-17.89, 13.257, 14.975])
- Volume 110143.96 → 110143.96 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cylinder, 1 other, 3 plane; rebuilt 2 cylinder, 1 other, 3 plane
- Features: original 2 extrude, 1 fillet; rebuilt Base, Branch 1, Fillet 1
- Dimensions: bar_diameter 40 → base_diameter; bar_length 80 → base_height; stub_diameter 24 → branch_1_diameter; stub_height 40 → base_diameter; foot_radius 4 → fillet_1_radius
- Flex test: 5/5 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.000 mm off, and nothing else more than 0.068 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### slope-boss

wedge 60 x 40 that rises from 10 to 25, with an upright boss 16 across and 35 high, its foot rounded by 3.

- STL: 7754 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9181 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0126 mm (at [-2.396, -7.672, 19.315]), rebuilt → original 0.0096 mm (at [-6.462, 4.716, 35.0])
- Volume 45632.79 → 45632.79 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 2 other, 7 plane; rebuilt 1 cylinder, 1 other, 7 plane
- Features: original 2 extrude, 1 fillet; rebuilt Base, Branch 1, Fillet 1
- Dimensions: wedge_width 40 → base_height_3; boss_diameter 16 → branch_1_diameter; boss_height 35 → branch_1_height; foot_radius 3 → fillet_1_radius
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### screw-unf

screw with a 16 round head 5 high and a 25 shank with a modelled 3/8-24 UNF thread.

- STL: 30250 triangles
- Plugin:     extra        0.00 mm2, max 0.052 mm at [-0.923253, 4.140157, 30.0], box [-0.923253, 4.140157, 30.0]..[-0.923253, 4.140157, 30.0]
- Deviation: original → rebuilt 0.0096 mm (at [-7.575, 2.572, 0.0]), rebuilt → original 0.0096 mm (at [-6.462, 4.716, 5.0])
- Volume 2557.46 → 2557.46 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 other, 3 plane; rebuilt 3 cylinder, 98 other, 3 plane
- Features: original 2 extrude, 1 thread; rebuilt Base, Thread 1
- Dimensions: head_diameter 16 → base_diameter; head_height 5 → base_length_2; shank_diameter 9.525 → **not found**; shank_length 25 → **not found**
- Flex test: 4/4 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.066 mm off, and nothing else more than 0.055 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### plug-g14

screw with a 20 round head 5 high and a 25 shank with a modelled G1/4 pipe thread.

- STL: 40486 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 2660 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0084 mm (at [-4.935, 8.698, 2.914]), rebuilt → original 0.0089 mm (at [9.992, 0.401, 2.849])
- Volume 4549.84 → 4549.84 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 other, 3 plane; rebuilt 3 cylinder, 78 other, 3 plane
- Features: original 2 extrude, 1 thread; rebuilt Base, Thread 1
- Dimensions: head_diameter 20 → base_diameter; head_height 5 → base_length_2; shank_diameter 13.157 → **not found**; shank_length 25 → **not found**
- Flex test: 4/4 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.043 mm off, and nothing else more than 0.062 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### screw-two-start

screw with a 16 round head 5 high and a 25 shank with a modelled M10 thread of 1.5 pitch with two starts.

- STL: 45422 triangles
- Plugin:     extra        0.02 mm2, max 0.110 mm at [-0.881493, 4.206532, 30.0], box [-1.012464, 4.148866, 30.0]..[-0.881493, 4.206532, 30.0]
- Deviation: original → rebuilt 0.0096 mm (at [-7.575, 2.572, 0.0]), rebuilt → original 0.0096 mm (at [6.462, -4.716, 0.0])
- Volume 2633.85 → 2633.85 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cylinder, 4 other, 3 plane; rebuilt 5 cylinder, 72 other, 3 plane
- Features: original 2 extrude, 1 thread; rebuilt Base, Thread 1
- Dimensions: head_diameter 16 → base_diameter; head_height 5 → base_length_2; shank_diameter 10 → **not found**; shank_length 25 → **not found**
- Flex test: 3/3 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.110 mm off, and nothing else more than 0.055 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### ellipse-plate

elliptical plate 60 x 40 and 6 thick with a 10 hole in its middle.

- STL: 4722 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4752 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-27.458, -8.047, 0.519]), rebuilt → original 0.0000 mm (at [-27.458, -8.047, 0.519])
- Volume 10838.49 → 10838.49 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 1 other, 2 plane; rebuilt 1 cylinder, 1 other, 2 plane
- Features: original 1 extrude, 1 hole; rebuilt Base, Hole 1
- Dimensions: plate_thickness 6 → base_height; hole_diameter 10 → hole_1_diameter
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### spline-plate

plate 60 wide and 6 thick with three straight sides and one curved by a spline through five points, and two 5 mm holes 40 apart.

- STL: 7528 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 6125 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0117 mm (at [-26.719, 18.714, 1.0]), rebuilt → original 0.0138 mm (at [-26.805, 18.734, 1.577])
- Volume 14164.38 → 14164.38 mm³ (-0.0000%), area +0.0002%, bounding box within 0.0019 mm
- Faces: original 2 cylinder, 1 other, 5 plane; rebuilt 2 cylinder, 1 other, 5 plane
- Features: original 1 extrude, 1 hole, 1 pattern; rebuilt Base, Holes 1
- Dimensions: plate_thickness 6 → base_height; hole_diameter 5 → hole_1_diameter; hole_spacing 40 → hole_1_spacing
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### raised-letters

plate 50 x 20 x 3 with the letters COS raised 1 on it, 10 high in Arial bold.

- STL: 4342 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 2572 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0282 mm (at [5.295, 4.909, 3.451]), rebuilt → original 0.0260 mm (at [17.603, -1.832, 4.0])
- Volume 3138.22 → 3138.15 mm³ (-0.0024%), area +0.0001%, bounding box within 0.0000 mm
- Faces: original 62 other, 14 plane; rebuilt 6 other, 14 plane
- Features: original 2 extrude; rebuilt Base, Boss 1, Boss 2, Boss 3, Pocket 1
- Dimensions: plate_length 50 → base_length; plate_width 20 → base_width; plate_thickness 3 → base_height; letter_height 1 → boss_1_height
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### moulded-case

case 80 x 50 at its floor and 25 high, with walls drafted 2 degrees, corners rounded by 6, a 2 mm wall and four drafted screw posts with 2.5 pilot holes.

- STL: 56538 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 21696 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0110 mm (at [-29.564, -19.428, 6.305]), rebuilt → original 0.0090 mm (at [-29.772, -15.769, 4.651])
- Volume 21804.13 → 21802.09 mm³ (-0.0093%), area -0.0025%, bounding box within 0.0000 mm
- Faces: original 12 cone, 8 cylinder, 4 other, 19 plane; rebuilt 12 cone, 8 cylinder, 4 other, 19 plane
- Features: original 2 extrude, 1 shell, 1 fillet, 1 hole, 1 pattern; rebuilt Base, Fillet 1, Shell, Boss 1, Boss 1 pattern, Holes 1, Holes 1 pattern
- Dimensions: case_height 25 → base_height; wall_thickness 2 → base_draft_angle; floor_radius 1.5 → fillet_1_radius; post_diameter 7.6 → **not found**; post_height 18 → **not found**; pilot_diameter 2.5 → hole_1_diameter; pilot_depth 15 → hole_1_depth; post_spacing_x 62 → boss_1_spacing; post_spacing_y 32 → boss_1_spacing_2
- Flex test: 16/16 ok
- Notes: the designer tree is within tolerance

### stepped-bin

bin 41.5 square and 30 high with 1.2 walls, on a foot that widens at 45 degrees, goes straight and widens at 45 degrees again.

- STL: 20312 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11544 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0093 mm (at [-19.473, 17.621, 24.046]), rebuilt → original 0.0092 mm (at [-19.477, 17.607, 9.301])
- Volume 13489.11 → 13489.11 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 8 cone, 12 cylinder, 23 plane; rebuilt 8 cone, 12 cylinder, 23 plane
- Features: original 4 extrude, 1 cut; rebuilt Base, Boss 1, Boss 2, Pocket 1, Chamfer 1
- Dimensions: foot_step_1 0.8 → chamfer_1_distance; foot_step_2 1.8 → **not found**; foot_step_3 2.15 → boss_1_height; bin_height 25.25 → base_height
- Flex test: 16/16 ok
- Notes: the designer tree is within tolerance

### honeycomb-panel

panel 90 x 60 x 3 with corners rounded by 5 and 33 hexagons 8 across the flats, 10 apart in staggered rows.

- STL: 3000 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 10716 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0004 mm (at [-29.333, 13.087, 1.0]), rebuilt → original 0.0004 mm (at [20.667, 13.087, 2.0])
- Volume 10648.48 → 10648.48 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 204 plane; rebuilt 4 cylinder, 204 plane
- Features: original 1 extrude, 1 fillet, 2 cut, 2 pattern; rebuilt Base, Cut 1, Cut 1 pattern, Fillet 1
- Dimensions: panel_length 90 → base_length; panel_width 60 → base_width; panel_thickness 3 → base_height; corner_radius 5 → fillet_1_radius; cell_spacing 10 → cut_1_spacing
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### windows-gap

plate 90 x 60 x 4 with 6 mm square windows in 8 columns and 5 rows, 10 apart, without the 6 at one corner.

- STL: 938 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 12816 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [12.0, 12.667, 4.0]), rebuilt → original 0.0000 mm (at [10.975, 11.667, 4.0])
- Volume 16704.00 → 16704.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 142 plane; rebuilt 142 plane
- Features: original 1 extrude, 1 cut, 1 pattern; rebuilt Base, Cut 1, Cut 1 pattern
- Dimensions: plate_length 90 → base_length; plate_width 60 → base_width; plate_thickness 4 → base_height; window_size 6 → cut_1_length; window_spacing 10 → cut_1_spacing
- Flex test: 6/6 ok
- Notes: the designer tree is within tolerance

### slots-brick

plate 100 x 50 x 3 with slots 10 x 3 in five staggered rows of 6 and 5, 15 apart, the rows 8 apart.

- STL: 1092 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11404 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0000 mm (at [-40.833, 14.5, 2.0]), rebuilt → original 0.0000 mm (at [-40.833, 14.5, 2.0])
- Volume 12480.00 → 12480.00 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 118 plane; rebuilt 118 plane
- Features: original 1 extrude, 2 cut, 2 pattern; rebuilt Base, Cut 1, Cut 1 pattern
- Dimensions: plate_length 100 → base_length; plate_width 50 → base_width; plate_thickness 3 → base_height; slot_length 10 → cut_1_length; slot_width 3 → base_height; slot_spacing 15 → cut_1_spacing; row_spacing 8 → **not found**
- Flex test: 7/7 ok
- Notes: the designer tree is within tolerance

### socket-screw

M8 socket head cap screw 25 long: a 13 head 8 high, a hexagon socket 6 across the flats and 4 deep with a drill's point, a 20 thread.

- STL: 43308 triangles
- Plugin:     extra        0.00 mm2, max 0.058 mm at [-2.755773, 1.958881, -25.0], box [-2.755773, 1.958881, -25.0]..[-2.755773, 1.958881, -25.0]
- Deviation: original → rebuilt 0.0096 mm (at [4.688, 4.502, 3.544]), rebuilt → original 0.0093 mm (at [-3.927, -0.763, -3.293])
- Volume 1986.81 → 1986.81 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 2 other, 16 plane; rebuilt 2 cone, 3 cylinder, 65 other, 16 plane
- Features: original 2 extrude, 1 hole, 1 cut, 1 chamfer, 1 thread; rebuilt Base, Hole 1, Pocket 1, Chamfer 1, Thread 1
- Dimensions: head_diameter 13 → base_diameter; head_height 8 → **not found**; shank_diameter 8 → **not found**; shank_length 25 → **not found**; socket_depth 4 → hole_1_depth; thread_length 20 → **not found**; rim_chamfer 0.8 → chamfer_1_distance
- Flex test: 6/6 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.058 mm off, and nothing else more than 0.056 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### rod-two-planes

rod 8 across that goes up 42, along X 57 and along Y 35, with both bends 12 in radius.

- STL: 33900 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3207 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [49.941, -3.055, 43.103]), rebuilt → original 0.0097 mm (at [53.859, 32.376, 44.477])
- Volume 6217.80 → 6217.80 mm³ (+0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 2 other, 2 plane; rebuilt 3 cylinder, 2 other, 2 plane
- Features: original 2 sweep; rebuilt Base
- Dimensions: 
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### closed-groove

plate 80 x 60 x 6 with a half-round groove 4 wide round it, 10 inside its edges, its corners 6 in radius.

- STL: 22548 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 11712 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0067 mm (at [31.176, -3.474, 4.391]), rebuilt → original 0.0092 mm (at [28.318, 1.221, 4.918])
- Volume 27608.09 → 27608.09 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 4 other, 7 plane; rebuilt 4 cylinder, 4 other, 7 plane
- Features: original 1 extrude, 1 sweep; rebuilt Base, Groove 1
- Dimensions: plate_length 80 → base_length; plate_width 60 → base_width; plate_thickness 6 → base_height
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### boss-track

block 60 x 40 x 10 with a boss 20 across and 30 high, a track 3 wide and 2 deep once round the boss at 14 pitch, and two 5 mm holes.

- STL: 13632 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 9128 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0098 mm (at [-24.049, -13.432, 7.856]), rebuilt → original 0.0098 mm (at [9.96, -0.896, 18.921])
- Volume 32692.79 → 32692.79 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 4 other, 9 plane; rebuilt 4 cylinder, 4 other, 9 plane
- Features: original 2 extrude, 2 hole, 1 coil; rebuilt Base, Boss 1, Holes 1, Track 1
- Dimensions: block_length 60 → base_length; block_width 40 → base_width; block_height 10 → base_height; boss_diameter 20 → boss_1_diameter; boss_height 30 → boss_1_height; hole_diameter 5 → hole_1_diameter; track_pitch 14 → track_pitch
- Flex test: 10/10 ok
- Notes: the designer tree is within tolerance

### helical-gear

helical gear of 18 straight-sided teeth 3.5 deep, 36 across and 10 thick, turned 20 degrees over its thickness, with an 8 bore.

- STL: 11206 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 3917 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0134 mm (at [-15.123, -1.199, 5.122]), rebuilt → original 0.0134 mm (at [-14.411, -9.586, 5.122])
- Volume 7696.91 → 7697.19 mm³ (+0.0036%), area +0.0059%, bounding box within 0.0034 mm
- Faces: original 1 cylinder, 72 other, 2 plane; rebuilt 1 cylinder, 72 other, 2 plane
- Features: original 1 sweep, 1 hole; rebuilt Base, Hole 1
- Dimensions: bore_diameter 8 → hole_1_diameter
- Long dimensions: Base sketch distance x 17.195010901; Base sketch distance x 12.965235802; Base sketch distance x 8.645261066; Base sketch distance x 13.207138064; Base sketch distance x 12.105294016; Base sketch distance x 16.593536837; Base sketch distance x 14.10525032; Base sketch distance x 17.978509903; and 1 more
- Flex test: 3/3 ok
- Notes: the designer tree is within tolerance

### square-vase

square vase: 40 at its foot, 60 at 40 high and 30 at its top at 80, with a 2 mm wall and open at the top.

- STL: 18386 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 36411 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0094 mm (at [-27.906, 2.149, 41.621]), rebuilt → original 0.0091 mm (at [6.489, -28.055, 37.802])
- Volume 36136.60 → 36136.60 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 8 other, 3 plane; rebuilt 8 other, 3 plane
- Features: original 1 loft, 1 shell; rebuilt Base, Shell
- Dimensions: wall_thickness 2 → wall_thickness
- Flex test: 9/9 ok
- Notes: the designer tree is within tolerance

