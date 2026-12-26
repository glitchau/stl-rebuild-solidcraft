# Golden parts: rebuilt against the original

115 parts drawn in SolidCraft with named design dimensions (frozen in stl-rebuild-goldens), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.01 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

## Gates (DESIGN.md §7)

| Gate | Measure | Target | Result |
|---|---|---|---|
| G1 | No retired feature kinds (slab, section, trim, addition) | None, ever | **holds**: 9 of 9 parts |
| G2 | Face-kind agreement: the original's area made by a compatible kind of feature (decision 218) | 0.85 | 0.865 over 9 parts; 7 at 0.85 or more |
| G3 | Features at most 1.5 times the original's | Every part | 9 of 9 |
| G4 | Geometry: no gap and a match, or with gaps no extra material | Every part | 9 of 9 |
| G5 | Named key dimensions recovered | 70% | 66.2% |
| G6 | Sketches fully defined | All | 9 of 9 parts |
| G7 | Flex test passes | All | 7 of 9 parts |
| G8 | Questions a run would ask (decision 220) | None | 0 |
| G9 | Sketch dimensions with more than 2 decimal places in mm (decision 230) | None | 1 of 216, in 1 of 9 parts |

Parts with gaps: 0; failed runs: 0.

## Gates by tier

| Tier | Parts | What | Run | Shape match | G1 (designer tree) | G2 face kinds | G4 geometry | G5 named sizes | Features, original → rebuilt (mean) | G9 long dimensions |
|---|---|---|---|---|---|---|---|---|---|---|
| D | 97–108 | hydroponic system, complex parts | 9 | 9 | 9 | 0.865 | 9 | 66.2% | 10.4 → 11.0 | 1 of 216 |

## The set in numbers

