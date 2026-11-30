# STL Rebuild: a SolidCraft plugin that turns an STL into an editable feature tree

Status: plan, 2026-11-30. Nothing is built yet.
Target: SolidCraft 0.51.x (probed with 0.51.2, commit 23e6bdd8).

The plugin reads an STL and rebuilds it as ordinary SolidCraft features: sketches on faces,
extrudes, revolves, holes, patterns, fillets and chamfers. The tree is editable exactly as if a
person had modelled it. It then checks the rebuild against the STL and reports what is still off.

---

## 1. Decisions made

| Topic | Decision |
|---|---|
| Input | STLs exported from CAD first (clean, exact facets). Scans later. |
| Part types in v1 | Prismatic / 2.5D, turned / revolved, multi-direction machined. Not freeform. |
| AI | Hybrid. The plugin does all the geometry and works without AI. An agent can review, choose between candidates, name parameters and fix leftovers. |
| Where | Own plugin, outside the SolidCraft repo (like the Shared Interfaces plugin). Only existing commands. |
| Match tolerance | Set by the user per run (a field with a default). The report always shows the measured deviation. |
| Design intent | Snapped + constrained: round values, equal/symmetric/concentric constraints, holes as Hole features, repeats as patterns, main sizes as named parameters. A snap is kept only if the result stays within tolerance. |
| Leftovers | Build every feature it can. Keep the STL as a hidden reference mesh body. Report each region still off: where, how big, how far. |
| Tests | Parts generated in SolidCraft (exact known answer), plus the user's own STLs. |
| Fillets / chamfers | Separate Fillet and Chamfer features, not arcs in the sketches. |
| Sketch placement | On model faces, as a person would draw them. |
| Run time | User-set budget. Plugin compute is capped at 10 min per job (see 3.3); longer runs continue in a second job. |
| Agents | Both: Claude Code over the SolidCraft MCP server, and the in-app Assistant panel. |

---

## 2. What was found

### 2.1 What SolidCraft already has

