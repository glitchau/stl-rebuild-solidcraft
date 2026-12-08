# STL Rebuild: design

**This is the plugin's design and plan from 2026-12-08 on.** It replaces the slice-based design (the old PLAN.md and decisions 1–168), which was retired that day (decision 169). Those documents are in git history at the tag `legacy-slice-design`; nothing in them is to be followed. Code comments that cite decisions 1–168 refer to the decision log at that tag.

- Decisions from 169 on: [DECISIONS.md](DECISIONS.md).
- SolidCraft's platform facts and limits: [docs/solidcraft-notes.md](docs/solidcraft-notes.md).
- Progress: [STATUS.md](STATUS.md).

---

## 1. What the plugin is for

STL Rebuild takes an STL of one part, exported from CAD, and makes in SolidCraft the feature tree a person would have drawn to design that part:
- a base extrude or revolve;
- the bosses, ribs, pockets, slots, cuts and holes that shape it;
- its patterns, mirror, shell and draft;
- the fillets and chamfers that finish it.

Sketches sit on sensible planes and faces, and the sizes a designer would change are named parameters. Any single part is in scope; assemblies are not.

The STL is the reference. Each feature the plugin makes reproduces the faces it stands for, within the run's tolerance. A region that can't be recognised as a designer feature is left out and reported, so a person or an AI can finish it.

**The tree is the product; closeness to the STL is a check.** A short, recognisable tree with one reported gap beats an exact match made of slices.

## 2. Rules for every change