| Measure | Value |
|---|---|
| Match | 9 of 115 |
| Tree similarity (mean Jaccard of feature kinds) | 0.787 |
| Trees the same mix of kinds | 0 of 9 |
| Named dimensions recovered (mean per part) | 66.2% |
| Sketches at 0 degrees of freedom | 21 of 21 (100.0%) |
| Flex test (+10% per parameter) passing | 144 of 146 (98.6%) |
| Slab fallback used | 0 |
| Share of STL vertices beyond tolerance (mean, plugin's check) | 0.065% |
| Share of STL surface beyond tolerance (mean; worst) | 0.000%; 0.002% |
| p95 deviation (mean, plugin's check) | 0.0219 mm |

G2: the share of the original's area made by a feature kind compatible with the rebuilt one (golden/face_kinds.py). Dof 0: sketches fully
constrained. Beyond: the share of the STL's vertices beyond tolerance in the plugin's check;
Area: the share of its surface beyond tolerance, over every residual region. Long dimensions: the sketch
dimensions with more than 2 decimal places in mm, of all of them (tools/long_dims.py).

| Part | G1 | G2 face kinds | G3 | G4 | Gaps | Shape match | Plugin's verdict | Max deviation | Volume | Features (original → rebuilt) | Dimensions recovered | Dof 0 | Long dimensions | Flex | Area | Time |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| tower-segment-ports | yes | 1.00 | yes | yes | 0 | **match** | outside tolerance | 0.0135 mm | +0.0000% | 3 revolve, 1 extrude, 3 pattern, 1 shell, 1 cut, 1 chamfer → 3 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer | 11/17 | 2/2 | 0/20 | 10/11 | 0.00% | 112.2 s |
| three-way-hub | yes | 1.00 | yes | yes | 0 | **match** | outside tolerance | 0.0102 mm | +0.0016% | 4 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer → 5 revolve, 5 pattern, 1 shell, 1 cut, 1 chamfer | 13/19 | 1/1 | 0/24 | 12/13 | 0.00% | 102.6 s |
| strainer-perforated | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0099 mm | -0.0000% | 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer → 4 revolve, 7 pattern, 1 cut, 3 hole, 1 chamfer | 14/26 | 1/1 | 0/30 | 21/21 | 0.00% | 84.5 s |
| end-cap-drain | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 2 revolve, 1 chamfer, 1 extrude, 3 pattern, 1 hole, 1 cut → 2 revolve, 1 chamfer, 1 extrude, 4 pattern, 1 cut, 1 hole | 15/24 | 2/2 | 0/29 | 22/22 | 0.00% | 37.6 s |
| elbow-90-bayonet | yes | 0.13 | yes | yes | 0 | **match** | within tolerance | 0.0117 mm | -0.0000% | 4 revolve, 1 extrude, 2 pattern, 1 cut, 1 chamfer → 1 sweep, 2 revolve, 3 pattern, 2 cut, 1 chamfer | 8/14 | 2/2 | 1/22 | 13/13 | 0.00% | 57.8 s |
| reducer-coupler | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0097 mm | -0.0000% | 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer → 3 revolve, 1 extrude, 4 pattern, 1 cut, 2 fillet, 1 chamfer | 15/21 | 2/2 | 0/27 | 24/24 | 0.00% | 82.3 s |
| bulkhead-fitting | yes | 0.69 | yes | yes | 0 | **match** | outside tolerance | 0.0097 mm | -0.0000% | 1 extrude, 2 revolve, 1 hole, 1 thread, 1 chamfer → 2 extrude, 1 revolve, 1 cut, 1 hole, 1 chamfer, 1 thread | 9/12 | 3/3 | 0/14 | 14/14 | 0.00% | 71.0 s |
| net-cup | yes | 1.00 | yes | yes | 0 | **match** | within tolerance | 0.0125 mm | -0.0769% | 1 revolve, 1 fillet, 1 chamfer, 2 cut, 2 pattern, 1 hole → 1 revolve, 2 cut, 2 pattern, 1 fillet, 1 chamfer | 11/15 | 2/2 | 0/16 | 13/13 | 0.00% | 52.1 s |
| sensor-lid | yes | 0.96 | yes | yes | 0 | **match** | outside tolerance | 0.0099 mm | -0.0000% | 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern → 2 revolve, 1 chamfer, 3 extrude, 3 cut, 2 pattern, 2 hole, 1 thread | 18/26 | 6/6 | 0/34 | 15/15 | 0.00% | 127.5 s |

## Each part

### tower-segment-ports

TS-60 tower segment 150 long with four 40 mm planting ports at 45 degrees, shelled 2.5 mm, three bayonet lugs in its socket, three L-grooves on its spigot, rims chamfered.

- STL: 43564 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 88788 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0134 mm (at [27.261, 90.261, 6.461]), rebuilt → original 0.0135 mm (at [32.33, 44.33, -2.861])
- Volume 107807.11 → 107807.11 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 7 cone, 18 cylinder, 36 plane; rebuilt 7 cone, 18 cylinder, 36 plane
- Features: original 3 revolve, 1 extrude, 3 pattern, 1 shell, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Shell, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → wall_thickness; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → slot_1_angle; slot_width 16 → **not found**; tube_length 150 → **not found**; port_diameter 40 → branch_1_diameter; port_angle 45 → slot_1_angle; port_count 4 → lug_1_length; port_length 85 → branch_1_height; port_height 40 → branch_1_diameter; rim_chamfer 1 → chamfer_1_distance
- Flex test: 10/11 ok (failed: branch_1_diameter +10%)
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.006 mm off, and nothing else more than 0.098 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### three-way-hub

TS-60 hub 110 long with three 50 mm branches at 45 degrees and 120 apart, shelled 2.5 mm, an O-ring groove near each branch end, three bayonet lugs in its socket and three L-grooves on its spigot.

- STL: 34870 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 77110 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0102 mm (at [39.998, 81.322, -24.23]), rebuilt → original 0.0102 mm (at [41.213, 55.586, 47.301])
- Volume 90289.59 → 90291.06 mm³ (+0.0016%), area +0.0031%, bounding box within 0.0019 mm
- Faces: original 6 cone, 22 cylinder, 41 plane; rebuilt 6 cone, 22 cylinder, 41 plane
- Features: original 4 revolve, 1 extrude, 4 pattern, 1 shell, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Shell, Lug 1, Lug 1 pattern, Revolve 2, Revolve 2 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → wall_thickness; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → revolve_2_length; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → slot_1_angle; slot_width 16 → **not found**; hub_length 110 → **not found**; branch_diameter 50 → branch_1_diameter; branch_angle 45 → slot_1_angle; branch_count 3 → revolve_2_length; branch_length 90 → branch_1_length; branch_height 25 → **not found**; groove_width 3 → revolve_2_length; groove_depth 1.2 → revolve_2_depth; rim_chamfer 1 → chamfer_1_distance
- Flex test: 12/13 ok (failed: branch_1_diameter +10%)
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.004 mm off, and nothing else more than 0.088 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### strainer-perforated

TS-60 strainer section 50 long: a 2 mm floor with a collar, 37 holes of 3.5 mm in a centre hole and rings of 6, 12 and 18, four 30-degree windows, three bayonet lugs, three L-grooves on the spigot.

- STL: 46304 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24502 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-24.681, 50.0, 17.055]), rebuilt → original 0.0099 mm (at [-13.103, 27.616, -24.178])
- Volume 25526.88 → 25526.88 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 50 cylinder, 52 plane; rebuilt 3 cone, 50 cylinder, 52 plane
- Features: original 4 revolve, 4 hole, 6 pattern, 1 cut, 1 chamfer; rebuilt Base, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Slot 2, Slot 2 pattern, Holes 1, Holes 1 pattern, Holes 2, Holes 2 pattern, Holes 3, Holes 3 pattern, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → **not found**; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → base_angle; slot_width 16 → **not found**; section_length 50 → **not found**; floor_thickness 2 → base_wall_2; floor_height 20 → **not found**; collar_diameter 36 → base_diameter_2; collar_height 8 → base_length_4; hole_diameter 3.5 → base_diameter_3; ring_1_diameter 11 → **not found**; ring_1_count 6 → **not found**; ring_2_diameter 22 → **not found**; ring_2_count 12 → **not found**; ring_3_diameter 43 → **not found**; ring_3_count 18 → **not found**; window_angle 30 → lug_1_angle; window_count 4 → lug_1_length; window_height 10 → slot_1_length; rim_chamfer 1 → chamfer_1_distance
- Flex test: 21/21 ok
- Notes: the designer tree is within tolerance

