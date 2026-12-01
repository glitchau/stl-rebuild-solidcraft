# Golden parts: rebuilt against the original

Ten parts drawn in SolidCraft with named design dimensions (`golden/parts.py`), exported as STL at
SolidCraft's standard quality, rebuilt by the plugin's file route at 0.05 mm, and compared with
the original solid. Deviation is measured both ways on fine exports (chord 0.002 mm), with
stlr-core's own nearest-point search, apart from the plugin's check. **Match** means within
0.05 mm everywhere and the volume within 0.1%. Made by `python -I golden/run.py`.

| Part | Golden | Plugin's verdict | Max deviation | Volume | Faces same | Features (original → rebuilt) | Dimensions recovered | Time |
|---|---|---|---|---|---|---|---|---|
| mount-plate | **match** | within tolerance | 0.0019 mm | +0.0000% | yes | 1 extrude, 1 fillet, 2 hole, 1 pattern → 1 extrude, 1 fillet, 2 hole, 1 rectangular pattern | 4/7 | 3.0 s |
| l-bracket | **match** | within tolerance | 0.0019 mm | +0.0000% | yes | 1 extrude, 1 fillet, 4 hole → 1 extrude, 2 hole, 2 rectangular pattern | 3/7 | 3.2 s |
| flanged-bushing | **match** | within tolerance | 0.0020 mm | -0.0000% | yes | 1 revolve, 1 chamfer, 1 hole, 1 pattern → 1 revolve, 1 hole, 1 circular pattern | 1/7 | 2.7 s |
| v-pulley | **match** | within tolerance | 0.0020 mm | -0.0000% | yes | 1 revolve → 1 revolve | 0/6 | 2.1 s |
| stepped-shaft | **match** | within tolerance | 0.0021 mm | -0.0008% | yes | 1 revolve, 2 chamfer, 1 fillet → 1 revolve | 0/8 | 2.1 s |
| pillow-block | **match** | within tolerance | 0.0020 mm | +0.0000% | yes | 1 extrude, 3 hole → 1 extrude, 2 hole, 1 rectangular pattern | 4/8 | 3.2 s |
| clamp-block | **match** | within tolerance | 0.0020 mm | -0.0000% | yes | 2 extrude, 2 hole, 1 chamfer → 1 extrude, 2 outline trim, 1 counterbored hole | 4/9 | 4.0 s |
| hex-standoff | **match** | within tolerance | 0.0019 mm | -0.0000% | yes | 1 extrude, 1 hole, 2 chamfer → 1 extrude, 1 hole, 1 edge chamfer | 3/4 | 1.7 s |
| slotted-link | **match** | within tolerance | 0.0019 mm | +0.0000% | yes | 2 extrude, 2 hole → 1 extrude, 1 hole, 1 rectangular pattern | 4/6 | 2.1 s |
| enclosure-lid | differs | outside tolerance | 1.0042 mm | -0.0762% | no | 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole → 3 extrude, 1 hole, 1 rectangular pattern, 4 outline trim | 3/7 | 8.6 s |

## Each part

### mount-plate

plate with rounded corners, 2x2 bolt-hole pattern and a centre bore.

- STL: 10232 triangles
- Plugin: mount-plate: within tolerance; features: 1 extrude, 1 fillet, 2 hole, 1 rectangular pattern; volume -0.0124%; stl->rebuilt 0.0000 mm, rebuilt->stl 0.0178 mm; flex 6/6 ok; 2.8 s
- Deviation: original → rebuilt 0.0019 mm (at [34.54, 26.596, 2.417]), rebuilt → original 0.0017 mm (at [35.059, 25.292, 2.447])
- Volume 29363.59 → 29363.59 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 9 cylinder, 6 plane; rebuilt 9 cylinder, 6 plane
- Features: original 1 extrude, 1 fillet, 2 hole, 1 pattern; rebuilt Base, Fillet 1, Hole1, RectangularPattern1, Hole2
- Dimensions: plate_length 90 → **not found**; plate_width 60 → **not found**; plate_thickness 6 → base_height; corner_radius 6 → base_height; bolt_hole_diameter 5.5 → hole_1_diameter; bolt_inset 8 → **not found**; bore_diameter 22 → hole_2_diameter
- Flex test: 6/6 ok

### l-bracket

L bracket with an inside bend fillet and two holes in each leg.

- STL: 11910 triangles
- Plugin: l-bracket: within tolerance; sides: 1 extrude, 2 hole, 2 rectangular pattern; volume -0.0166%; stl->rebuilt 0.0000 mm, rebuilt->stl 0.0150 mm; flex 5/5 ok; 3.0 s
- Deviation: original → rebuilt 0.0019 mm (at [1.628, 6.315, 6.035]), rebuilt → original 0.0017 mm (at [1.292, 6.318, 6.032])
- Volume 17567.93 → 17567.93 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 5 cylinder, 8 plane; rebuilt 5 cylinder, 8 plane
- Features: original 1 extrude, 1 fillet, 4 hole; rebuilt Base, Hole1, RectangularPattern1, Hole2, RectangularPattern2
- Dimensions: bracket_width 40 → base_height; base_length 50 → **not found**; upright_height 45 → **not found**; bracket_thickness 5 → **not found**; bend_radius 4 → **not found**; base_hole_diameter 6.5 → hole_1_diameter; upright_hole_diameter 5.5 → hole_1_diameter_2
- Flex test: 5/5 ok
- Notes: built from the X side first / 2 feature(s) from the Z side / 2 feature(s) from the Y side

