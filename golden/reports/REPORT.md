# Golden parts: rebuilt against the original

114 parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.01 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

## Gates (DESIGN.md §7)

| Gate | Measure | Target | Result |
|---|---|---|---|
| G1 | No retired feature kinds (slab, section, trim, addition) | None, ever | **holds**: 7 of 7 parts |
| G2 | Face-kind agreement: the original's area made by a compatible kind of feature (decision 218) | 0.85 | 0.870 over 7 parts; 6 at 0.85 or more |
| G3 | Features at most 1.5 times the original's | Every part | 7 of 7 |
| G4 | Geometry: no gap and a match, or with gaps no extra material | Every part | 7 of 7 |
| G5 | Named key dimensions recovered | 70% | 59.5% |
| G6 | Sketches fully defined | All | 7 of 7 parts |
| G7 | Flex test passes | All | 2 of 7 parts |
| G8 | Questions a run would ask (decision 220) | None | 0 |
| G9 | Sketch dimensions with more than 2 decimal places in mm (decision 230) | None | 15 of 200, in 5 of 7 parts |

Parts with gaps: 0; failed runs: 0.

## Gates by tier

| Tier | Parts | What | Run | Shape match | G1 (designer tree) | G2 face kinds | G4 geometry | G5 named sizes | Features, original → rebuilt (mean) | G9 long dimensions |
|---|---|---|---|---|---|---|---|---|---|---|
| A | 1–60 | small parts | 1 | 1 | 1 | 1.000 | 1 | 50.0% | 2.0 → 2.0 | 0 of 10 |
| D | 97–108 | hydroponic system, complex parts | 6 | 6 | 6 | 0.849 | 6 | 61.1% | 11.0 → 11.5 | 15 of 190 |

## The set in numbers