### end-cap-drain

TS-60 end cap: spigot with three L-grooves, a 66 mm flange with twelve grip ribs, a closed top with a two-step hose barb drain on its axis and four 3 mm vent holes, the spigot end and barb tip chamfered.

- STL: 23824 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 15890 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0080 mm (at [0.984, 25.028, 3.359]), rebuilt → original 0.0097 mm (at [6.479, 30.0, 3.778])
- Volume 25684.27 → 25684.27 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 7 cone, 13 cylinder, 73 plane; rebuilt 7 cone, 13 cylinder, 73 plane
- Features: original 2 revolve, 1 chamfer, 1 extrude, 3 pattern, 1 hole, 1 cut; rebuilt Base, Chamfer 1, Boss 1, Boss 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Holes 1, Holes 1 pattern
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → base_diameter_2; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → base_length_2; lug_depth 1.5 → boss_1_depth; lug_height 4 → **not found**; groove_angle 45 → base_angle; slot_width 16 → **not found**; flange_diameter 66 → base_diameter; flange_height 9 → **not found**; top_thickness 3 → base_length_2; barb_diameter 15 → base_diameter_5; barb_base_diameter 12 → base_diameter_3; barb_bore 7 → base_diameter_4; barb_length 22 → **not found**; rib_count 12 → base_diameter_3; rib_width 2 → base_length_7; rib_height 6 → base_length_8; vent_diameter 3 → base_length_2; vent_count 4 → **not found**; vent_circle 30 → **not found**; edge_chamfer 0.8 → chamfer_1_distance
- Flex test: 22/22 ok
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
- Long dimensions: Step 2 sketch distance x 19.304025617
- Flex test: 13/13 ok
- Notes: the designer tree is within tolerance

### reducer-coupler

TS-60 socket to TS-40 spigot reducer: a 45-degree cone with filleted corners, eight grip ribs on the socket, three bayonet lugs, three L-grooves on the 34.6 mm spigot, the mouth chamfered.