| Tool | What it does | Verdict |
|---|---|---|
| `file.insert_mesh` | Inserts STL/3MF/OBJ/PLY/glTF as a mesh body in its own component; `units` for unitless files | Use as the input and the hidden reference |
| `mesh.convert` | Rebuilds a closed mesh as one "Convert Mesh" feature. Exact planes and cylinders only for certified straight extrusions with planar shoulders; anything else becomes a faceted solid | **Not the route.** On a plain plate + boss + holes test part it fell back to 15,621 flat facets (11.6 s). It also produces one feature, not a tree |
| `sketch.fit_curves_to_section`, `mesh.section_stack` | Cut the mesh with a plane and fit lines, arcs and circles into a sketch | **Core building block.** On the test part every curve came back within 0.0001 mm (R6 corners, Ø6 holes, Ø12 bore, Ø24 boss), 2 sections in 0.12 s |
| `sketch.auto_constrain` (and `_from_datum`) | Infers horizontal/vertical/tangent/coincident, then dimensions to 0 degrees of freedom | Works (dof 0 on both test sketches), but values are raw (`67.999986 mm`), four separate R6 dimensions, no symmetry, no patterns. The plugin adds the intent layer |
| `inspect.compare` | Two bodies: volume difference, two-sided deviation, regions that differ | Correct deviation (0.019 mm = the STL's chord error) but **248 s** against a faceted body, and both region booleans failed. Too slow for a loop; fine for an optional final check between two exact bodies |
| `inspect.classify_points` | Inside / outside / on (with face and normal) for up to 256 points per call, exact geometry; allowed in read entries | Use to tell "material missing" from "extra material" in residual regions |
| `model.mesh` | A body's tessellation: at most 8,192 vertices / 16,384 triangles, chord tolerance settable | Use to sample the rebuilt body for deviation. A full-size reply is close to the 1 MiB host-result limit |
| `inspect.parameter_variants` | Rebuilds up to 12 parameter sets in copies, reports rebuild regressions; keeps nothing | Use to prove the tree is really editable (flex test) |
| `edit.checkpoint` / `edit.restore_checkpoint` | Exact go-back points | Use for try-and-roll-back of candidate features |
| `solid.extrude/revolve/hole/fillet/chamfer/mirror`, `solid.pattern.rectangular/circular`, `parameters.add/change`, `browser.visibility` | The feature vocabulary | All present |
| Kernel `mesh_reconstruction/parts.rs` | Already splits a mesh at planar shoulders into certified straight extrusions with fitted line/arc loops, then throws that structure away and outputs one solid | Possible later upstream PR: expose it as a recipe (out of scope for v1, see 9) |

### 2.2 What a plugin can and cannot do (SolidCraft plugin runtime)

- A **command plugin** calls any command its manifest lists, with the same schemas as MCP. One run
  is one undo step. A failed run rolls back.
- `"job": true` entries: up to **10 minutes of the plugin's own compute**; time SolidCraft spends
  answering host calls (booleans, rebuilds, compares) is not counted. At least 1,048,576 host
  calls. Progress bar and cancel in the operations panel.
- Memory 64 MiB by default, 128 MiB ceiling (raisable in Preferences > Plugins). Fuel ceiling 1e11.
- **No network** (`net` is refused). So no cloud AI and no remote model inside the plugin.
- Files only through approved folder grants (`files.read-file`, or `folders@0.1` for a folder the
  user picks in the dialog). `file.insert_mesh` needs the `file` command group.
- Every entry is automatically a **tool** for the in-app Assistant and for MCP clients, named
  `stl-rebuild.<entry>`, with its input schema as arguments. A `read` entry may not edit.
- An importer plugin is the wrong shape: it writes a design file directly and may only run
  read-only commands (`evaluate@0.2`), so it cannot build with sketch and extrude commands.
  SolidCraft also keeps its own STL reader ahead of any plugin importer.

### 2.3 The user's real STLs (Downloads)

| File | Triangles | Size (mm) | Notes |
|---|---|---|---|
| Extruder Cable Holder MK3 | 832 | 54 × 41.7 × 8 | **Rebuilt as 1 sketch + 1 extrude** (43 faces). Bounding box matches to 0.000001 mm, volume +0.015% |
| HYDRO_5 | 6,906 | 115 × 40 × 115 | Flanged tube on the Y axis: revolve + 6-hole bolt circle + inner bayonet lugs + 1 mm chamfer + R2 fillet. The two halves of one axial section differ (one cuts a lug) |
| 18 DP | 14,294 | 79 × 79 × 33 | |
| 20mm | 28,616 | 114.8 × 75.2 × 33 | |
| perno stond | 8,952 | 13.6 × 30 × 8 | |
| main_box / second_box / third_box | 5,104–7,920 | ~70–100 × 160–180 × 105–120 | |
| roller_1 / roller_2 | 952 | 11.6 × 31 × 10.8 | Probably turned |
| Dyson V7 wall mount | ASCII, 1.1 MB | | ASCII parser test |

All are far inside every limit (`mesh.convert` takes 50,000 triangles; the plugin parses the file itself).

---

## 3. The three questions

### 3.1 Does it need an AI agent?

**Not for the geometry. Optionally for the intent.**

- A CAD-exported STL is exact where it matters: every **vertex lies on the true surface** and
  every facet is a chord. Planes come out exact, and circles fitted through vertices come out
  exact. Section fitting proved this: Ø24.000, R6.000, 0.0001 mm. A deterministic plugin gets
  the shape right and gives the same answer every run, offline.
- What rules cannot always decide is **intent**. Is a stepped part a plate plus a boss, or a block
  with pockets? Is 30 mm a pattern spacing or a distance from an edge? Which sizes deserve names?
  That is where an agent helps: it picks between candidate recipes, renames parameters, and
  models a leftover feature by hand with ordinary commands.
- Learned models (CAD-Recode, cadrille, Point2Cyl and others) predict a program directly. On
  benchmarks they reach roughly 0.9 IoU, which is good but not exact. They need Python and a GPU
  outside SolidCraft, and their output (CadQuery code) would need translating. CadQuery is also
  on the SolidCraft repo's do-not-read list. Not worth it for CAD-export input.
- The recent best results (CADFit, CADFather, CADReasoner, 2026) all share one loop: **propose an
  operation → run it in a real CAD kernel → measure against the mesh → keep, fix or drop it.**
  This plan builds that loop around SolidCraft's kernel, with geometry-based proposals instead of
  a neural net, and leaves room for an agent on top.
- Commercial comparison: Backflip AI builds Fusion/SOLIDWORKS feature trees from scans with a
  trained model. Reviewers found it close, but not exact even on simple parts; it is best on
  3-axis milled and turned parts. Geomagic Design X is human-guided: region segmentation, auto
  sketch on sections, then Live Transfer of the tree.

### 3.2 Does the volume match?

**It should, within a small predictable bias. But volume alone is not proof.**

- Test part: true volume 42,518.41 mm³, STL 42,520.30 mm³ (+0.0045%). Cable holder: rebuild
  2,585.66 vs STL 2,585.27 (+0.015%).
- The bias has a known cause. Facets are chords, so convex curved faces (bosses, outer fillets)
  lose a sliver of material and concave ones (holes) gain one. A correct rebuild therefore does
  **not** match the STL volume exactly. The plugin predicts the bias from each fitted circle's
  radius and facet count, and compares the measured difference with that prediction.
- **Volume cannot see a moved hole**, a mirrored feature or swapped sizes that cancel out. So the
  pass test is:
  1. **two-sided surface deviation** (largest gap, mean, 95th percentile) within the user's
     tolerance, allowing for the STL's own chord error;
  2. volume within the predicted bias;
  3. one closed body, and a face count near the number of segmented STL regions;
  4. the **flex test**: the named parameters change by ±5% and the tree still rebuilds.

### 3.3 Does it need to be iterative?

**Yes, in three nested loops.**

1. **Fit loop, per surface.** Robust fit, refine by least squares, try a snap, and keep the snap
   only if the fit stays within tolerance.
2. **Build-and-check loop, whole part.** Build the base. Measure the residual regions. Add the
   feature that best explains the largest one (join, cut, hole). Wrap each try in
   `edit.checkpoint`. Keep it if deviation drops, roll back if not. Stop when nothing is over
   tolerance, or the budget runs out. Then **prune**: drop any feature whose removal doesn't
   make deviation worse (CADFit's backward pruning).
3. **Editability loop.** Run the flex test. If a parameter change breaks the rebuild (often a
   face-attached sketch losing its face), re-attach that sketch to a sturdier face, or to an
   offset plane as a last resort, and test again.

An optional **agent loop** sits on top: review the report, edit the recipe, build again.

The time budget is a wall-clock field, checked with `clock.now`. Only the plugin's own compute
counts towards the 10-minute job cap, so a 10+ minute wall-clock run is possible. If the cap is
reached, the search state goes into design storage and a **Continue** entry carries on.

---

## 4. Architecture

```
 STL file ──► Parse + weld ──► Segment ──► Directions ──► Decompose ──► Recipe (JSON)
 (or mesh body)                (plane,     (plane       (levels,        │   ▲
                               cylinder,    normals,     revolves,      │   │ agent may edit
                               cone,        cylinder     residual       ▼   │
                               torus)       axes)        features)   Intent: snap, constrain,
                                                                     patterns, holes, params
                                                                            │
          Report ◄── Prune ◄── Residual loop ◄── Check (deviation, ◄── Build with SolidCraft
          (+ hidden                              volume, flex)          commands, checkpoints
           reference mesh)
```

### 4.1 Code layout (Rust)

| Crate | Job | Notes |
|---|---|---|
| `stlr-core` | STL parse (binary + ASCII), weld, BVH, segmentation, primitive fits, directions, mesh slicing for analysis, decomposition, snapping, pattern detection, deviation maths | Pure Rust, no SolidCraft types. Unit-tested natively with `cargo test`. Every algorithm written clean-room from papers (no CGAL, FreeCAD or CadQuery code) |
| `stlr-recipe` | The recipe: an ordered list of features with sketches, snapped values, parameters, picks and a reason per feature | The seam between analysis, agent and builder. Versioned JSON schema |
| `stlr-plugin` | The WASM component: entries, host-command wrappers, progress, cancel, budget, storage, report | Follows `docs/book/src/dev/plugins.md` in the SolidCraft repo |

### 4.2 Entries (each also an agent tool)

| Entry | Effect | Inputs | Does |
|---|---|---|---|
| `rebuild` | edit, job | STL file (folder grant) or a mesh body; units; tolerance; time budget; options | The whole pipeline. Inserts the STL as a hidden reference body, builds the tree, checks it, reports |
| `analyse` | read | STL file or mesh body; tolerance | Segmentation, directions and **ranked candidate recipes** with scores. Changes nothing |
| `build` | edit, job | a recipe (from `analyse`, or edited by an agent); reference body; tolerance | Builds and checks exactly that recipe, with the residual loop off or on |
| `check` | read | reference mesh body; bodies to check; tolerance | Deviation, volume, regions (missing / extra material, by `classify_points`), flex test |
| `continue` | edit, job | none | Resumes a search saved in design storage |
| `help` | read | none | Short usage text for people and agents |

### 4.3 Manifest outline

- `capabilities`: `commands@0.2`, `folders@0.1` (pick the STL's folder in the dialog),
  `storage@0.1` (recipe, report and search state saved in the design), `user-storage@0.1`
  (remember tolerance, budget and units).
- `command_groups`: `file` (for `file.insert_mesh`).
- `commands`: the exact ids used, for example `file.insert_mesh`, `model.mesh`, `model.faces`,
  `model.edges`, `mesh.section_stack`, `sketch.create`, `sketch.edit`,
  `sketch.fit_curves_to_section`, `sketch.inspect`, `sketch.line`, `sketch.arc.*`,
  `sketch.circle.center`, `sketch.auto_constrain_from_datum`, `sketch.dimension`,
  `sketch.constraint.*`, `sketch.solve`, `sketch.finish`, `sketch.delete`, `solid.extrude`,
  `solid.revolve`, `solid.hole`, `solid.fillet`, `solid.chamfer`, `solid.mirror`,
  `solid.pattern.rectangular`, `solid.pattern.circular`, `parameters.add`,
  `parameters.change`, `browser.visibility`, `edit.checkpoint`, `edit.restore_checkpoint`,
  `inspect.measure`, `inspect.classify_points`, `inspect.compare`,
  `inspect.parameter_variants`. (Exact sketch command ids to be confirmed with `list_commands`
  during M0.)
- `limits`: memory 128 MiB and a high fuel budget. This needs the user's approval at install.

---

## 5. The algorithm, stage by stage

### 5.1 Input
- Parse binary and ASCII STL. Hostile input is assumed: bounded counts, no panics, fuzzed.
- `units` field (default mm). Hint "inches?" when the part is under ~5 mm overall or the
  values cluster on 1/16 in.
- Weld vertices (1e-6 × size). Check closed and manifold. If not, report and continue on a best
  effort basis, since a CAD export is normally closed.
- Insert the STL with `file.insert_mesh` as the reference body, then hide it at the end.
- Keep the file's coordinates by default; the origin usually means something (HYDRO_5's axis
  is the Y axis). Option: centre on the origin.

### 5.2 Segmentation (CAD-export version)
- **Planes:** grow regions over triangles with the same normal (< 0.01°) and the same offset.
- **Cylinders:** a strip of facets whose normals all lie on one great circle. The axis is the
  smallest eigenvector of the normals' scatter matrix. The circle is fitted to the **vertices**
  (on the true surface), first algebraically, then by geometric least squares.
- **Cones** (chamfers on turned parts, countersinks, drill points), **tori** (fillets on circular
  edges) and **spheres** use the same vertex-fitting idea.
- Edges between regions are tagged convex or concave (dihedral angle), and whether they are
  tangent. That gives a face graph.
- Anything left over is marked freeform, and is reported, not guessed.

### 5.3 Directions
- Extrusion candidates: normals of large planar regions, clustered, plus cylinder axes.
- Revolve candidates: an axis shared by at least two coaxial cylinders, cones or tori.
- Rank each candidate by the surface area it explains.

### 5.4 Fillets and chamfers first (they become separate features)
- A **fillet** is a cylinder or torus strip, tangent to both neighbours, small next to the part.
- A **chamfer** is a narrow plane or cone strip between two faces.
- Record each one for later, then analyse the part as if the edge were sharp: replace fillet
  arcs in fitted sections by the corner where their neighbouring lines meet.

### 5.5 Decomposition
- **Prismatic (2.5D) along one direction.** The levels are the exact heights of the planar faces
  normal to the direction, taken from segmentation, not by sampling. Between two levels the
  section is constant, so take one section in the middle of each band. Compare neighbouring
  bands: added material is a join from the shoulder face, removed material is a cut. A circle
  present through several bands becomes one Hole feature, not a cut per band. This mirrors what
  the kernel's shoulder decomposition already does internally.
- **Turned (revolve).** Take axial sections at several angles (12 or more, and angles that avoid
  holes and lugs). The material present at every angle is the **base revolve profile**. What
  differs between angles (lugs, slots, flats, cross holes) is a feature of its own. **Radii come
  from cross-sections square to the axis** (circles through vertices). An axial section through
  a facet reads short: HYDRO_5 gave 37.4917 instead of 37.5.
- **Multi-direction.** Build the main direction or revolve first. Then work through the residual
  regions: each gets its direction from its own faces, a section, and a join or cut up to the
  existing faces. Cross holes and angled faces come this way.
- **Holes.** A concave full cylinder is a `solid.hole`, through or blind (a cone at the bottom
  gives the tip angle). A coaxial stack gives a counterbore or countersink. Standard sizes are
  recognised (ISO 273 clearance, tap drills), so an Ø6.6 hole becomes `clearance: "M6"`.
- **Patterns and mirror.** Identical features on a grid become a rectangular pattern; on a circle
  at equal angles, a circular pattern (HYDRO_5's 6 bolt holes). Pairs symmetric about a main
  plane become a mirror.

### 5.6 Intent: snap, constrain, name
- Pick the unit system from how the values cluster (whole mm, or fractions of an inch).
- For each value, try snaps from coarse to fine: whole mm, 0.5, 0.1, 0.05, then standard sizes.
  Keep the coarsest one that keeps the **whole rebuild** within tolerance. Log every snap, so
  the user or agent can review it.
- Drawing a sketch: take the curve structure from SolidCraft's own fit, snap it in the plugin,
  redraw the snapped curves in a fresh sketch, then run `sketch.auto_constrain_from_datum`. The
  dimensions then come out round (`68 mm`, not `67.999986 mm`). Add equal, symmetric and
  concentric constraints where the geometry supports them. Every sketch must end at dof 0.
- Name the main sizes as parameters (`plate_length`, `boss_dia`, `hole_pitch`) and write the
  dimensions as expressions of them. An agent can rename them later.

### 5.7 Build
- Order: base feature, joins, cuts, holes, patterns and mirrors, then fillets, then chamfers.
- Each sketch sits **on the model face** the feature starts from (`plane: {face: [x,y,z]}`),
  picked by a point that follows the face as parameters change.
- Fillet and chamfer edges are picked by edge midpoints.
- Every step runs inside a checkpoint. A step that fails or makes things worse is rolled back
  and logged.

### 5.8 Check
- **Deviation, computed in the plugin**, because `inspect.compare` is too slow for a loop:
  - STL → rebuild: STL vertices and facet centres against the rebuild's tessellation from
    `model.mesh` with a fine chord, through a BVH;
  - rebuild → STL: points sampled on that tessellation against the STL's BVH;
  - the tessellation's own chord error is subtracted from the tolerance budget, and the chord
    is coarsened if `model.mesh` would exceed its vertex limit.
- Regions = connected groups of STL facets over tolerance. `inspect.classify_points` says
  whether each one is missing material or extra material.
- Volume against the predicted chord bias (3.2).
- Flex test with `inspect.parameter_variants` (each named parameter ±5%, 12 sets per call).
- Optional "thorough" check at the end: `inspect.compare` (slow; off by default).

### 5.9 Report
- Saved in the design (storage) and returned to the caller:
  - features built, with the reason for each;
  - snaps applied;
  - parameters created;
  - deviation (max, mean, 95th percentile), volume against the predicted value;
  - regions still off;
  - flex-test result, time used, and whether Continue is possible.
- Later: a docked panel (`ui@0.1`) showing the same report.

---

## 6. The agent layer (hybrid)

- **Tools:** `analyse`, `build`, `check`, `continue`, `rebuild`, plus every ordinary SolidCraft
  command.
- **Workflow** (one skill file for Claude Code over MCP, and the same steps as a prompt for the
  in-app Assistant):
  1. `analyse`, then look at screenshots and sections of the top candidates.
  2. Choose one, adjust the intent in the recipe (names, symmetry, hole or cut, pattern or not).
  3. `build`, then `check`.
  4. Fix leftovers by hand with normal commands.
  5. Run the flex test.
  6. Summarise for the user.
- **Determinism:** the plugin alone always gives the same tree. The agent only changes the
  recipe, which is saved in the design so every run can be audited and repeated.
- Plugin tool calls need the user's go in the in-app Assistant every time (SolidCraft's rule).
  The skill says so up front.

---

## 7. Milestones

| # | Milestone | Exit criteria |
|---|---|---|
| M0 | Skeleton: plugin folder, manifest, build script, install, `help` entry, `plugin check` and `plugin test --require-cases` green | Installs in the user's SolidCraft. Agent sees the tools |
| M1 | One-direction 2.5D: parse, segment, levels, sections, extrude / cut / hole, deviation check, report | Generated 2.5D parts within 0.01 mm of their source. The cable holder rebuilds in one sketch + one extrude, as in the probe |
| M2 | Intent: snapping, constraints, parameters, patterns, mirror, standard holes, fillets and chamfers as features, flex test | Generated parts: same feature types and counts as the source tree (± fillet split), all flex tests pass |
| M3 | Revolve: axis, multi-angle sections, base profile, radii from cross-sections, circular patterns, non-axisymmetric features | HYDRO_5: revolve + chamfer + fillet + 6-hole pattern + lugs, within tolerance |
| M4 | Multi-direction: residual loop, side features, cross holes, angled faces, checkpoints, pruning, time budget, Continue | Generated multi-side brackets within tolerance. A run stopped by its budget resumes and finishes |
| M5 | Agent layer: `analyse` / `build` split, recipe schema, skill file and in-app prompt, agent trial on the corpus | Agent improves intent (names, choices) without loosening any check |
| M6 | Hardening: STL fuzzing, broken / open / non-manifold / huge / inch files, speed, the user's other STLs | No crash on hostile input. Clear report on every failure |

---

## 8. Test plan

- **Generated corpus (known right answer).** A script builds families of parametric parts through
  MCP `batch` or `solidcraft-cli run`:
  - plates with holes, pockets and patterns;
  - stepped blocks;
  - shafts and flanges;
  - multi-side brackets;
  - each with and without fillets and chamfers.

  Each part is exported as STL at standard, fine and finest quality and rebuilt. The rebuild is
  then compared with the **original exact body** using `inspect.compare` (B-rep against B-rep,
  fast and reliable). Feature types and counts are compared with the original tree.
- **User's STLs** (2.3): pass = within the tolerance, the flex test passes, and the report names
  whatever is left.
- **Unit tests** of `stlr-core` natively. **Plugin test cases** in `tests/*.json` through
  `solidcraft-cli plugin test --require-cases`.
- **Planted faults:** off-by-one level, wrong snap, missing pattern member. Each must be caught by
  the deviation check, not only by volume.

---

## 9. Risks, limits and follow-ups

- **Face-attached sketches can break on big edits** (the chosen style). Mitigation: attach to
  base faces where possible, run the flex test, re-attach on failure, fall back to an offset
  plane only as a last resort, and report it.
- **A fillet feature can fail** where an arc in the sketch would work. Fallback: keep that round
  in the sketch and say so in the report.
- **`model.mesh` limits** (8,192 vertices, about 1 MiB reply) cap how finely a large rebuild is
  sampled. Adaptive chord for now. Possible upstream request: a command giving distances from
  points to a body, or `inspect.compare` accepting a mesh body directly.
- **10-minute plugin compute cap per job:** budget checks plus the Continue entry.
- **Possible upstream bugs from the probe (to check, then report if confirmed):**
  - `mesh.convert` fell back to facets on a plain plate + boss + holes, a part its docs say it
    handles (straight extrusions with planar shoulders);
  - `inspect.compare` against that faceted body took 248 s and both booleans failed.
- **Later upstream PR (optional):** expose the kernel's shoulder decomposition
  (`mesh_reconstruction/parts.rs`) as a recipe, so plugins get certified extrusion parts directly.
- **Licences:** all algorithms clean-room from published papers (efficient RANSAC, region
  growing). No CGAL (GPL), no CadQuery or FreeCAD code, no data from commercial CAD (Backflip,
  Fusion, Onshape datasets).
- **Scans and freeform** are out of scope for v1. The segmentation would need RANSAC and noise
  handling; freeform would need lofts or surfaces.
- Memory note: the Shared Interfaces plugin source was expected at
  `C:\dev-ai\shared-interfaces-plugin` but isn't there now. M0 starts from the plugin guide in
  the SolidCraft repo instead, unless that folder turns up.

---

## 10. Sources

- Backflip AI: [Autodesk Fusion add-in](https://www.autodesk.com/products/fusion-360/blog/backflip-add-in-autodesk-fusion/),
  [engineering.com review](https://www.engineering.com/backflips-back-is-the-mesh-to-cad-ai-real-this-time/),
  [DEVELOP3D](https://develop3d.com/cad/backflip-introduces-mesh-to-cad/)
- Fusion mesh conversion and face groups:
  [Autodesk blog](https://www.autodesk.com/products/fusion-360/blog/generate-face-groups-fusion/),
  [help](https://help.autodesk.com/cloudhelp/ENU/Fusion-Mesh/files/MESH-CONVERT-TO-SOLID.htm)
- Geomagic Design X (regions, auto sketch, Live Transfer):
  [GoEngineer](https://www.goengineer.com/blog/geomagic-design-x-features-and-tutorials),
  [CATI on regions](https://www.cati.com/?p=126341)
- CAD-Recode (point cloud → CadQuery, ICCV 2025): [project](https://cad-recode.github.io), [arXiv 2412.14042](https://arxiv.org/abs/2412.14042v2)
- cadrille (multimodal, RL, ICLR 2026): [arXiv 2505.22914](https://arxiv.org/abs/2505.22914)
- CADFit (mesh → CAD program by hybrid optimisation, ICML 2026): [project](https://ghadinehme.github.io/cadfit.github.io/), [arXiv 2605.01171](https://arxiv.org/pdf/2605.01171)
- CADFather (agentic mesh → CAD with tool use): [arXiv 2610.09127](https://arxiv.org/pdf/2610.09127)
- CADReasoner (iterative program editing for scans): [arXiv 2603.29847](https://arxiv.org/html/2603.29847v1)
- StepCAD (LLM policy + geometry-guided search): [arXiv 2610.03799](https://arxiv.org/pdf/2610.03799)
- Fusion 360 Gallery reconstruction environment: [arXiv 2010.02392](https://ar5iv.labs.arxiv.org/html/2010.02392)
- Point2Cyl / ExtrudeNet / SECAD-Net / Point2Primitive:
  [Point2Cyl](https://arxiv.org/pdf/2112.09329), [ExtrudeNet](https://arxiv.org/pdf/2209.15632),
  [SECAD-Net](https://ar5iv.labs.arxiv.org/html/2303.10613), [Point2Primitive](https://arxiv.org/html/2505.02043v3)
- Efficient RANSAC shape detection (paper by Schnabel et al.; the CGAL docs describe it, but CGAL's code is GPL and not to be used):
  [CGAL shape detection docs](https://doc.cgal.org/5.6/Shape_detection/Shape_detection_2efficient_RANSAC_with_parameters_8cpp-example.html)

---

## 11. Progress log

### 2026-11-30: M0 done, M1 first version

Built against SolidCraft **0.52.0** (clean portable install in `C:\dev-ai\solidcraft-0.52.0`,
checksums verified; its WIT is identical to `main` at 586d05136f). `./build.sh` runs the core
tests, clippy, the wasm build, `plugin check` and `plugin test --require-cases`;
`./build.sh --zip` writes `dist/stl-rebuild-0.1.0.zip`. `python -I tools/rebuild.py FILE.stl…`
installs the zip into a scratch plugins folder and runs `rebuild` with the CLI.

What works (`rebuild`, job entry): parts extruded along one direction, any direction. One sketch
(SolidCraft's fitted section at the slab's middle) and one symmetric extrude per slab between cap
levels, joined into one body. The STL is kept as a hidden reference mesh body `<name> (STL)`.
Check: volume, STL→rebuilt distance to the rebuilt body's **exact** planes and cylinders
(`model.faces`), rebuilt→STL distance with the STL's own facet sag allowed.

| File | Result |
|---|---|
| Fixtures plate-holes, plate-boss, plate-boss turned 35°, block-pocket, side-profile | within 0.05 mm; same face counts as the source designs; STL→rebuilt ≤ 0.0001 mm |
| tapered (3° draft) | refused: not 2.5D (42% fit) |
| Extruder Cable Holder MK3 | within tolerance, 1 sketch + 1 extrude, volume +0.015% (STL faceting) |
| HYDRO_5, 18 DP, 20mm, Dyson mount, perno stond, second_box | refused for now (turned / multi-direction: M3, M4) |

Planted faults, each caught: a slab 0.2 mm too thick (0.1 mm both ways, outside tolerance); a
missing boss (15 mm, −11.6% volume).

Decisions made while building (no user input needed):

- **STL input.** Install-time read grant `stl` (also lets `file.insert_mesh` read the file with
  `grant:stl/…`). SolidCraft's `files.read-file` refuses files over 1 MiB and fails the run, so an
  optional **STL folder** field (`format: directory`, `x-solidcraft-grant: read`, capability
  `folders@0.1`, own world `stl-rebuild` = `command-plugin` + `folders`) reads bigger files in
  1 MiB parts. It must be the install folder or inside it, because the reference insert still
  goes through the install grant. Plugin tests cover the small-file path only (the test harness
  can't fill a folder field).
- **Direction test per smooth patch, not per triangle.** SolidCraft's exporter staggers vertices
  up cylinder walls, so single facets lean up to ~5°. A patch counts as wall when the
  area-weighted mean of n·d is under 2e-3 (the leans cancel) and the mean of (n·d)² under 1e-2;
  a real 3° draft fails.
- **Fewest slabs wins** among directions that fit 100% (a box is extruded through its thickness).
- **Slivers kept.** Zero-area triangles with three distinct corners stay (some exporters close
  T-junctions with them); only triangles with a repeated corner are dropped. This fixed the
  Dyson mount reading as open.
- **Sketches sit at the slab middle for now** (fitted sections need a plane through material).
  M2 redraws the snapped curves on model faces, as decided.
- `inspect.classify_points` can't prove exactness: float32 STL noise puts 43% of true-surface
  vertices outside the modelling tolerance. The exact-surface distance replaces it.

Upstream follow-ups to propose (need the user's OK before filing):

- `files.read-file` has no offset and a 1 MiB cap that fails the run; a ranged read like
  `folders.read` would remove the second folder field.
- The two from section 9 (`mesh.convert` fallback, slow `inspect.compare`) still stand.

Next: M2 (snap values, constraints, named parameters, holes as Hole features, patterns,
fillets and chamfers as features, sketches on faces, flex test).

### 2026-11-30 (later): M2 for 2.5D parts

`rebuild` now builds the tree a designer would draw (version 0.2.0), and every decision taken
on the way is in [DECISIONS.md](DECISIONS.md). Pipeline: fit each slab's section → chain →
refit arcs to STL vertices → take out corner fillets → snap → runs of equal outlines become
extrudes (largest first, others sketched on the faces they stand on) → openings become Holes
(counterbored, patterned), pockets, or windows → fillets → named parameters → check → flex test
(`inspect.parameter_variants`, each parameter +10%). Misses the tolerance → checkpoint restore
and the M1 slab build.

| Fixture | Tree | STL→rebuilt |
|---|---|---|
| plate-holes | Base, Hole + 2×2 pattern, Fillet ×4 | 0.0000 mm, volume = source |
| plate-boss (and turned 35°) | Base, boss extrude on its face, through Hole | 0.0000 / 0.0000 |
| block-pocket | Base, Pocket | 0.0000 |
| pocket-round | Base, Pocket, Fillet ×4 (R4), 3 holes in one Hole feature | 0.0000 |
| flange | Base, boss, bore Hole, Hole + 6× circular pattern | 0.0000 |
| counterbore | Base, counterbored Hole + pattern | 0.0000 |
| two-sided | Base, boss up, boss down | 0.0000 |
| inch-block | Base, Hole + pattern (6.35, 50.8, 12.7 kept exact) | 0.0000 |
| Extruder Cable Holder MK3 | 1 extrude + 1 fillet | 0.0000 |

All flex tests pass. Planted fault (every height +0.3 mm) → caught, fell back to slabs, within
tolerance.

### 2026-11-30 (later): M3, turned parts (version 0.3.0)

Spool fixture: revolve + R3 fillet + 6× Ø6 pattern, exact. HYDRO_5: revolve, R2 fillet, 6× Ø6.6
bolt circle, 3 bayonet lugs (partial revolve + pattern); volume −0.0000%. Its check still says
0.12 mm "outside tolerance" on the fillet at a lug angle, but probing the rebuilt body there with
`inspect.classify_points` puts its surface within 0.03 mm of the STL vertex: a check artifact
near tori (SolidCraft gives no torus parameters), to fix next. Still refused: 18 DP, 20mm, Dyson
mount, perno stond, second_box (multi-direction, edge fillets, embossed text: M4).

### 2026-11-30 (evening): M3 finished, M4 (versions 0.4.0, 0.5.0)

- M3: HYDRO_5 within tolerance (revolve, R2 fillet, 6× bolt circle, 3 lugs as partial revolve +
  pattern, volume −0.0000%); bayonet fixture exact.
- M4 part 1: rounded and chamfered cap edges for 2.5D parts (rounded-plate: base, hole pattern,
  R5 corners, R2 and R1 rounds; double-chamfer: base + 5 mm chamfer, exact).
- M4 part 2: parts made from several sides (cross-block and bracket fixtures exact).
- Your STLs: cable holder and HYDRO_5 within tolerance; 18 DP (21 features), Dyson mount (12
  extrudes) and perno stond build and are reported outside tolerance; 20mm and second_box end in
  a SolidCraft kernel boolean refusal.
- 22 plugin tests, 41 core unit tests + fixture tests. Decisions 30–47 in DECISIONS.md.

- 2026-12-01, near-coincident joins (decisions 50–53): fixed a sign error in the solver for a
  line tangent to two opposite-turning arcs, so far more section outlines snap. Each slab is also
  snapped onto the values of the slabs below it. The check now merges coplanar faces and
  measures each STL vertex once. Result: second_box now builds (outside tolerance), 18 DP still
  builds, 20mm still ends in the kernel refusal.
  Experiments that make 20mm build but break the other two are on branch `wip/near-coincident`.
  The root cause there is SolidCraft's auto-constrain moving drawn points, differently in each
  sketch.

### 2026-12-01: M5 and M6 (versions 0.6.0, 0.7.0)

- M5: `analyse` lists candidates (route, direction, share explained, the plugin's choice) each
  with a recipe; a new `build` entry builds exactly a recipe; `rebuild` and `build` reply with the
  recipe that repeats the run and save it in the design. Recipes hold choices and names only,
  never geometry or tolerance (decisions 56–62). Agent guidance: the `help` entry, a Claude Code
  skill (`agent/skills/stl-rebuild/`) and a prompt for the in-app Assistant. Trial on 5 parts:
  every name applied and the check identical; a worse choice is reported outside tolerance.
- M6: deterministic fuzz tests (80,000 cases, no panic), 14 hostile-file plugin tests (each a
  stated error, never a trap), clear refusals for degenerate, too big or too small parts and
  over 500,000 triangles; analysis cached per mesh and flat-array edge lookups, so 500,000
  triangles analyse in 3 s and rebuild in 8 s (decisions 63–67).
- 41 plugin tests, 44 core unit tests, 4 fuzz tests, 7 fixture tests, 3 plugin unit tests.

- 2026-12-01, version 0.8.0 (decisions 68–73): "Rebuild open STL", a Model ribbon button that
  rebuilds an STL already open in SolidCraft (File › Open or File › Insert › Mesh…, which browse
  anywhere). Up to 16,384 triangles (SolidCraft's cap on a plugin reading a mesh); finer meshes
  go through "Rebuild STL file". Same results as the file route on every STL of the user's.