| Measure | Value |
|---|---|
| Match | 7 of 114 |
| Tree similarity (mean Jaccard of feature kinds) | 0.766 |
| Trees the same mix of kinds | 2 of 7 |
| Named dimensions recovered (mean per part) | 59.5% |
| Sketches at 0 degrees of freedom | 19 of 19 (100.0%) |
| Flex test (+10% per parameter) passing | 115 of 124 (92.7%) |
| Slab fallback used | 0 |
| Share of STL vertices beyond tolerance (mean, plugin's check) | 1.786% |
| Share of STL surface beyond tolerance (mean; worst) | 0.001%; 0.004% |
| p95 deviation (mean, plugin's check) | 0.0285 mm |

G2: the share of the original's area made by a feature kind compatible with the rebuilt one (golden/face_kinds.py). Dof 0: sketches fully
constrained. Beyond: the share of the STL's vertices beyond tolerance in the plugin's check;
Area: the share of its surface beyond tolerance, over every residual region. Long dimensions: the sketch
dimensions with more than 2 decimal places in mm, of all of them (tools/long_dims.py).

| Part | G1 | G2 face kinds | G3 | G4 | Gaps | Shape match | Plugin's verdict | Max deviation | Volume | Features (original → rebuilt) | Dimensions recovered | Dof 0 | Long dimensions | Flex | Area | Time |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| keyed-pulley | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0043 mm | +0.0000% | 1 revolve, 1 cut → 1 revolve, 1 cut | 3/6 | 1/1 | 0/10 | 4/4 | 0.00% | 5.9 s |
| funnel-spoked | yes | 1.00 | yes | yes | 0 | **match** | outside tolerance | 0.0100 mm | +0.0008% | 3 revolve, 1 extrude, 3 pattern, 1 chamfer → 3 revolve, 3 pattern, 1 extrude, 1 chamfer | 12/23 | 1/1 | 0/26 | 11/11 | 0.00% | 60.3 s |
| strainer-perforated | yes | 1.00 | yes | yes | 0 | **match** | outside tolerance | 0.0099 mm | -0.0000% | 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer → 3 revolve, 7 pattern, 2 cut, 3 hole, 1 chamfer | 14/26 | 2/2 | 3/36 | 21/23 | 0.00% | 160.1 s |
| end-cap-drain | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 2 revolve, 1 chamfer, 1 extrude, 3 pattern, 1 hole, 1 cut → 1 revolve, 1 chamfer, 1 extrude, 4 pattern, 2 cut, 1 hole | 15/24 | 3/3 | 4/34 | 20/21 | 0.00% | 33.6 s |
| elbow-90-bayonet | yes | 0.13 | yes | yes | 0 | **match** | outside tolerance | 0.0117 mm | -0.0000% | 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer → 1 sweep, 2 revolve, 3 pattern, 2 cut, 1 chamfer | 8/14 | 2/2 | 3/26 | 11/13 | 0.00% | 82.8 s |
| reducer-coupler | yes | 1.00 | yes | yes | 0 | **match** | outside tolerance | 0.0098 mm | +0.0000% | 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer → 2 revolve, 1 extrude, 4 pattern, 2 cut, 2 fillet, 1 chamfer | 15/21 | 3/3 | 2/26 | 20/22 | 0.00% | 76.0 s |
| sensor-lid | yes | 0.96 | yes | yes | 0 | **match** | outside tolerance | 0.0099 mm | -0.0000% | 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern → 1 revolve, 1 chamfer, 3 extrude, 4 cut, 2 pattern, 2 hole, 1 thread | 18/26 | 7/7 | 3/42 | 28/30 | 0.00% | 180.9 s |

## Each part

### keyed-pulley

turned flat-belt pulley with a hub, a bore and a keyway along the bore.

- STL: 12912 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 4805 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0043 mm (at [-3.502, 15.018, 3.569]), rebuilt → original 0.0036 mm (at [-3.354, 14.772, 3.701])
- Volume 15134.64 → 15134.64 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cylinder, 6 plane; rebuilt 3 cylinder, 6 plane
- Features: original 1 revolve, 1 cut; rebuilt Base, Cut 1
- Dimensions: pulley_diameter 40 → base_diameter; rim_width 12 → **not found**; hub_diameter 18 → base_diameter_2; hub_length 6 → **not found**; bore_diameter 10 → base_diameter_3; key_width 3 → **not found**
- Flex test: 4/4 ok
- Notes: the designer tree is within tolerance

### funnel-spoked

TS-60 socket over a 40-degree funnel cone and a spout, a drip hub held in the spout by four spokes with 45-degree sides, three overflow windows in the socket, three bayonet lugs, the rims chamfered.

- STL: 26022 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 16810 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0100 mm (at [-18.646, 49.052, 20.213]), rebuilt → original 0.0098 mm (at [-25.522, 39.09, -15.769])
- Volume 19599.55 → 19599.71 mm³ (+0.0008%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cone, 9 cylinder, 47 plane; rebuilt 4 cone, 9 cylinder, 47 plane
- Features: original 3 revolve, 1 extrude, 3 pattern, 1 chamfer; rebuilt Base, Lug 1, Lug 1 pattern, Boss 1, Boss 1 pattern, Slot 1, Slot 1 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → **not found**; slot_width 16 → **not found**; socket_length 20 → base_length; cone_angle 40 → base_angle; spout_diameter 29 → base_diameter_2; spout_bore 24 → **not found**; hub_diameter 12 → **not found**; hub_bore 6 → **not found**; spoke_count 4 → lug_1_length; spoke_width 6 → **not found**; spoke_height 2 → **not found**; window_angle 40 → base_angle; window_count 3 → **not found**; window_height 7 → slot_1_length; rim_chamfer 1 → chamfer_1_distance
- Flex test: 11/11 ok
- Notes: the designer tree was kept: 0.13% of the STL's surface off both ways, against the routes' 6.37%

### strainer-perforated

TS-60 strainer section 50 long: a 2 mm floor with a collar, 37 holes of 3.5 mm in a centre hole and rings of 6, 12 and 18, four 30-degree windows, three bayonet lugs, three L-grooves on the spigot.

- STL: 46302 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24502 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-24.681, 50.0, 17.055]), rebuilt → original 0.0099 mm (at [-13.103, 27.616, -24.178])
- Volume 25526.88 → 25526.88 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 50 cylinder, 52 plane; rebuilt 3 cone, 50 cylinder, 52 plane
- Features: original 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer; rebuilt Base, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Step 2, Step 2 pattern, Holes 1, Holes 1 pattern, Holes 2, Holes 2 pattern, Holes 3, Holes 3 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → base_angle; slot_width 16 → **not found**; section_length 50 → **not found**; floor_thickness 2 → base_wall_2; floor_height 20 → **not found**; collar_diameter 36 → base_diameter_2; collar_height 8 → base_length_4; hole_diameter 3.5 → base_diameter_3; ring_1_diameter 11 → **not found**; ring_1_count 6 → **not found**; ring_2_diameter 22 → **not found**; ring_2_count 12 → **not found**; ring_3_diameter 43 → **not found**; ring_3_count 18 → **not found**; window_angle 30 → lug_1_angle; window_count 4 → lug_1_length; window_height 10 → slot_1_length; rim_chamfer 1 → chamfer_1_distance
- Long dimensions: Step 1 sketch length 1.345717198; Step 1 sketch length 1.345718386; Step 2 sketch distance x 19.304025617
- Flex test: 21/23 ok (failed: base_length_7 +10%, step_2_width +10%)
- Notes: the designer tree was kept: 3.1% of the STL's surface off both ways, against the routes' 10.31%

### end-cap-drain

TS-60 end cap: spigot with three L-grooves, a 66 mm flange with twelve grip ribs, a closed top with a two-step hose barb drain on its axis and four 3 mm vent holes, the spigot end and barb tip chamfered.

- STL: 23836 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 15890 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [20.783, 1.592, -17.702]), rebuilt → original 0.0097 mm (at [24.818, 3.05, -11.373])
- Volume 25684.27 → 25684.27 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 7 cone, 13 cylinder, 73 plane; rebuilt 7 cone, 13 cylinder, 73 plane
- Features: original 2 revolve, 1 chamfer, 1 extrude, 3 pattern, 1 hole, 1 cut; rebuilt Base, Chamfer 1, Boss 1, Boss 1 pattern, Step 1, Step 1 pattern, Step 2, Step 2 pattern, Holes 1, Holes 1 pattern
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → base_diameter_2; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → base_length_2; lug_depth 1.5 → boss_1_depth; lug_height 4 → **not found**; groove_angle 45 → base_angle; slot_width 16 → **not found**; flange_diameter 66 → base_diameter; flange_height 9 → **not found**; top_thickness 3 → base_length_2; barb_diameter 15 → base_diameter_5; barb_base_diameter 12 → base_diameter_3; barb_bore 7 → base_diameter_4; barb_length 22 → **not found**; rib_count 12 → base_diameter_3; rib_width 2 → base_length_7; rib_height 6 → base_length_8; vent_diameter 3 → base_length_2; vent_count 4 → **not found**; vent_circle 30 → **not found**; edge_chamfer 0.8 → chamfer_1_distance
- Long dimensions: Step 1 sketch length 1.345717473; Step 1 sketch length 1.345718085; Step 1 sketch distance x 19.82820463; Step 2 sketch distance x 19.304025617
- Flex test: 20/21 ok (failed: step_2_width +10%)
- Notes: the designer tree is within tolerance