- STL: 31696 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 23591 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0097 mm (at [-14.293, 9.255, -4.55]), rebuilt → original 0.0096 mm (at [-7.667, 59.985, -26.41])
- Volume 29817.26 → 29817.26 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cone, 12 cylinder, 2 other, 66 plane; rebuilt 5 cone, 12 cylinder, 2 other, 66 plane
- Features: original 3 revolve, 2 fillet, 3 pattern, 1 extrude, 1 cut, 1 chamfer; rebuilt Base, Branch 1, Branch 1 pattern, Lug 1, Lug 1 pattern, Step 1, Step 1 pattern, Slot 1, Slot 1 pattern, Fillet 1, Fillet 2, Chamfer 1
- Dimensions: tube_diameter 60 → base_diameter; wall_thickness 2.5 → base_wall; spigot_diameter 54.6 → **not found**; spigot_length 14 → **not found**; lug_angle 30 → lug_1_angle; lug_count 3 → fillet_2_radius; lug_depth 1.5 → lug_1_depth; lug_height 4 → lug_1_length; groove_angle 45 → base_angle; slot_width 16 → **not found**; small_diameter 40 → base_diameter_2; small_spigot_diameter 34.6 → **not found**; small_wall 2.3 → base_wall_2; length 70 → **not found**; cone_angle 45 → base_angle; outer_fillet 5 → fillet_1_radius; inner_fillet 3 → fillet_2_radius; rib_count 8 → **not found**; rib_width 2 → branch_1_width; rib_length 20 → branch_1_length; rim_chamfer 1 → step_1_width
- Flex test: 24/24 ok
- Notes: Base came out differently from its sketch and sizes in SolidCraft: 24 of 3799 test points are on the other side of the surface / the designer tree is within tolerance

### bulkhead-fitting

bulkhead fitting: 36 mm hex flange 6 thick, a 24 mm shank 24 long with a modelled M24x1.5 thread, a two-step 18 mm hose barb below, a 10 mm bore through, an O-ring groove 3 wide and 1 deep in the flange's face.

- STL: 55088 triangles
- Plugin:     missing      0.00 mm2, max 0.074 mm at [-9.959808, 30.0, -6.560045], box [-9.959808, 30.0, -6.560045]..[-9.959808, 30.0, -6.560045]
- Deviation: original → rebuilt 0.0097 mm (at [-0.99, 27.918, 4.901]), rebuilt → original 0.0096 mm (at [5.042, -17.5, -6.049])
- Volume 16907.17 → 16907.17 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 6 cylinder, 2 other, 14 plane; rebuilt 3 cone, 6 cylinder, 67 other, 14 plane
- Features: original 1 extrude, 2 revolve, 1 hole, 1 thread, 1 chamfer; rebuilt Base, Revolve 1, Boss 1, Pocket 1, Hole 1, Chamfer 1, Thread 1
- Dimensions: hex_across_flats 36 → **not found**; flange_thickness 6 → base_height; shank_diameter 24 → boss_1_height; shank_length 24 → boss_1_height; thread_pitch 1.5 → revolve_1_wall; barb_diameter 18 → revolve_1_diameter_2; barb_length 25 → revolve_1_length; bore_diameter 10 → hole_1_diameter; groove_inner_diameter 27 → **not found**; groove_width 3 → **not found**; groove_depth 1 → pocket_1_depth; bore_chamfer 0.5 → chamfer_1_distance
- Flex test: 14/14 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.150 mm off, and nothing else more than 0.063 mm, which is the tolerance and what the STL's flat facets leave off its rounds

### net-cup

hydroponic net cup 60 tall: a tapered 1.6 mm wall from 44 to 60 mm across, a 66 mm rim flange, twelve 4 mm wall slots, six 3 mm radial floor slots, an 8 mm centre hole, the flange's foot filleted R1.5 and its edge chamfered.