1. **No slices in the designer pipeline.** (Since decision 208 the routes of §10 are the fallback when the designer tree isn't within tolerance; the rule below is for the designer pipeline itself.) Never build the part, or any region of it, from:
   - stacked section extrudes;
   - one extrude per level;
   - extrudes of the difference between two outlines.

   These were the old slabs, sections, outline trims and side additions. They exist only in the legacy routes (§10), which are opt-in, off by default, and are not to be extended or tuned.
2. **Explain faces, not volume.** Every feature stands for a set of the STL's faces of the kind that feature makes:
   - an extrude's walls and caps;
   - a hole's cylinder, counterbore and drill point;
   - a fillet's round.

   No feature may exist only to move the shape closer to the STL.
3. **Gaps are reported, never filled by the designer pipeline** (decision 170; the fallback of decision 208 may build the whole part by the routes instead). Faces that no recogniser explains are left out of the solid. The reply lists each gap: where it is, how big, which faces and what kind of surface. The STL stays in the design as a hidden reference mesh. When nothing is recognised, there is no body, only the gaps.
4. **Fewest features wins** (decision 172). Among trees that explain the same faces, choose the one with fewer features. On a tie, cutting from the block wins over building up.
5. **Blends last** (decision 176). Sketches are sharp, and edge rounds and chamfers are Fillet and Chamfer features near the end of the tree, in the order the faces imply.
   - An arc stays in a sketch only where it is the shape itself: a slot's ends, a round boss, an arc that isn't a corner round.
   - A fillet SolidCraft refuses goes into its sketch as an arc, with a note.
6. **Key sizes are named** (decision 175).
   - Overall sizes, diameters, depths, hole positions, and pattern counts and spacings are named parameters.
   - Every sketch ends fully defined (auto-constrain does the rest).
   - Sketches are symmetric about the origin where the part is.
7. **The check is never loosened.** The tolerance is the user's; never raise it to make a tree pass.
8. **The plugin proposes, the AI refines** (decision 171). The plugin's own tree must be complete without an AI, because the in-app button runs it alone. An agent improves the tree at the feature level, through the Program (§6), never by adding geometry to close a gap.

## 3. Feature vocabulary

Every command below exists in SolidCraft 0.57.0 (decision 177).

| Feature | Command | Used for |
|---|---|---|
| Extrude: new, join, cut, intersect; blind, through all, up to a face, two sides, symmetric; taper | `solid.extrude` | Base, bosses, ribs, pockets, slots, steps, through cuts; drafted walls (taper) |
| Revolve: full or partial; new, join, cut | `solid.revolve` | Turned bases, grooves, lugs, windows |
| Hole: simple, counterbore, countersink, drill point | `solid.hole` | Holes and hole stacks on any axis |
| Thread, modelled (decision 178) | `solid.thread`, or `solid.hole`'s thread | Threaded holes and shafts |
| Linear, grid and circular (full or partial) patterns; mirror | `solid.pattern.*`, `solid.mirror` | Repeated and symmetric features |
| Shell | `solid.shell` | Boxes and enclosures with an even wall |
| Draft | `solid.draft` | Walls leaning from a pull direction, where a tapered extrude can't make them |
| Loft, sweep | `solid.loft`, `solid.sweep` | Transitions between two profiles; a profile along a path |
| Fillet: constant, variable, setback corners | `solid.fillet` | Edge rounds |
| Chamfer: equal, two distances, angle | `solid.chamfer` | Edge chamfers |

## 4. Pipeline

```
STL → mesh → face model → blends → sharp model → recognisers → tree assembly → builder → check → reply
```

| Stage | What it holds or does |
|---|---|
| Face model | Faces on exact surfaces; edges, each convex, concave or tangent; corners |
| Blends | Fillets, chamfers, their chains and corners |
| Sharp model | The blends taken out, their supports meeting at the sharp edges |
| Recognisers | Candidate features, each with the faces it explains |
| Tree assembly | The fewest features, in a designer's order, with named sizes: a Program |
| Builder | SolidCraft commands, with safe trials for anything that can fail |
| Check | Exact distances both ways; residual regions |
| Reply | The tree, its parameters, the gaps, and the Program |

### 4.1 Face model (`faces.rs`, `fit3d.rs`)

The mesh is split into faces. Each face is on a plane, cylinder, cone, sphere or torus, or is freeform. The model also has the edges between faces (convex, concave or tangent) and the corners where three or more faces meet.

**Added in M1a:**
- each face's boundary loops: the outer loop and any inner ones, as ordered runs, each with its kind (`BoundaryLoop`);
- each run's exact curve where its faces' surfaces meet: a line, a circle, or fitted (`EdgeCurve`).

**Still to add:** each corner's exact point.

**Cost.** The cheaper fits tried in M1a (cylinders first, planes and cylinders over the whole mesh first) changed the faces found, so they were dropped: the tree's accuracy comes first (decision 185). The designer pipeline gives the model 5 billion residuals (decision 207), so fuel never cuts it short on any STL so far. Whatever an incomplete model leaves unfitted becomes a gap, never a slice.

### 4.2 Blends (exists: `blends.rs`)

The blends module already finds:
- fillets (cylinder, torus or sphere faces);
- variable rounds (cones);
- chamfers (planes and cones);
- for each, its two supports and the sharp edge it replaced;
- chains of blends, and rolling-ball and setback corners.

### 4.3 Sharp model (`sharp.rs`)

Blend faces are taken out, and their supports meet along the traced sharp edges. Each restored edge takes its convexity from the blend.

Every recogniser works on the sharp model, so a rounded boss reads as a boss and a chamfered hole as a hole. The blends come back at the end as Fillet and Chamfer features, one per kind and size, in dependency order (decision 188).

Also set aside (decisions 186, 190): corner patches (small faces meeting only blends), and unsized rounds (a curved face tangent to two faces that no blend explains), which are reported as gaps. A "chamfer" as wide as a face it cuts, or joining a smaller chamfer, is a face of the shape and stays.

### 4.4 Recognisers (new)

Each recogniser returns candidates. A candidate gives:
- the feature's kind and sizes;
- its sketch and plane;
- the faces it explains;
- a confidence.

**Extrusion features.** These are found for each candidate direction d: the normals of large planes and the axes of large cylinders. `prism::directions` can propose them.
- *Walls* are faces that run along d: planes containing d, and cylinders or other extruded surfaces along d. A plane or cone that leans from d by one small angle is a drafted wall (a taper).
- *Caps* are planes square to d.
- *Profiles.* A profile comes from a cap's boundary loop. Each edge of the loop is replaced by its wall's exact trace on the cap's plane: a line from a plane, an arc from a cylinder. Corners are where neighbouring traces meet. Nothing is sampled.
- *Kind.* The edges at a loop's two ends say what the feature is:

| Loop | At one end | At the other end | Feature |
|---|---|---|---|
| Outer (material inside) | convex cap | convex cap | A solid prism: the base, or a body to join |
| Outer | convex cap | concave edges onto a face | A boss or rib standing on that face |
| Inner (material outside) | concave floor | convex opening | A blind pocket, cut from the opening's face |
| Inner | convex opening | convex opening | A through cut |
| Open to the side | concave floor | the part's outline | A step or slot, sketched past the edge |
| Inner, round | | | A hole (below) |

- *Shared walls.* A wall shared by two features (a side face running up a flush boss) is split at the cap levels between them.
- *Extent.* The extent comes from the cap planes: blind (a depth), through all, or up to a face when the far end is slanted or curved.

**Holes.** A hole is a concave cylinder, whole or broken out, on any axis. Its coaxial neighbours make up its stack:
- a counterbore: a wider cylinder with a flat floor;
- a countersink: a cone at the mouth;
- a drill point: a cone at the floor;
- a thread: helical faces, made as a modelled thread with its size and pitch read from the STL.

**Revolve features.**
- Faces that turn all the way round one axis give a half profile (`turn_faces.rs` exists). Those faces are coaxial cylinders, cones and tori, spheres centred on the axis, and planes square to it. The profile becomes a revolved base, or a revolved cut for a groove.
- Faces that turn only part of the way round become partial revolves (lugs, windows, slots), patterned round the axis when they are equal and evenly spaced.
- The axis can point any way: each branch of a multi-axis part has its own.

**Shell** (M1b, `recognise/shell.rs`, decisions 197 and 203). The outer and inner faces pair up at one offset: parallel planes (the outer one a plane the whole part lies behind), or cylinders whose radii differ by it. The openings are rims whose inner loop runs along inner walls. Inner blends that are outer ones offset in come with the shell; inner faces touching outer ones don't count. Only clear shells: three pairs or more, a thin wall, a cavity at least four walls deep. A shell tree is grown beside each plain tree and wins when it explains as much. The Shell goes straight after the base and the outer blends it offsets, and inner features (ribs, bosses) after it.

**Draft** (M1b, decision 200). Walls that lean by one small angle (up to 15°): planes, and cones round the direction. When all of an extrude's walls lean by one angle, it is a tapered extrude, its profile traced where the sketch is; the angle is named. A Draft feature is in the Program and builder for agents and for walls leaning by different angles, which assembly doesn't make yet.

**Patterns and mirror.** Candidates that are equal up to a translation (linear or grid), a turn (circular, full, or part of a circle spanning first to last: decision 198) or a reflection (mirror). Two alike are one feature with both profiles (decision 189). A mirror is made only where it saves features, which no part has needed yet (decision 201). A base centred on the origin is drawn symmetric about the sketch's axes (decision 199).

**Loft and sweep.** A run of faces between two planar profiles, smooth or ruled between them, is a loft. A constant profile along a path is a sweep. Use them only when the region is clearly one of these; otherwise it is a gap.

### 4.5 Tree assembly (`assemble.rs`)

- **Choose.** Cover the sharp model's faces with candidates, each face explained once, using the fewest features. A pattern or mirror of equal candidates counts as its seed plus one. Ties go, in order, to:
  1. cutting from the block;
  2. features on world planes and axes;
  3. larger, simpler profiles.
- **Base.** For each of the top few directions (by cap area), take its largest solid prism as the base and cover the rest; keep the direction whose tree is shortest.
  - The base sketch goes on a world plane through the origin when the part sits on one; otherwise on a plane offset along a world axis.
  - The part stays where the STL is, so the rebuild lies over the reference.
- **Order:**
  1. the base;
  2. joins, each after the face it stands on;
  3. cuts;
  4. holes and threads;
  5. patterns and mirrors, each straight after its seed;
  6. shell;
  7. draft;
  8. fillets;
  9. chamfers.
- **Sketches** go on the face a feature starts from. The builder falls back to the face's plane when the face isn't there.
- **Names.**
  - Features by role: `Base`, `Boss 1`, `Pocket 2`, `Mount holes`.
  - Parameters by role: `base_length`, `base_width`, `base_height`, `boss_1_diameter`, `pocket_2_depth`, `hole_1_spacing`.
  - Values are snapped to the round numbers a designer types (`profile::snap`).
- **Output.** A Program (`stlr_core::program`) with each feature's explained faces and confidence, and the gaps as `leftovers`.

### 4.6 Builder (exists: `builder.rs`; to extend)

- **New kinds:**
  - tapered, up-to-face, through-all and two-sided extrudes;
  - intersect;
  - shell, draft and mirror;
  - patterns of any feature;
  - threads, loft and sweep;
  - named sketch dimensions and symmetry constraints from the Program.
- **Kept:**
  - safe trials for anything that can fail;
  - sketches on faces;
  - parameters added as they are first used;
  - the log of what each Program feature made.

### 4.7 Check and gaps (exists: `rebuild::check`, `residual.rs`)

- **Kept:** exact distances both ways, residual regions, and the area beyond tolerance.
- **To add:**
  - for each feature, whether the faces it stands for are within tolerance once it is built;
  - the gaps: faces no feature explains, and residual regions. Each has an area, a kind and a place. They go in the reply and in the Program's `leftovers`.
- **No automatic repair.** A gap is reported; an agent may change the Program.

## 5. Entries

| Entry | Behaviour |
|---|---|
| `rebuild`, `rebuild-mesh` | The designer pipeline; when its tree isn't within tolerance, the routes (§10) too, keeping the nearer solid (decision 208). `legacy_routes: true` runs the routes alone. |
| `analyse` | Returns the face model, the candidates (id, kind, sizes, faces explained, confidence), the proposed Program and the gaps. Changes nothing. |
| `build` | Builds a Program (the proposed one, perhaps edited by an agent), checks it and reports its gaps. |
| `help` | Rewritten for the above, with the agent workflow. |

The reply:
- keeps `features`, `parameters`, `verdict`, `check`, `flex_test` and `notes`;
- adds `gaps` and `program`;
- drops `recipe`, because the Program is the recipe.

The last run's Program is saved in the design.

Since M1a (§8) the entries work this way; `legacy_routes: true` on `rebuild`, `rebuild-mesh`, `build` and `analyse` runs the retired routes (§10).

## 6. AI refinement

- The reply's `program` is the tree as data. It has every feature with its sketch and sizes, the parameters, the faces each feature explains, each feature's confidence, and the gaps.
- **An agent may:**
  - rename features and parameters;
  - merge two features into one, or split one;
  - reorder features;
  - change a feature's kind where the faces allow it (a pocket into a through cut);
  - move a sketch to another plane or face;
  - turn equal features into a pattern;
  - drop a low-confidence feature, whose faces then become a gap;
  - add a feature for a gap, when it can say which faces that feature explains.
- `build` rebuilds the edited Program and checks it at the user's tolerance. An edit that makes the part worse is reported as worse, and no agent raises the tolerance.
- The agent skill (`agent/skills/stl-rebuild/SKILL.md`) and the Assistant prompt (`agent/assistant-prompt.md`) are written again in M1a, when `build` takes a Program. Their old versions were removed with the slice-based design.

## 7. Measuring success

The golden originals are SolidCraft designs whose trees are known, so each rebuild's tree is measured against its original's. Shape alone no longer counts as a match.

| Gate | Measure | Target |
|---|---|---|
| G1 | Features of the retired kinds (slab, section, outline trim, side addition) in a default run | None, ever |
| G2 | Tree similarity: Jaccard index of feature-kind counts against the original (`golden/run.py`'s `tree_similarity`) | Mean at least 0.85 |
| G3 | Feature count against the original's | At most 1.5 times, on every part |
| G4 | Geometry | Each feature's faces within tolerance; parts with no gap match (0.05 mm, volume within 0.1%) |
| G5 | Named key dimensions recovered | At least 70% |
| G6 | Sketches fully defined | All |
| G7 | Flex test | Passes |

The runner computes and reports G1 to G7, and its headline becomes the gates, not the shape match. Shape match stays as one column. Until M1a adds the gates, `golden/reports/REPORT.md` and `results.json` hold the retired design's numbers, kept as the baseline.

**Baseline to beat** (retired design, SolidCraft 0.57.0, 96 goldens):

| Measure | Result |
|---|---|
| Shape match | 82 of 96 |
| Mean tree similarity | 0.675 |
| Trees with the original's mix of feature kinds | 36 of 96 |
| Named dimensions recovered | 41.6% |

**The user's STLs** have no original tree. For each, report:
- the feature count and kinds;
- the share of the surface explained;
- the gaps.

Each is also looked at as a person would: does the tree read as a designed part?

The retired design's feature counts on them:

| Parts | Old route | Features |
|---|---|---|
| second_box, 20mm, 18 DP, Dyson mount, perno stond | Stacked extrudes plus trims and additions | 73, 54, 47, 25, 13 |
| HYDRO_1, Nut, Nut3 | Pure slice stacks | 17, 8, 19 slabs |
| HYDRO_4, HYDRO_5, HYDRO_6_1 | Revolves | 6, 6, 5 |
| Extruder Cable Holder MK3 | Extrude and fillet | 2 |

## 8. Milestones

The order is the user's (decision 174): prismatic, turned, multi-axis, threads.

| M | Scope | Done when |
|---|---|---|
| M0 | Design, decisions and the removal of the old documents | Done 2026-12-08 |
| M1a | **Done 2026-12-08** (decisions 185–195). **Prismatic core:** face boundary loops and exact edges; a faster, complete face model for planes and cylinders; the sharp model; extrusion and hole recognisers; tree assembly; builder extensions; `rebuild` uses the new pipeline, the old routes behind `legacy_routes`; `analyse` returns candidates; `build` takes a Program; new help, skill and Assistant prompt; G1–G7 in the golden runner | G1 holds everywhere. G2 is at least 0.8 on the goldens built by extrusion. second_box, 18 DP, 20mm, the Dyson mount and perno stond come out as designer trees with their gaps listed. |
| M1b | **Done 2026-12-08** (decisions 197–207). Patterns and mirror; shell; draft and taper; key dimensions named in sketches, symmetric about the origin | The tier C shell, draft and pattern parts rebuild as those features; G5 is at least 70%. |
| M2 | **Turned parts from faces:** revolved bases, grooves, partial revolves (lugs, windows, slots) with their patterns; cross holes and flats as features | HYDRO_4, HYDRO_5, HYDRO_6_1 and the turned goldens rebuild as designer trees. |
| M3 | **Multi-axis parts:** features on any axis, each branch its own revolve or extrude | HYDRO_1 rebuilds as a hub and its branches. |
| M4 | **Modelled threads** | Nut, Nut3, threaded-rod-m10 and tapped-hole-m6 rebuild with thread features. |
| M5 | Loft and sweep, for regions that are clearly one | |

Each milestone ends with:
- unit tests;
- `./build.sh` passing;
- the goldens and the user's STLs rerun;
- a decision;
- STATUS.md and the shared status doc updated.

## 9. Code map

**Kept and extended:**

| Crate | Modules |
|---|---|
| `stlr-core` | `stl`, `mesh`, `geom`, `index`, `segment`, `fit3d`, `faces` (plus boundary loops and exact edges), `blends`, `surface`, `deviation`, `residual`, `program` (plus the new kinds), `profile` (loops, snapping), `fit` (refits), `turn_faces`; `prism::directions` for candidate directions |
| `stlr-plugin` | `host`, `entries` (loading and limits), `builder` (plus the new kinds), `blend_build`, the check in `rebuild` |

**New:**
- in `stlr-core`: `sharp` (the sharp model), `recognise/` (extrude, hole, revolve, shell, draft, pattern, loft and sweep) and `assemble` (tree assembly);
- in `stlr-plugin`: the new run in place of the route choice, and `build` taking a Program.

**Legacy, opt-in and not to be extended (§10):**
- `prism`'s slabs;
- `recipe`;
- `features`' section reading;
- `multi`, `rounds`, `union`, `walls`, `slice`, `revolve` and `turned`;
- `intent` (the route recipe);
- in `rebuild`: the route choice, the slab fallback and the sections route.

## 10. The legacy routes

- **What they are:**
  - extrusions (runs of slabs);
  - turned (a profile voted from sections, with section bridges and lugs);
  - sides (outline trims and side additions);
  - sections (stacked section extrudes);
  - the slab fallback.
- **Status (decision 208, the user's direction):** they are the fallback. `rebuild` and `rebuild-mesh` build the designer tree; when it isn't within tolerance, the routes run too and the solid nearer the STL is kept (the designer tree on a near tie). `legacy_routes: true` runs them alone.
- **Rules:**
  - Don't extend them; the designer pipeline is where new work goes, and each milestone moves more parts onto designer trees.
  - Their budgets follow the fuel the plugin asks for (decision 207); otherwise they stay as 0.8.0 had them.
  - Deleting them later is the user's call: ask first.

## 11. Risks

- **Face model cost and completeness on large STLs.** Plugin fuel is capped: the plugin asks for SolidCraft's most, 1e13 (decision 207), and the designer face model may use up to 5 billion residuals of it. Planes and cylinders come first and cheaply, and an incomplete model gives gaps, not failures.
- **Interacting features** (a slot through a boss, a pocket cut by a hole). Each candidate rests on its own walls and caps, which stay recognisable when another feature takes part of them away. Assembly must not count a face twice.
- **Kernel refusals.** SolidCraft refuses near-coincident geometry and some fillets. Every risky feature goes through a safe trial. Profiles traced from exact surfaces share their corners, so features meet exactly.
- **Thread recognition.** Helical faces don't fit the face model's surfaces. Read threads from their periodic shape along the axis, and match them to ISO metric sizes first.
- **The sharp model where blends meet at corners.** Rolling-ball and setback corners must be taken out with all the blends that meet there.

## 12. Working rules

- **Read first:** this document, DECISIONS.md, docs/solidcraft-notes.md and STATUS.md.
- **Log decisions.** Work autonomously (decision 179). Every choice that would otherwise be a question for the user goes into DECISIONS.md: the choice, the alternatives and why.
- **One build or test at a time.** `./build.sh` runs the tests, clippy, the WASM build, `plugin check` and the plugin tests. `./build.sh --zip` comes before golden runs. Never run `cargo fmt`: the repository uses wide hand formatting.
- **The golden originals never change.** Only `golden/freeze.py` adds parts.
- **The user's STLs are never committed or uploaded.** Their results may be summarised.
- **Clean room.** No GPL code and no code from other CAD tools. Algorithms come from published papers or first principles.
- **Commits** use the repository's noreply author email. Push only when the user asks.
- **The newest SolidCraft release is always used** (docs/solidcraft-notes.md). SolidCraft issues are posted on GitHub as that note says.