### elbow-90-bayonet

TS-60 90-degree elbow, bend radius 60: the bend a partial revolve of the tube's ring, a 35 mm socket on the outlet with three bayonet lugs, a spigot with three L-grooves on the inlet, the socket mouth chamfered.

- STL: 48114 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 53882 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0114 mm (at [51.207, 31.535, 3.628]), rebuilt → original 0.0117 mm (at [38.482, 24.66, 3.477])
- Volume 65202.49 → 65202.49 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 10 cylinder, 2 other, 33 plane; rebuilt 2 cone, 10 cylinder, 2 other, 33 plane
- Features: original 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer; rebuilt Base, Revolve 1, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Step 2, Step 2 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → revolve_1_angle; slot_width 16 → **not found**; bend_radius 60 → base_diameter; bend_angle 90 → **not found**; socket_length 35 → **not found**; rim_chamfer 1 → chamfer_1_distance
- Long dimensions: Step 1 sketch length 1.345718402; Step 1 sketch length 1.345717143; Step 2 sketch distance x 19.304025617
- Flex test: 11/13 ok (failed: revolve_1_angle +10%, step_2_width +10%)
- Notes: the designer tree was kept: 3.55% of the STL's surface off both ways, against the routes' 85.09%

### reducer-coupler

TS-60 socket to TS-40 spigot reducer: a 45-degree cone with filleted corners, eight grip ribs on the socket, three bayonet lugs, three L-grooves on the 34.6 mm spigot, the mouth chamfered.