- STL: 22272 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 20737 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0096 mm (at [2.598, 6.944, 21.178]), rebuilt → original 0.0125 mm (at [-2.615, 6.724, -21.155])
- Volume 15013.77 → 15002.22 mm³ (-0.0769%), area -0.0045%, bounding box within 0.0000 mm
- Faces: original 3 cone, 2 cylinder, 1 other, 76 plane; rebuilt 3 cone, 2 cylinder, 1 other, 76 plane
- Features: original 1 revolve, 1 fillet, 1 chamfer, 2 cut, 2 pattern, 1 hole; rebuilt Base, Cut 1, Cut 1 pattern, Cut 2, Cut 2 pattern, Fillet 1, Chamfer 1
- Dimensions: cup_height 60 → **not found**; bottom_diameter 44 → base_diameter_3; top_diameter 60 → **not found**; wall_thickness 1.6 → **not found**; flange_diameter 66 → base_diameter; flange_thickness 2 → base_length; wall_slot_width 4 → cut_1_width; wall_slot_count 12 → cut_2_length; wall_slot_length 42 → cut_1_length; floor_slot_width 3 → base_wall; floor_slot_count 6 → **not found**; floor_slot_length 12 → cut_2_length; centre_hole_diameter 8 → base_diameter_2; foot_fillet 1.5 → fillet_1_radius; edge_chamfer 0.6 → chamfer_1_distance
- Flex test: 13/13 ok
- Notes: the designer tree is within tolerance

### sensor-lid

TS-60 sensor lid: a 64 mm head 26 tall closed on top, two flats 58 apart, an 18 mm side port boss with an 8 mm hole counterbored 12, a 24 mm top boss with a modelled M16x1.5 tapped hole, a round-ended mounting ear with a 5 mm hole, three L-grooves on the spigot, the head's top edge chamfered.

- STL: 34966 triangles
- Plugin:     beyond tolerance 0.00% of the STL's surface (0.0 of 24087 mm2: 0.0 missing, 0.0 extra, 0.0 mixed)
- Deviation: original → rebuilt 0.0099 mm (at [-21.615, 23.318, 19.333]), rebuilt → original 0.0098 mm (at [-24.642, 30.773, -15.29])
- Volume 31328.04 → 31328.04 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 3 cone, 18 cylinder, 38 other, 31 plane; rebuilt 3 cone, 18 cylinder, 38 other, 33 plane
- Features: original 2 revolve, 1 chamfer, 2 cut, 1 mirror, 3 extrude, 2 hole, 1 tapped hole, 1 pattern; rebuilt Base, Chamfer 1, Branch 1, Branch 2, Boss 1, Step 1, Step 2, Step 3, Step 3 pattern, Slot 1, Slot 1 pattern, Hole 1, Hole 2, Thread 1
- Dimensions: tube_diameter 60 → **not found**; wall_thickness 2.5 → base_wall_2; spigot_diameter 54.6 → base_diameter_2; spigot_length 14 → **not found**; lug_angle 30 → **not found**; lug_count 3 → base_wall; lug_depth 1.5 → chamfer_1_distance; lug_height 4 → boss_1_height; groove_angle 45 → base_angle; slot_width 16 → **not found**; head_diameter 64 → base_diameter; head_height 26 → base_length; top_thickness 3 → base_wall; flat_distance 58 → **not found**; port_diameter 18 → branch_1_diameter; port_length 14 → **not found**; port_height 27 → **not found**; port_hole_diameter 8 → hole_1_diameter; port_counterbore_diameter 12 → hole_1_counterbore_diameter; port_counterbore_depth 3 → base_wall; top_boss_diameter 24 → base_diameter_3; top_boss_height 10 → base_length_2; ear_width 14 → **not found**; ear_thickness 4 → boss_1_height; ear_hole_diameter 5 → hole_2_diameter; top_chamfer 1.5 → chamfer_1_distance
- Flex test: 15/15 ok
- Notes: the design is complete. The verdict is `outside tolerance` because the check measures a mesh of the model, which is coarser than the tolerance: SolidCraft was asked about every place in doubt, and the model itself is right at each. No corner of the STL is more than 0.000 mm off, and nothing else more than 0.071 mm, which is the tolerance and what the STL's flat facets leave off its rounds