### flanged-bushing

turned bushing with a flange, chamfered bore and four flange holes.

- STL: 22462 triangles
- Plugin: flanged-bushing: within tolerance; turned: 1 revolve, 1 hole, 1 circular pattern; volume +0.0134%; stl->rebuilt 0.0000 mm, rebuilt->stl 0.0124 mm; flex 1/1 ok; 2.5 s
- Deviation: original → rebuilt 0.0020 mm (at [-2.532, 5.034, 6.526]), rebuilt → original 0.0019 mm (at [10.823, 0.361, 19.154])
- Volume 12460.87 → 12460.87 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cone, 7 cylinder, 3 plane; rebuilt 1 cone, 7 cylinder, 3 plane
- Features: original 1 revolve, 1 chamfer, 1 hole, 1 pattern; rebuilt Revolve, Hole1, CircularPattern1
- Dimensions: flange_diameter 44 → **not found**; flange_thickness 5 → **not found**; body_diameter 24 → **not found**; body_length 20 → **not found**; bore_diameter 14 → **not found**; flange_hole_diameter 4.5 → hole_1_diameter; bore_chamfer 1 → **not found**
- Flex test: 1/1 ok

### v-pulley

turned V pulley with a 40 degree groove, a hub on one side and a bore.

- STL: 18274 triangles
- Plugin: v-pulley: within tolerance; turned: 1 revolve; volume +0.0336%; stl->rebuilt 0.0000 mm, rebuilt->stl 0.0134 mm; 1.9 s
- Deviation: original → rebuilt 0.0020 mm (at [22.35, 0.0, 11.201]), rebuilt → original 0.0020 mm (at [11.201, 14.0, 22.35])
- Volume 21219.29 → 21219.29 mm³ (-0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 2 cone, 5 cylinder, 3 plane; rebuilt 2 cone, 5 cylinder, 3 plane
- Features: original 1 revolve; rebuilt Revolve
- Dimensions: pulley_diameter 50 → **not found**; rim_width 14 → **not found**; hub_diameter 20 → **not found**; hub_length 8 → **not found**; bore_diameter 8 → **not found**; groove_depth 8 → **not found**

### stepped-shaft

turned shaft with three diameters, chamfered ends and a shoulder fillet.

- STL: 19190 triangles
- Plugin: stepped-shaft: within tolerance; turned: 1 revolve; volume +0.1392%; stl->rebuilt 0.0005 mm, rebuilt->stl 0.0184 mm; 1.9 s
- Deviation: original → rebuilt 0.0021 mm (at [0.178, 31.5, -7.998]), rebuilt → original 0.0021 mm (at [8.44, 30.392, -0.906])
- Volume 20271.80 → 20271.64 mm³ (-0.0008%), area +0.0004%, bounding box within 0.0000 mm
- Faces: original 2 cone, 3 cylinder, 1 other, 4 plane; rebuilt 2 cone, 3 cylinder, 1 other, 4 plane
- Features: original 1 revolve, 2 chamfer, 1 fillet; rebuilt Revolve
- Dimensions: d1 20 → **not found**; l1 30 → **not found**; d2 16 → **not found**; l2 40 → **not found**; d3 12 → **not found**; l3 25 → **not found**; end_chamfer 1 → **not found**; shoulder_radius 1.5 → **not found**

### pillow-block

base with two bolt holes and a round-topped tower with a horizontal bore.

- STL: 14146 triangles
- Plugin: pillow-block: within tolerance; sides: 1 extrude, 2 hole, 1 rectangular pattern; volume -0.0006%; stl->rebuilt 0.0000 mm, rebuilt->stl 0.0182 mm; flex 4/4 ok; 3.0 s
- Deviation: original → rebuilt 0.0020 mm (at [-7.755, 8.783, 26.034]), rebuilt → original 0.0020 mm (at [35.24, 14.702, 1.138])
- Volume 51541.38 → 51541.38 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 9 plane; rebuilt 4 cylinder, 9 plane
- Features: original 1 extrude, 3 hole; rebuilt Base, Hole1, Hole2, RectangularPattern1
- Dimensions: base_length 80 → **not found**; base_depth 30 → base_height; base_height 10 → **not found**; tower_width 36 → **not found**; bore_height 28 → **not found**; bore_diameter 16 → hole_1_diameter; bolt_hole_diameter 8.5 → hole_1_diameter_2; bolt_spacing 62 → hole_1_spacing_1
- Flex test: 4/4 ok
- Notes: built from the Y side first / 2 feature(s) from the Z side

### clamp-block

block with a shaft bore, a slot that splits it and a counterbored clamp screw across the slot.

- STL: 22252 triangles
- Plugin: clamp-block: within tolerance; sides: 1 extrude, 2 outline trim, 1 counterbored hole; volume -0.0169%; stl->rebuilt 0.0000 mm, rebuilt->stl 0.0128 mm; flex 4/4 ok; 3.9 s
- Deviation: original → rebuilt 0.0019 mm (at [29.054, 0.488, 24.423]), rebuilt → original 0.0020 mm (at [43.694, 17.038, 33.846])
- Volume 54303.10 → 54303.10 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 4 cylinder, 14 plane; rebuilt 4 cylinder, 14 plane
- Features: original 2 extrude, 2 hole, 1 chamfer; rebuilt Base, X trim 1, X trim 2, Hole1
- Dimensions: block_length 50 → **not found**; block_depth 30 → base_height; block_height 40 → **not found**; bore_diameter 12 → **not found**; slot_width 2 → **not found**; screw_diameter 5.5 → hole_1_diameter; counterbore_diameter 10 → hole_1_cb_diameter; counterbore_depth 5 → hole_1_cb_depth; edge_chamfer 1 → **not found**
- Flex test: 4/4 ok
- Notes: built from the Y side first / 2 outline trim(s) from the X side / 1 feature(s) from the X side

### hex-standoff

hexagonal standoff, 10 mm across flats, with a through hole and chamfered ends.

- STL: 12790 triangles
- Plugin: hex-standoff: within tolerance; features: 1 extrude, 1 hole, 1 edge chamfer; volume -0.0282%; stl->rebuilt 0.0000 mm, rebuilt->stl 0.0043 mm; flex 3/3 ok; 1.6 s
- Deviation: original → rebuilt 0.0019 mm (at [0.09, 2.098, 18.081]), rebuilt → original 0.0019 mm (at [0.966, 1.865, 9.781])
- Volume 1453.47 → 1453.47 mm³ (-0.0000%), area -0.0000%, bounding box within 0.0000 mm
- Faces: original 1 cylinder, 10 plane; rebuilt 1 cylinder, 10 plane
- Features: original 1 extrude, 1 hole, 2 chamfer; rebuilt Base, Hole1, Chamfer 1
- Dimensions: across_flats 10 → **not found**; standoff_length 20 → base_height; hole_diameter 4.2 → hole_1_diameter; end_chamfer 0.5 → chamfer_1_distance
- Flex test: 3/3 ok

### slotted-link

rounded-end link bar with a hole at each end and an adjustment slot.

- STL: 6462 triangles
- Plugin: slotted-link: within tolerance; features: 1 extrude, 1 hole, 1 rectangular pattern; volume +0.0022%; stl->rebuilt 0.0000 mm, rebuilt->stl 0.0190 mm; flex 3/3 ok; 1.9 s
- Deviation: original → rebuilt 0.0018 mm (at [23.017, -2.251, 5.836]), rebuilt → original 0.0019 mm (at [22.286, 1.278, 0.629])
- Volume 9632.12 → 9632.12 mm³ (+0.0000%), area +0.0000%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 6 plane; rebuilt 6 cylinder, 6 plane
- Features: original 2 extrude, 2 hole; rebuilt Base, Hole1, RectangularPattern1
- Dimensions: link_centres 80 → hole_1_spacing_1; link_width 20 → **not found**; link_thickness 6 → base_height; end_hole_diameter 8 → hole_1_diameter; slot_width 6 → base_height; slot_length 30 → **not found**
- Flex test: 3/3 ok

### enclosure-lid

shelled lid, 2 mm walls, filleted top edges, two screw bosses inside.

- STL: 19102 triangles
- Plugin: enclosure-lid: outside tolerance; sides: 3 extrude, 1 hole, 1 rectangular pattern, 4 outline trim; volume -0.0477%; stl->rebuilt 0.6928 mm, rebuilt->stl 1.0078 mm; flex 6/6 ok; 8.4 s
- Deviation: original → rebuilt 0.7016 mm (at [3.575, 1.052, 14.28]), rebuilt → original 1.0042 mm (at [2.844, 0.35, 15.0])
- Volume 15316.22 → 15304.55 mm³ (-0.0762%), area +0.3291%, bounding box within 0.0000 mm
- Faces: original 6 cylinder, 15 plane; rebuilt 9 cylinder, 26 plane
- Features: original 1 extrude, 1 fillet, 1 shell, 2 extrude_boss, 2 hole; rebuilt Base, Extrude 2, Extrude 3, Hole1, RectangularPattern1, X trim 1, X trim 2, X trim 3, X trim 4
- Dimensions: lid_length 80 → **not found**; lid_width 50 → **not found**; lid_height 15 → **not found**; wall_thickness 2 → base_height; top_radius 3 → extrude_2_height; boss_diameter 7 → **not found**; boss_hole_diameter 2.5 → hole_1_diameter
- Flex test: 6/6 ok
- Notes: built from the Z side first / 4 outline trim(s) from the X side