- STL: 31696 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 23591 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-14.293, 9.255, -4.55]), rebuilt → original 0.0098 mm (at [15.926, 12.926, -6.757])
- Volume 29817.26 → 29817.26 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cone, 12 cylinder, 2 other, 66 plane; rebuilt 5 cone, 12 cylinder, 2 other, 66 plane
- Features: original 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Step 2, Step 2 pattern, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → fillet_2_radius; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → base_angle; slot_width 16 → **not found**; small_diameter 40 → base_diameter_2; small_spigot_diameter 34.6 → **not found**; small_wall 2.3 → base_wall_2; length 70 → **not found**; cone_angle 45 → base_angle; outer_fillet 5 → fillet_1_radius; inner_fillet 3 → fillet_2_radius; rib_count 8 → **not found**; rib_width 2 → branch_1_width; rib_length 20 → branch_1_length; rim_chamfer 1 → step_1_width
- Long dimensions: Step 2 sketch distance x 4.477559927; Step 2 sketch distance x 4.218741358
- Flex test: 20/22 ok (failed: base_diameter +10%, base_length_5 +10%)
- Notes: the designer tree was kept: 1.23% of the STL's surface off both ways, against the routes' 4.89%

### sensor-lid

TS-60 sensor lid: a 64 mm head 26 tall closed on top, two flats 58 apart, an 18 mm side port boss with an 8 mm hole counterbored 12, a 24 mm top boss with a modelled M16x1.5 tapped hole, a round-ended mounting ear with a 5 mm hole, three L-grooves on the spigot, the head's top edge chamfered.

- STL: 34842 triangles
- Plugin:     extra        0.09 mm2, max 0.185 mm at [-1.530643, 37.244549, 7.212792], box [-2.230233, 37.221008, 7.028021]..[-1.530643, 37.244549, 7.212792]
- Deviation: original → rebuilt 0.0099 mm (at [-21.615, 23.318, 19.333]), rebuilt → original 0.0098 mm (at [-24.642, 30.773, -15.29])
- Volume 31328.04 → 31328.04 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 18 cylinder, 38 other, 31 plane; rebuilt 3 cone, 18 cylinder, 38 other, 33 plane
- Features: original 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern; rebuilt Base, Chamfer 1, Branch 1, Branch 2, Boss 1, Step 1, Step 2, Step 3, Step 3 pattern, Step 4, Step 4 pattern, Hole 1, Hole 2, Thread 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → base_wall_2; spigot_diameter 54.6 → base_diameter_2; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → base_wall; lug_depth 1.5 → chamfer_1_distance; lug_height 4 → boss_1_height; groove_angle 45 → base_angle; slot_width 16 → **not found**; head_diameter 64 → base_diameter; head_height 26 → base_length; top_thickness 3 → base_wall; flat_distance 58 → **not found**; port_diameter 18 → branch_1_diameter; port_length 14 → **not found**; port_height 27 → **not found**; port_hole_diameter 8 → hole_1_diameter; port_counterbore_diameter 12 → hole_1_counterbore_diameter; port_counterbore_depth 3 → base_wall; top_boss_diameter 24 → base_diameter_3; top_boss_height 10 → base_length_2; ear_width 14 → **not found**; ear_thickness 4 → boss_1_height; ear_hole_diameter 5 → hole_2_diameter; top_chamfer 1.5 → chamfer_1_distance
- Long dimensions: Step 3 sketch length 1.345717176; Step 3 sketch length 1.345718392; Step 4 sketch distance x 26.369770856
- Flex test: 28/30 ok (failed: base_diameter +10%, step_4_width +10%)
- Notes: the designer tree was kept: 1.25% of the STL's surface off both ways, against the routes' 87.53%

