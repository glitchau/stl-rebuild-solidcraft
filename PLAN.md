# STL Rebuild: plan and roadmap

**Status, 2026-12-07.**
- Version 0.8.0 (unchanged since 1 Dec, though the code has moved a long way). It targets SolidCraft **0.57.0** (decision 158).
- On the golden set, **75 of 80** parts match (tier A 56 of 60, tier B 19 of 20). The five that don't each need a feature type or route that isn't built yet.
- Of the user's 12 real-world STLs, 2 are within tolerance, 3 are refused, and the five built from several sides leave 1% to 7% (by area; 7% to 46% of their vertices) of their surface beyond tolerance.
- **What to do next is in D0** (decision 159). Phases 0, 1 and 3 are essentially done; Phase 2 is next, after measuring by area and ending refusals.
- This document was rewritten on 2026-12-01 after a deep review of the code and its results, so that other agents can carry on the work. Parts A and B describe the plugin as it was then; the progress log (Appendix C), DECISIONS.md and STATUS.md carry it forward. The plan written before any code existed is condensed in Appendix A. Its full text is in git history (commit `01697c8` and earlier).

How to read it:

- **Part A** describes what exists now: what the plugin does, where the code is, the mechanisms to know before changing anything, and today's numbers.
- **Part B** is the review: what limits the plugin, with the evidence for each finding.
- **Part C** is the target architecture.
- **Part D** is the roadmap: phases and work packages (WP), each with what "done" means.
- **Part E** specifies each new component:
  - what it detects in the STL;
  - how it is modelled;
  - which SolidCraft commands build it;
  - how it is tested.
- **Part F** works through complex parts end to end, starting with fillets and chamfers on the same part.
- **Part G** is the test and evaluation plan.
- **Part H** gives the working rules for agents.
- **Part I** lists the SolidCraft issues and requests that matter.
- **Appendices:** the original plan's decisions, the sources, and the progress log.

Every design decision is numbered, with its reason, in [DECISIONS.md](DECISIONS.md). The golden-set write-up is [golden/reports/FINDINGS.md](golden/reports/FINDINGS.md). How to run the golden set is in [golden/README.md](golden/README.md).

**Glossary**

| Term | Meaning |
|---|---|
| Direction | A unit vector the part is extruded along. A part may have several. |
| Cap | A planar face facing along a direction. |
| Level | The height of a cap along the direction. |
| Wall | A face square to a direction: a plane parallel to it, or a cylinder whose axis is the direction. |
| Slab | The part between two consecutive levels. Its cross-section is constant. |
| Route | How a part is built: `extrusions`, `turned` or `sides`. |
| Side | A secondary direction on a part built from several sides. |
| Trim / addition | A cut or join from a side, made where that side's outline differs from the rebuild's. |
| Parked probe | The safe-trial trick for trims and additions (decision 89; see A3). |
| Blend | A fillet or chamfer face. |
| Support faces | The two faces a blend joins. |
| Virtual sharp edge | Where the support faces would meet without the blend. |
| Sharp model | The part with every blend removed and its supports extended to their virtual sharp edges. |
| Residual region | A connected patch of STL vertices beyond tolerance after a build. |
| Program | The proposed feature-level intermediate representation (E14). |

---

## Part A. Where the plugin is now

### A1. What it does

STL Rebuild reads an STL exported from CAD and rebuilds it in the open design as ordinary SolidCraft features:
- sketches, extrudes and revolves;
- holes, patterns, fillets and chamfers;
- named parameters.

It keeps the STL as a hidden reference mesh body, checks the rebuild against it, runs a flex test (each named parameter +10% in a copy), and replies with:
- the features and parameters;
- the verdict and deviations;
- notes;
- a recipe that repeats the run.

**Entries** (`stl-rebuild/plugin.json`):

| Entry | Purpose |
|---|---|
| `rebuild-mesh` ("Rebuild open STL", Model ribbon) | Rebuilds a mesh body already in the design. SolidCraft's `model.mesh` caps it at 16,384 triangles. |
| `rebuild` ("Rebuild STL file") | Rebuilds an STL read through a folder grant, up to 500,000 triangles. |
| `analyse` | Lists the candidate readings (route, direction, share of the surface explained), each with the recipe that builds it. Changes nothing. |
| `build` | Builds exactly the recipe given (`stl-rebuild.recipe/1`). |
| `help` | The workflow and the recipe format, for people and agents. |

**Routes** (`rebuild.rs::choose_auto`). The first that fits is used:

1. **Extrusions.** At least 99.99% of the surface is walls or caps along one direction, or would be except for rounded or chamfered cap edges. The build:
   - one sketch per run of slabs with the same outline, and extrudes (the biggest run is the base);
   - outline corner fillets, pockets, pocket fillets;
   - holes, with patterns and counterbores or countersinks;
   - then cap-edge rounds and chamfers, measured on the rebuilt body's edges (`rounds.rs`).

   If the tree misses the tolerance and has no rounds, the run goes back and builds one exact extrude per slab instead (`slabs`).
2. **Turned.** At least 90% of the surface turns about one axis. The build:
   - one revolve of the half profile that most of 8 section angles agree on;
   - the profile's corner rounds as fillets;
   - axial holes and bolt circles;
   - bayonet lugs as a partial revolve and a pattern;
   - then features from the two best sides square to the axis.
3. **Several sides.** Up to 3 directions explain at least 70% of the surface, and the main one at least 50%. The build:
   - the main side as in route 1, but **without rounds or fillet features**;
   - then, for each other side, side additions, outline trims, then pockets and holes.

   Each side's features are kept only if they bring the rebuild closer. When the first build misses the tolerance and has at most 20 features, each other side is tried as the main one.

### A2. Code map

About 8,000 lines of Rust in `src`, plus tests and examples.

**`crates/stlr-core`** (pure Rust, no SolidCraft types, tested natively):

| File | Job |
|---|---|
| `stl.rs` | Binary and ASCII STL parsing. Fuzzed and bounded. |
| `mesh.rs` | Weld, edge adjacency, closed/manifold statistics. Caches the patches and the direction analysis. |
| `segment.rs` | Flat faces (coplanar within 0.2°), then smooth patches across edges bending under 25°. |
| `prism.rs` | Candidate directions (normal groups, cylinder axes). Wall/cap test per patch. `cover` for several sides. Levels and slabs. `fit_with_rounds`. `cap_point`. |
| `profile.rs` | 2D curves (`Seg`, `Loop`), chaining, `remove_fillets`, and snapping: `snap`, `snap_loop`, `grid_loop`, `anchor_loop`. Tangencies are kept exact. |
| `fit.rs` | Refits section arcs and lines to the STL's own vertices (Kåsa circle fit, two bands). |
| `recipe.rs` | From slab sections to a `Recipe`: extrudes, pockets, holes with patterns (grid, circular, line), fillets. |
| `revolve.rs` | Turned parts: axis, share turned, half profiles, majority vote, lugs, bumps. |
| `deviation.rs` | Nearest-point tree over triangles, one-way deviation statistics, `split_long`. |
| `surface.rs` | Exact distance to planes and cylinders, used by the check. |
| `examples/compare.rs` | The golden runner's independent comparison (`dirs.rs`, `stages.rs` and `memory.rs` are debugging aids). |

**`crates/stlr-plugin`** (the WASM component):

| File | Job |
|---|---|
| `lib.rs`, `host.rs` | WIT bindings, entry dispatch, host calls, progress, cancel, chunked file reads. |
| `entries.rs` | `help`, `analyse`, loading an STL file or a mesh body, size limits. |
| `rebuild.rs` | Settings, route choice, `analyse` candidates, orchestration, the slab fallback, the check. |
| `features.rs` | Reading sections through SolidCraft (`sketch.create` → `fit_curves_to_section` → `inspect` → `cancel`), drawing sketches, picking material profiles, placing sketches on faces, extrudes, pockets, holes, countersinks, fillets, the flex test. |
| `multi.rs` | Several sides: `build`, `add_sides`, `build_trims` (parked probes), `new_openings`, the score and volume guard (`better`), the sliver filter (`thin`). |
| `rounds.rs` | Cap-edge rounds and chamfers, measured at each rebuilt cap edge against the STL. |
| `turned.rs` | The revolve route. |
| `intent.rs` | `stl-rebuild.recipe/1`: route, direction and names, and applying the names after the build. |

**Elsewhere:**

| Path | What's there |
|---|---|
| `stl-rebuild/tests/*.json` | 48 plugin test cases (`solidcraft-cli plugin test`). |
| `tools/rebuild.py` | Command-line rebuilds. It retries with unconstrained sketches after a kernel refusal. |
| `tools/fixtures` | 18 fixture scripts. |
| `tools/make_hostile.py`, `tools/make_mesh_designs.py` | Generate hostile files and mesh-body test designs. |
| `crates/probe-plugin`, `tools/probe` | A small plugin for reproducing SolidCraft behaviour. |
| `golden/` | Runner, freezer, definitions and reports. The originals are the submodule `golden/originals`. |
| `agent/` | The Claude Code skill and the in-app Assistant prompt. |

**Tests:** about 45 core unit tests, 19 fixture tests (12 need generated fixtures), 4 fuzz tests, 3 plugin unit tests and 48 plugin tests. Run them all with `./build.sh`.

### A3. Mechanisms to know before changing anything

- **A failed command ends the whole plugin run.** In a plugin, `timeline.add` and `timeline.suppress` of a feature that fails end the run, even when the plugin would handle the error (tangency-labs/solidcraft#24815). A refused `model.mesh` does the same. So every command must be known to succeed before it is sent. Today:
  - Placements are checked first: `features::classify`, `on_body`, and `onto_surface`, which casts a ray with `view.pick` to put a hole's start exactly on the face.
  - Side additions and trims are **parked probes** (decision 89):
    1. The sketch is placed by a parameter that puts it far away, where the feature meets nothing.
    2. `inspect.parameter_variants` rebuilds a copy with the parameter at 0.
    3. The feature is moved in only if the copy has no failure, the same body count, and a changed volume.
  - **Fillets and chamfers have no safe trial.** `features::try_feature` (add suppressed, then unsuppress) is only safe from scripts. So blends are made only where they were measured with confidence, and the several-sides route makes none at all. Solving this is WP0.2.
- **Exact vertices.** A CAD export puts every vertex on the true surface (to float32 noise). Arcs are refitted to STL vertices, levels come from cap triangles, and the check measures STL vertices against the rebuild's exact faces.
- **Snapping** (`profile::snap_loop`):
  - Each value goes to the coarsest of 10, 5, 1, 0.5, 0.25 and 0.1 mm, then finer steps, provided it moves no more than a tenth of the tolerance (at most 5 µm) and no more than a fifth of the step.
  - Tangencies are kept exact. Where an axis-aligned line meets an arc, the corner is where the snapped line crosses the snapped circle.
  - Touching slabs share their values (`anchor_loop`). Levels along world axes snap too.
  - What doesn't snap goes on a 0.1 µm grid, because near-coincident faces are what SolidCraft's booleans refuse.
- **The check** (`rebuild::check`):
  - STL vertices are measured against the rebuild's exact planes and cylinders from `model.faces`. Near any other face, the rebuild's mesh is used, allowing for its chord.
  - The rebuild's mesh is measured against the STL, allowing for the STL's facet sag.
  - Verdict: both maxima within tolerance. Volume is reported, not judged.
  - The rebuild's mesh is refined in safe steps under the 16,384-triangle cap.
- **Sides are accepted by score** (`multi::better`): a side's features must lower the mean deviation both ways, and must not move the volume further off by more than 0.5 percentage points.
- **The recipe** (`intent.rs`) holds choices only: route, direction, names, round edges and loose sketches. Never geometry or tolerance. An agent can choose and name, but can't change features.
- **Unconstrained sketches** are a second run, used only after the kernel refuses the constrained build (#22139). `tools/rebuild.py` does that retry. Inside the app, the user just sees the failure.
- **The golden set** is 60 parts frozen in `stl-rebuild-goldens`, checked by SHA-256 and never rebuilt. The runner works in portions (`--batch`, `--index`, `--failing`) and snapshots the zip, so the plugin can be rebuilt while a run is going. A run started after a rebuild uses the new zip.

### A4. SolidCraft facts that shape the design (0.52.0)

**Plugin runtime:**
- A command plugin calls any command its manifest lists. One run is one undo step.
- Job entries get up to 10 minutes of the plugin's own compute; time spent in host calls isn't counted. The memory ceiling is 128 MiB, and there is no network.
- Files can only be read through grants. A command entry has no file picker, only a folder field (#24816).
- Entry names can't contain underscores.
- `model.mesh` returns at most 8,192 vertices and 16,384 triangles, and refuses beyond that (#22706).
- `inspect.parameter_variants` takes up to 12 variant sets, each changing up to 16 parameters, in copies, and reports failures **without** ending the run.

**Commands the plugin uses:**
- `sketch.fit_curves_to_section` fits lines, arcs and circles to a section of the reference mesh. Each sample costs 4 host calls.
- `model.faces` reports each face's `surface_type` (plane, cylinder, cone, sphere, torus, spline, other), with `cylinder`, `cone` (apex, axis, half angle), `sphere` and `torus` (centre, axis, major, minor) parameters. **The check only uses planes and cylinders today.**
- `model.edges` gives each edge's start, middle and end. Edges are picked for fillets and chamfers by their middle points.

**Commands available but not used yet:**

| Command | What it offers |
|---|---|
| `solid.fillet` | `corner: rolling` (sphere corners where three rounds meet, the default) or `g2` with `setbacks`; `type: variable` / `spline` / `chord` / `curvature`; `fit: reduce`, which shrinks a radius that doesn't fit instead of refusing it and reports `radii_applied`; `turn: mitre` / `swept`; `tangent_chain`. |
| `solid.chamfer` | `distance`, `distance2` or `angle`, `flip`, `tangent_chain`. |
| `solid.shell` | Faces to remove, `thickness`, `direction` (inside, outside, both). |
| `solid.draft` | Faces, `angle`, `neutral` plane, `pull` direction. |
| `solid.extrude` | `taper` and `taper2`, `corner` rule for tapers, `distance2` (two sides), `to` / `from` an object, `thin` walls. |
| `solid.hole` | `clearance: "M6"` with a fit (ISO 273), tapped `thread` with `modeled`, `head` recesses (ISO 4762, 7380-1, 10642), `tip_angle`, types `drilled`, `counterbore`, `countersink`. |
| `solid.thread` | Modelled or cosmetic, standard designations. |
| `solid.pattern.circular` | `angle` for partial arcs. |
| Others | `solid.pattern.path`, `solid.mirror` (features or bodies), `solid.rib`, `solid.web`, `solid.emboss`, `solid.sweep`, `solid.loft`, `solid.pipe`. |
| `config.*` | Configuration tables with feature suppression columns, and `config.preview`, which validates a rebuild of a row without changing the design or its history. A candidate for safe trials (WP0.2). |
| `sketch.dimension` | Accepts `value: "name = expression"`, creating a named parameter as it dimensions. |
| `parameters.rename`, `parameters.change` with `changes` | Atomic multi-parameter changes. |

**SolidCraft 0.53.0** (released 2026-11-30): its notes list many fillet, chamfer and boolean fixes, for example:
- two cylinders overlapping by exactly the tolerance now join;
- a vertex near an edge's end no longer stops a union;
- fillets wider than their step roll onto the step's edge.

Its notes also say part generators, agent scripts and plugins now share one sandboxed script runtime; check whether that affects WASM command plugins. Not yet tried (WP0.1).

### A5. Results today (2026-12-01)

**Golden set:**
- 52 of 60 match: within 0.05 mm everywhere and 0.1% on volume. The plugin's own verdict agreed with the independent comparison on every part that built.
- Matches are close: median largest deviation 0.009 mm. Runs are fast: median 2.2 s, at most 27 s.

The 8 that don't match:

| Part | Off by | Cause |
|---|---|---|
| enclosure-lid | 1.02 mm, +0.02% | One top edge is rounded, and the main sketch is read inside that round (49.65 instead of 50). The shell isn't recognised. |
| arch-rack | 2.98 mm, +0.14% | Rails end inside curved posts. |
| keyed-pulley | 0.60 mm | The keyway is cut into the bore and trimmed from the middle section. |
| drafted-boss | refused | A drafted round boss: 90.8% of the surface is walls and caps, and the route needs 99.99%. |
| chamfered-cube | 0.58 mm | Vertical chamfers are sketch lines, so the corners where three chamfers meet differ. |
| filleted-cube | 1.25 mm, +1.6% | Rolling-ball corners where three rounds meet. |
| round-top-plate | 0.84 mm | A round along arc edges isn't measured. |
| rounded-slot | 0.63 mm | Rounds along a slot's edges aren't measured. |

Other golden numbers:
- **Named dimensions:** 128 of 321 design dimensions come back as named parameters. Those that don't are mostly lengths (43), diameters (36), widths (34) and heights (23); they sit unnamed in the sketches (`d1`, `d2`…).
- **Face types:** 50 of the 59 rebuilt parts have the same counts as the original. The 9 that differ include rail-frame and slotted-disc, which match geometrically.
- **rail-frame** matches only through the slab fallback: its feature tree was 26 mm off, so it got one unnamed extrude per slab.
- **Flex test failures:** u-channel (`extrude_2_height`, `round_1_radius`) and chamfered-cube (`base_height`).

**The user's own STLs**, kept out of the repository. The last column is the share of STL vertices outside the 0.05 mm tolerance:

| STL | Route | Volume | Max deviation (STL→rebuild / rebuild→STL) | Outside tolerance |
|---|---|---|---|---|
| Extruder Cable Holder MK3 | extrusions | +0.01% | 0.004 / 0.011 mm | 0% |
| HYDRO_5 | turned | −0.00% | 0.03 / 0.04 mm | 0% |
| Dyson V7 wall mount | sides | +2.8% | 9.6 / 5.2 mm | 13% |
| 18 DP | sides | +5.9% | 3.5 / 8.3 mm | 42% |
| perno stond | sides | +2.5% | 0.8 / 1.2 mm | 63% |
| second_box | sides (unconstrained) | −0.07% | 3.0 / 9.3 mm | 68% |
| 20mm | refused by the kernel (#22139) | | | |

**Volume is a poor guide on complex parts:** second_box is within 0.07% on volume, yet two thirds of its surface is off.

---

## Part B. Review findings

### B1. Architecture

1. **The STL is read through sampled sections, not through its faces.**

   Every route slices the reference mesh with `sketch.fit_curves_to_section` at chosen heights or angles, and reasons about the curves it gets. This is fragile:
   - A section that cuts a cross hole or another side's feature puts it in the outline. "Fullest section" heuristics and five sample heights only reduce this (decision 108: cross-drilled's three samples tied on area).
   - A section through a blend band reads the outline short. enclosure-lid's 49.65 is the outline 1.4 mm under a round.
   - A turned profile is a majority vote over 8 angles. HYDRO_5's axial section read 37.4917 for 37.5.
   - Each sample costs 4 host calls. Sides sample 5 heights per slab, which is most of the time spent on big parts.

   A CAD STL carries exact faces. Every wall of a 2.5D part is a plane or cylinder whose trace is the outline, so sections can be computed from faces exactly, with no sampling (E4).

2. **Three hard-coded routes with thresholds create cliffs.**
   - `MIN_FIT` 0.9999, `MIN_SIDES` 0.7, `MIN_MAIN` 0.5 and `MIN_TURNED` 0.9 decide everything.
   - A drafted boss at 90.8% is refused outright.
   - A 2.5D part with one cross hole goes to the several-sides route and loses its rounds.

3. **The several-sides route switches blends off.** `rebuild.rs` builds the main side with `rounds: false, fillets: false`, and `add_sides` does the same. A part with a cross hole gets no fillet or chamfer anywhere.

   This is very likely a large share of the user STLs' residuals: 42–68% of their vertices are outside tolerance while their volumes agree to a few percent. Whether it is the main cause is still to be confirmed (WP8.1).

4. **There is no general build-and-check loop.** The plan's residual loop and pruning (Appendix A, loop 2), its editability loop (loop 3) and its time budget with Continue were never built. Each route makes fixed passes in a fixed order. Sides are accepted or rejected as a whole, by score.

5. **The recipe can't express features.** `stl-rebuild.recipe/1` holds route, direction and names. An agent can't say:
   - "this edge is a chamfer";
   - "drop this trim";
   - "this is a shell";
   - "these bosses are a pattern".

   So the agent layer can't fix what the analysis gets wrong.

6. **The slab fallback can "match" without a design tree.** rail-frame's feature tree was 26 mm off, and the fallback hid the bug behind a match.

### B2. Recognition gaps

- **Blends** (`rounds.rs`, `recipe.rs`, `turned.rs`):
  - Rounds and chamfers are found only on cap edges at prism levels, only at 90° between a cap and a wall, and only on straight or full-circle edges. They are measured after the part is built sharp, with a strict 0.1 µm on-face band.
  - Missing:
    - blends along arc edges (round-top-plate, rounded-slot);
    - corners where three blends meet (filleted-cube, chamfered-cube);
    - blends on sloped faces, variable radii, blends inside openings;
    - any blend on the sides route;
    - chamfers in turned profiles (they stay in the profile).
  - Vertical-edge chamfers stay as sketch lines, so they never join the cap chamfers in one feature, and the corners come out wrong.
  - There is no logic for the order of fillets and chamfers on the same part.
- **Shells** aren't recognised (enclosure-lid's walls and inner rounds are rebuilt as extrudes and trims).
- **Drafts and tapers** aren't recognised (drafted-boss).
- **Ribs, webs, slots, keyways in bores, grooves, threads, text** aren't recognised.
- **Holes:**
  - They are drilled only along slab directions, from cap faces or a side's level.
  - Counterbores come from stacked openings, and countersinks from a special vertex-ring heuristic.
  - Missing: drill points, ISO clearance and tap sizes, threads, and holes on sloped faces.
- **Patterns:**
  - Only holes are patterned: grids along the sketch axes, full circles, and lines.
  - Missing: partial circular patterns, patterns of pockets, bosses or slots, and mirror symmetry.
- **Bars ending inside curved posts** (arch-rack): side additions are prisms over whole stretches of a slab, which can't end on a curved face.

### B3. Design intent

- 193 of 321 design dimensions aren't named. The base outline's length and width, hole positions, slot widths and the like sit in sketches as SolidCraft's `dN` parameters.
- **No sketch constraints beyond those that make the sketch rigid.** No symmetry about the origin, no equal lengths, and no shared parameters for equal values (one wall thickness used three times is three numbers).
- **Snapping only moves values up to a tenth of the tolerance.** The original plan wanted the coarsest round value that keeps the whole rebuild within tolerance.
- **The flex test only tries +10% on the first 12 parameters**, and two golden parts fail it.
- **The base is the run of slabs with the most volume.** That's usually right, but nothing compares alternatives.

### B4. The check and the metrics

- **Exact distances only to planes and cylinders.** Near cones, spheres and tori (countersinks, fillets on circular edges, domes) the check falls back to the rebuild's mesh. HYDRO_5 once showed a false 0.12 mm at a torus. `model.faces` now gives these surfaces' parameters.
- **The verdict uses each maximum alone.** One outlier fails a part, and 63% of a part being off reads the same as a single vertex. There are no percentiles, no share beyond tolerance, and no **residual regions** (the original plan's §5.8: where, how big, missing or extra material).
- **The golden "match" ignores tree quality:** feature kinds, named dimensions, sketch constraint state, slab fallback.
- **The user STLs have no regression harness.** Their numbers are compared by hand.

### B5. Robustness

- **#24815 is the root of most conservatism.** Every risky feature needs a safe trial, and only sketch-based extrudes and cuts have one (the parked probe).
- **Kernel refusals on near-coincident geometry decide what survives:**
  - 18 DP has swung between +3.5% and +6.1% and outright failure with small changes;
  - second_box needs unconstrained sketches;
  - 20mm is refused (#22139).

  The unconstrained retry exists only in `tools/rebuild.py`.
- **The 16,384-triangle cap** (#22706) limits "Rebuild open STL" and the check's mesh.
- **0.53.0's kernel fixes** haven't been tried.

### B6. Code health

- **Misleading names.** `features::try_feature` and `try_sized` read as safe but aren't in a plugin run. `probe_size` is an identity stub.
- **Implicit global state.** `features::LOOSE` (an `AtomicBool`) sets the sketch mode for the whole run; it belongs in `Settings` or `Context`.
- **Untyped errors.** `Result<_, String>` everywhere, so "unsupported", "kernel refused" and "bug" can't be told apart by the caller.
- **About 25 threshold constants spread over five files** (`ANGLE_TOL`, `WALL_MEAN`, `WALL_SQUARE`, `MIN_*`, `MAX_FEATURES_*`, `SAMPLES`, the 25° patch angle, the 0.2° flatness, the 10·tol² sliver area). Each has a reason in DECISIONS.md, but there is no single place to read them.
- **Full scans per query.** `prism::cap_point` scans every triangle per call, `features::countersink` does so per hole, and `multi::build_trims`' `clear` scans every vertex per slab. Fine at 10k triangles, but costly at 500k.
- **`multi::build_trims` is about 200 lines of closures inside one function.** Its rules aren't unit-testable. The pure geometry belongs in `stlr-core`, with tests.
- **The plugin crate has 3 unit tests.** The behaviour of `multi`, `rounds` and `turned` is covered only by plugin tests and the golden set, which take minutes.
- **Small leftovers.** `rounds.rs` has an unused `let _ = h;`, and its `#[allow(clippy::too_many_arguments)]` sits in the middle of `cut_at`'s doc comment.

### B7. What works well and should be kept

- **The exact-vertex approach:** refits to STL vertices, snapping that keeps tangencies, shared values across touching slabs, levels snapped on world axes.
- **The parked probe**, the volume guard, the sliver filter, and placement by ray.
- **The check's design:** exact faces one way and the facet sag allowance the other. Extend it rather than replace it.
- **The golden harness:** frozen originals, portions, independent comparison, per-part results.
- **The recipe audit trail** saved in the design.
- **Fuzzing and hostile-file tests**, which keep the plugin from trapping on bad input.
- **The DECISIONS.md discipline.**

---

## Part C. Target architecture

### C1. Pipeline

```
STL ─► Mesh (weld) ─► Face model (E1) ─► Blend recognition (E2) ─► Sharp model (blends suppressed)
                        planes, cylinders,  fillets, chamfers,           │
                        cones, spheres,     corners, chains, order       ▼
                        tori, freeform;                           Feature recognition on the sharp model
                        edges convex/                              - extrusion stacks per direction, sections
                        concave/tangent                              from wall faces (E4)
                                                                   - turned profile from coaxial faces (E4)
                                                                   - holes and hole stacks on any axis (E7)
                                                                   - shells (E6), drafts (E5), ribs, slots,
                                                                     keyways, grooves, bosses on sides (E10)
                                                                   - patterns, mirror, symmetry (E8)
                                                                          │
                                                                          ▼
          ┌──────────────── Program (E14): ordered features, sketches, named parameters,
          │                 constraints, provenance (which STL faces each explains), confidence
          │                                         │                         ▲
          │                         Intent pass (E9): snap, name, constrain    │ agent edits
          │                                         ▼                         │ (build entry)
          │                 Builder: SolidCraft commands; every risky feature
          │                 through the safe-trial layer (E13)
          │                                         ▼
          │                 Check v2 (E12): exact distances to every surface type,
          │                 percentiles, share beyond, residual regions (missing/extra)
          │                                         ▼
          └── Residual loop (E11): region → candidate features → batch trials → keep best
                                   → prune → report (+ program saved in the design)
```

**Principles:**

1. **Faces first, sections second.** Use the STL's exact faces wherever they give the answer. Slice the mesh only for what faces can't give, such as freeform walls.
2. **Recognise on the sharp model; build blends last.** Blends are recognised once, suppressed for all other analysis, and built as Fillet or Chamfer features in the order the face graph implies.
3. **Every feature that can fail goes through the safe-trial layer.** Nothing is sent that could end the run.
4. **One builder for every route.** The analysers produce a Program and the builder executes it, so blends, patterns and naming work the same on extrusions, turned parts and several sides.
5. **The check is never loosened.** Agents and recipes change intent, not tolerance. A program edit that makes the part worse is reported as worse.
6. **The golden originals never change.** Parts are appended (Part G).

### C2. Core data structures (new; Rust, in `stlr-core`)

```rust
/// The STL as faces, edges and vertices (E1).
pub struct FaceModel { pub faces: Vec<Face>, pub edges: Vec<Edge>, pub corners: Vec<Corner> }
pub struct Face { pub id: u32, pub surface: Surface3, pub triangles: Vec<u32>, pub area: f64,
                  pub boundary: Vec<Vec<u32>> /* loops of edge ids */ }
pub enum Surface3 {
    Plane { point: V3, normal: V3 },
    Cylinder { origin: V3, axis: V3, radius: f64 },
    Cone { apex: V3, axis: V3, half_angle: f64 },
    Sphere { centre: V3, radius: f64 },
    Torus { centre: V3, axis: V3, major: f64, minor: f64 },
    Freeform,
}
pub struct Edge { pub id: u32, pub faces: [u32; 2], pub polyline: Vec<V3>,
                  pub kind: EdgeKind /* Convex, Concave, Tangent */, pub angle_deg: f64 }
pub struct Corner { pub point: V3, pub edges: Vec<u32> }

/// Blends (E2).
pub struct Blend { pub face: u32, pub kind: BlendKind, pub supports: [u32; 2],
                   pub sharp_edge: Vec<V3>, pub convex: bool }
pub enum BlendKind { Fillet { r: f64 }, VariableFillet { r0: f64, r1: f64 },
                     Chamfer { d1: f64, d2: f64 } }
pub struct BlendChain { pub blends: Vec<u32>, pub closed: bool, pub after: Vec<u32> /* chains built first */,
                        pub corners: Vec<CornerKind> /* Rolling, Setback(d), ChamferTriangle */ }
```

The Program's types (E14) live in `stlr-core` too, with `serde`, so the analysis, the builder, agents and tests share them.

---

## Part D. Roadmap

### D0. Priorities (2026-12-07)

**Next: measure the user's STLs by area, end refusals, then read every outline from the face model (WP2.1, WP2.2, WP2.4).** Fixing the sampled-section side route one STL at a time has stopped paying: the last round (decision 157) changed no result. This section overrides the priorities and the single-implementer order in D1 (decision 159).

**Assessment**

1. **The goldens no longer guide the work.** 75 of 80 match, and each of the five that don't needs a missing capability: a shell (enclosure-lid), outlines from faces (keyed-pulley), draft (drafted-boss), revolved cuts on prisms (hex-cone-chamfer), and fuel headroom plus side features (arch-rack). Tiers C and D, which would test those capabilities on known originals, aren't frozen yet.
2. **The user-STL measure misleads.** The share of vertices beyond tolerance overweights finely tessellated blends, and a reply lists only the 10 largest residual regions, so the total area off is never reported. By area the side-built STLs are much closer than their vertex shares say (table below). Dyson's move from 4.5% to 7.25% of vertices was mostly this effect: the X main side leaves 420 mm² off the STL against the Z side's 3,378 mm².
3. **WP8.1 has reached diminishing returns.** Decisions 152–157 patched how sections are sampled (fullest section, union of sections, bridged gaps, sliver spurs, grazing planes, empty runs). Four side-built STLs got closer, one got worse, and the last round changed nothing. What is left is stair-stepped curved walls (20mm, 18 DP, second_box's wall bands), blends SolidCraft refuses (Dyson, perno stond's corner rounds) and side features. Those are Phase 2, Phase 6 and kernel work; more fixes aimed at single STLs would tune the plugin to examples (decision 157).
4. **A run can still end with nothing, in three ways:** a refusal (14 places in the code), the fuel cap (arch-rack needs about 1.06e11 against the 1e11 cap; 20mm's Z side runs out), and a SolidCraft command refused outside a trial (tangency-labs/solidcraft#25682, unanswered since 2 Dec). Decision 157 makes ending all three the first job.
5. **The face model is done but little used.** WP1.1 reads the faces of 76 of 80 goldens, yet only the blends and the turned profile use it. The 2.5D and side routes still read sampled sections. Those are behind the patches in point 3, most of the host calls, and so most of the fuel pressure.
6. **The phase order had a knot.** Phase 7 (residual loop, P2) needs Phase 4 (Program, P3). And each route has its own builder (`rebuild.rs`, `features.rs`, `multi.rs`, `turned.rs`), so a new feature type such as draft or shell would be built into each. Phase 4 moves to P2, before Phase 6.
7. **SolidCraft 0.57.0** (6 Dec) includes PR #26521, the fix for #22139 (coplanar joins failing `certified_vertex_gaps`). It changes nothing measurable here: goldens and user STLs give the same results as on 0.56.0, and no user STL needed the loose-sketch retry on either version. Its fix covers a single displaced corner; 3 of 30 cases with every corner slightly off still fail (decision 158).

**User STLs by area** (SolidCraft 0.57.0; measured over every region since decision 160):

| STL | Route | Area beyond tolerance | Vertices beyond tolerance | Worst deviation (mm) |
|---|---|---|---|---|
| 20mm | sides | 8.5% (2,843 of 33,599 mm²) | 35.1% | 4.48 |
| second_box | sides | 7.4% (6,199 of 84,190 mm²) | 46.3% | 3.00 |
| 18 DP | sides | 6.1% (1,153 of 18,936 mm²) | 34.3% | 4.00 |
| perno stond | sides | 3.8% (57 of 1,487 mm²) | 37.9% | 0.86 |
| Dyson V7 wall mount | sides | 1.0% (421 of 41,846 mm²) | 7.2% | 0.89 |
| HYDRO_6_1 | turned | 0.7% (218 of 32,085 mm²) | 1.0% | 2.60 |
| HYDRO_4 | turned | 0% (single vertices only) | 0.2% | 0.50 |

**Priorities**

| # | Priority | Work | Size | Done when |
|---|---|---|---|---|
| 1 | P1 | **Done (decision 160).** **Measure by area.** Check v2 reports the total area beyond tolerance and its share of the STL's surface, over every region, not only the 10 listed; `tools/user_runs.py` and `golden/run.py` record it; the WP8.1 targets in D10 are restated by area. | S | The CSV and REPORT.md carry the area share; D10's targets are by area. |
| 2 | P1 | **Done (decision 161).** **No refusals** (decision 157). Every refusal becomes the best partial build, with notes on what is still wrong (where, what kind, how far off). A work budget stops trying improvements with headroom left under the fuel cap and keeps the best build so far. Commands SolidCraft may refuse run only as trials. | M | HYDRO_1, Nut, Nut3, drafted-boss and arch-rack each come back with a body and notes; no golden or user-STL run ends without a body; no golden gets worse. |
| 3 | P1 | **Paused (decision 164) until Phase 4:** native cut (162) and wall snapping (163) built and measured, both off; WP2.4 has almost no cases. **Outlines from faces** (WP2.1, WP2.2, WP2.4). Each slab's outline and each side's outline are traced from the wall faces; levels come from caps and blend supports; sampled sections stay as the fallback. | M + M + S | enclosure-lid's base is 80 × 50; keyed-pulley matches; the Dyson mount's "Z side not read" note is gone; 20mm's and 18 DP's curved walls are no longer stair steps; host calls and fuel per part are down (arch-rack under 0.8e11); the side-built STLs' area share drops; no golden regresses. |
| 4 | P2 | **Done (decision 165): 7 of 16 match.** **Golden tier C** (parts 81–96, G1) defined and frozen, before the feature work it measures. Can run alongside 1–3. | S–M | 16 parts frozen in `golden/originals`; their results in REPORT.md. |
| 5 | P2 | **Program and one builder** (WP4.1–4.3). WP4.1 done (decision 166); WP4.2 done as a refactor (decisions 167, 168: every feature through one builder, goldens and user STLs unchanged); next the coordinate lattice (measured), then WP4.3. | L | As D1's Phase 4 gate. |
| 6 | P2 | **New feature types, built through the Program:** draft (WP6.1), shell (WP6.2), hole stacks (counterbore, countersink, drill point: WP6.3 without threads), side features (WP6.4), turned features about tilted axes (HYDRO_1's branches). | L | drafted-boss and enclosure-lid match; tier C ≥ 75%; HYDRO_1 builds its branches. |
| 7 | P2 | **Residual loop** (WP7.1–7.3). | L | As D1's Phase 7 gate, measured by area. |
| 8 | P2 | **Blend order** R2–R7 (WP3.2); the turned route's leftovers (WP2.3: HYDRO_6_1's lugs and windows). | M | As in D5 and D4. |
| 9 | P2 | **Speed** (G5). | M | second_box under 120 s (450 s today); a golden part's median under 5 s. |
| 10 | P3 | `fit: reduce` (WP3.3); design intent (WP5); revolved cuts on prisms (WP6.5); the Dyson mount's refused blends; version 0.9.0 with a release zip; the loose-sketch retry, which no user STL needed on 0.56.0 or 0.57.0 (remove it once #22139 is closed). | – | – |
| 11 | P4 | Code health (WP0.5), the rest of WP1.3, threads (the rest of WP6.3), the report panel (WP8.2), leftovers in the verdict (WP8.3: the notes in item 2 cover most of it). | – | – |

**WP8.1 changes role:** no more fixes aimed at one STL. After each P1 or P2 item, all 12 user STLs are rerun and compared by area.

**Upstream:** if #25682 stays unanswered, a fix PR (the latch in craft-plugin-wasm's `State::fail`) would unblock shell and `model.mesh` trials; opening one is the user's call.

### D1. Phases

| Phase | Theme | Main work packages | Gate to pass |
|---|---|---|---|
| 0 | Foundations and quick wins | WP0.1–WP0.7 | ≥ 52/60; check v2 and metrics v2 in place; safe-trial decision made |
| 1 | Face model | WP1.1–WP1.3 | Face types from the STL equal the originals' on ≥ 55/60 |
| 2 | Exact sections and profiles from faces | WP2.1–WP2.4 | ≥ 54/60; rail-frame and keyed-pulley built as design trees; fewer host calls |
| 3 | Blends, including fillets and chamfers on one part | WP3.1–WP3.5 | ≥ 57/60; tier B ≥ 16/20; blends on every route |
| 4 | Program (feature IR) and one builder | WP4.1–WP4.3 | Goldens unchanged by the refactor; `build` takes a program; agent skill v2 |
| 5 | Design intent v2 | WP5.1–WP5.3 | Named dimensions ≥ 70% (from 40%); flex ±10% and ±25% pass on every match |
| 6 | New feature types | WP6.1–WP6.5 | drafted-boss and enclosure-lid match; tier C ≥ 75% |
| 7 | Residual loop, pruning, budget | WP7.1–WP7.3 | User STLs: vertices outside tolerance halved; no new failures |
| 8 | The user's STLs and the user interface | WP8.1–WP8.3 | Targets in WP8.1; a report panel |

**Dependencies:**
- Phase 1 needs nothing.
- Phases 2, 3 and 6 need phase 1. Phase 3's builder also needs WP0.2's safe trial.
- Phase 4 can start after phase 0, in parallel with phases 1–2. When it lands, phases 2, 3 and 6 emit Programs.
- Phase 7 needs phase 4, WP0.2 and WP0.3.

**Parallel tracks** for several agents:

| Track | Work |
|---|---|
| A, geometry | 1 → 2 → 3 recognition → 6 recognition |
| B, builder | WP0.2 → 4 → 3 builder → 7 |
| C, evaluation | WP0.3, WP0.4, golden tiers B–D |
| D, intent | 5, after WP4.1 |

**Order for a single implementer** (the original order, now superseded by D0): WP0.1 → WP0.2 → WP0.3 → WP0.4 → WP0.5 → WP0.6 → WP0.7 → WP1.1 → WP2.1 → WP3.1–3.3 → WP4 → WP2.2–2.4 → WP5 → WP6 → WP7 → WP8.

**Sizes:** S is about one session, M two or three, L four or more.

### D2. Phase 0: foundations and quick wins

**WP0.1 Try SolidCraft 0.53.0** (S, depends on nothing). **Done 2026-12-01:** see the progress log and decision 116.
- **Why:** 0.53.0 fixes fillet, chamfer and boolean cases of the kind behind 18 DP's swings, second_box's unconstrained sketches and 20mm's refusal.
- **Do:**
  1. Ask the user before downloading.
  2. Install the portable build next to 0.52.0 and check its checksums.
  3. Read its plugin notes, which mention one shared sandboxed script runtime, and confirm that WASM command plugins load unchanged.
  4. Build with `SOLIDCRAFT_CLI=<0.53 cli> ./build.sh --zip`.
  5. Run the golden set in portions and the user's STLs on both versions.
- **Done when:**
  - a per-part table for both versions is in FINDINGS.md;
  - a decision names the target version;
  - `build.sh` and `golden/run.py` default to it, and the manifest's runtime version is updated if needed.

**WP0.2 A safe trial for any feature: spikes** (M, depends on nothing). **Done 2026-12-01:** mechanism A, with `fit: "reduce"` for fillets, is safe. B is not: a failing `config.preview` ends the run. See decision 117 and `tools/probe/spikes/`.
- **Why:** without it, blends can't be tried, and the plugin stays conservative everywhere (B5).
- **Do:** with `crates/probe-plugin` and `tools/probe`, on synthetic parts only, test three mechanisms and record exactly what ends a run:
  - **A. Small size first, then try the real size in a copy.**
    1. Add the fillet or chamfer with its size from a parameter set to a small, safe value (`min(0.01 mm, r/50)`).
    2. Call `inspect.parameter_variants` with the real size.
    3. Set the parameter only if the copy is clean; delete the feature if not.
    4. Measure how often the small size itself fails on valid edges: a box, a slot, edges next to tiny faces, tangent chains.
  - **B. Suppressed, then previewed.**
    1. `timeline.add` with `suppressed: true`.
    2. `config.configure {features: [F]}`, then `config.row` with F unsuppressed.
    3. `config.preview`.
    4. Unsuppress in the real design only if the preview is clean, then remove the row and column.

    Confirm that `config.*` is allowed in a plugin manifest, and that a failing preview returns instead of ending the run.
  - **C. `fit: reduce`.** Fillets with `fit: reduce` and `radii_applied`: which refusals does it remove (radius too large), and which remain?
- **Done when:**
  - a decision records the mechanism chosen and its limits;
  - `features::try_feature` and `try_sized` are renamed so their names say what they guarantee;
  - an API sketch for E13 is agreed.

  If neither A nor B is safe, blends stay measured-only, and Phase 3 leans on `fit: reduce` and conservative grouping. Record that too.

**WP0.3 Check v2, part 1** (M, depends on nothing)
- **Why:** B4.
- **Do (E12):**
  - Exact distances to cones, spheres and tori from `model.faces`.
  - p50, p95 and p99 each way; the share of STL vertices beyond tolerance.
  - The top 10 **residual regions**: connected vertices beyond tolerance, each with:
    - its size, centroid and bounding box;
    - its largest deviation;
    - its sign: missing material (STL outside the rebuild) or extra (inside).
  - Put them in the reply and the report.
  - Keep the verdict's definition, and add the new numbers beside it.
- **Done when:** unit tests cover each surface's distance and the region clustering; the HYDRO_5 torus artifact is gone; the golden results are unchanged except for more accurate numbers.

**WP0.4 Metrics v2 and a harness for the user's STLs** (S, depends on WP0.3)
- **Do:**
  - `golden/run.py` records:
    - the share beyond tolerance and p95;
    - **tree similarity**: the plugin's feature kinds mapped to design kinds (`edge round` → fillet, `outline trim` → cut and so on), compared with `design.json`'s kinds (Jaccard index of the multisets);
    - named-dimension recall, counting named sketch dimensions too;
    - the share of sketches at 0 degrees of freedom;
    - flex pass rate;
    - whether the slab fallback was used.
  - REPORT.md gains those columns.
  - A new `tools/user_runs.py` runs a list of STL paths and appends one row per run to a CSV outside the repository. The user's files are never committed.
- **Done when:** both reports show the new columns, with today's baseline recorded in FINDINGS.md.

**WP0.5 Code health, part 1** (S, depends on nothing)
- **Do:**
  - Replace `features::LOOSE` with a field in `Settings`.
  - Add a typed error `PluginError::KernelRefused { command, detail }` where a refusal is recognisable, and keep strings for the rest.
  - Move the thresholds into `stlr-core/src/thresholds.rs`, each with its decision number.
  - Remove `probe_size`, or implement it per WP0.2.
  - Fix the `rounds.rs` leftovers.
  - Add a uniform-grid spatial index (`stlr-core/src/index.rs`) for vertex and triangle queries, and use it in `cap_point`, `countersink` and `build_trims`' `clear`.
- **Done when:** behaviour is unchanged (goldens identical) and clippy is clean.

**WP0.6 rail-frame's 26 mm feature tree** (S, depends on nothing)
- **Do:**
  1. Rebuild the golden with the slab fallback disabled for the run (a debug option, not shipped).
  2. Find which extrude or join is wrong, then fix it or log it as a decision.
  3. Add a plugin test from a smaller part with the same structure (walls with windows, joined by rails along X).
- **Done when:** rail-frame matches through `features`, not `slabs`.

**WP0.7 Blends on every route** (S–M, depends on WP0.2 succeeding)
- **Do:**
  - Build the several-sides and turned routes' main side with `rounds: true` and `fillets: true`, with every fillet and chamfer going through the safe trial.
  - Measure the user's STLs before and after. Their residuals are expected to fall a lot if blends are the main cause.
  - WP3 later replaces this with the general blend builder.
- **Done when:** user STL metrics are recorded, with no golden regression.

### D3. Phase 1: face model

**WP1.1 Face segmentation and surface fitting** (L)
- **Do:**
  - E1 in `stlr-core/src/faces.rs`, with fits in `stlr-core/src/fit3d.rs`.
  - A dev example, `examples/faces.rs`, that prints an STL's face graph.
- **Done when:**
  - unit tests pass on each surface type, tessellated with vertices staggered the way SolidCraft's exporter does, and with 1e-6 noise;
  - fuzz tests find no panic;
  - on the golden set, the distinct surfaces found in each STL equal the original body's (`model.faces` of `original.sc`: type and rounded parameters) on at least 55 of 60 parts, and every difference is explained.

**WP1.2 The face model in `analyse`** (S)
- **Do:** `analyse` reports faces by type, blends found (once WP3.1 exists), and candidate shells and drafts, for agents and debugging.

**WP1.3 Performance and memory** (S)
- **Done when:** 100,000 triangles segment in under 2 s natively, and 500,000 fit in the plugin's 128 MiB. Use flat arrays, as `mesh.rs` does.
- **If 128 MiB isn't enough:** raise the manifest's `limits.memory_mib` to 256 or 512 MiB. SolidCraft allows up to 4,096 MiB; the user approves the request at install, once per package version, and `tools/rebuild.py` already passes that approval. The ceiling for all plugins is Preferences › Plugins › "Max plugin memory (MiB)", or `max_memory_mib` in the CLI's `--plugin-limits` file. Measure first: a large request looks heavy-handed at install.

### D4. Phase 2: exact sections and profiles from faces

**WP2.1 2.5D sections from wall faces** (M)
- **Do:**
  - E4: each slab's outline is the trace of the wall faces spanning it. Lines come from planes and arcs from cylinders, chained through the face graph, with cap-edge blends ignored.
  - The result replaces `fit_curves_to_section` on the extrusions route and the main side.
  - The old reader stays as a fallback and as a cross-check in debug builds.
  - Levels come from caps and from blend supports (sharp levels).
- **Done when:** enclosure-lid's base is 80 × 50; no golden regresses; there are fewer host calls (record the time per part).

**WP2.2 Other sides from faces** (M)
- **Do:** each side's outline comes from its own walls, so sample heights and "fullest section" heuristics go. Openings are the side's concave wall loops, and additions and trims the differences between the outlines.
- **Done when:** keyed-pulley matches; cross-drilled, cable-clip and keyed-shaft still match; the Dyson mount's "the Z side was not read" note is gone.

**WP2.3 Turned profile from coaxial faces** (M)
- **Do:**
  - Each face turning about the axis gives an exact profile segment in (radius, height):
    - a coaxial cylinder gives a line at constant radius;
    - a plane square to the axis gives a line at constant height;
    - a coaxial cone gives a slanted line;
    - a coaxial torus or a sphere centred on the axis gives an arc.
  - The segments are chained through the face graph.
  - Faces that don't turn about the axis become secondary features (holes, lugs, flats, keyways).
  - The 8-angle vote stays as a fallback.
- **Done when:** every turned golden still matches, and HYDRO_5 stays within tolerance.

**WP2.4 Sharp levels** (S)
- **Do:** levels are taken from caps and from where blend supports would meet. A round's band no longer splits a slab.

### D5. Phase 3: blends, including fillets and chamfers on one part

**WP3.1 Blend recognition** (L, depends on WP1.1)
- **Do:** E2: fillets with rolling-ball radii, chamfers with setbacks or an angle, chains, corners, variable radii, convex and concave. Output BlendChains with supports and virtual sharp edges.
- **Done when:** on goldens 51–60, chamfered-cube, filleted-cube, enclosure-lid and the turned parts, every blend in `build.json` is found with the right kind and size within 1 µm. Tests use synthetic meshes.

**WP3.2 Blend order** (M, depends on WP3.1)
- **Do:** E3's rules R1–R7 build a dependency graph. Where it's ambiguous, both orders are tried through safe trials.
- **Done when:** tier B parts whose topology differs by order are each built in the right order.

**WP3.3 Blend builder** (L, depends on WP3.1, WP3.2 and WP0.2)
- **Do (E3):**
  - Map each chain to the rebuilt body's edges after each step.
  - Group the edges into features.
  - Choose `tangent_chain`, `corner`, `setbacks`, `distance2`/`angle`/`flip` and `type: variable`.
  - Work down a fallback ladder when a trial fails.
  - Record provenance.
- **Replaces** `rounds.rs` and the fillet half of `recipe.rs` (outline-corner fillets become part of the same mechanism).

**WP3.4 One blend builder on every route** (S, depends on WP3.3)
- **Do:** the turned and several-sides routes use it. Turned profiles drop their chamfers into features where E3's rules say so.

**WP3.5 Golden tier B: 20 blend parts** (M, can start at once)
- **Do:** define the parts in G1 tier B, check them with `check_parts.py`, and freeze them as parts 61–80.
- **Done when:** frozen and run once. Targets after WP3.3: filleted-cube, chamfered-cube, round-top-plate and rounded-slot match, and tier B ≥ 16/20.

### D6. Phase 4: Program and one builder

**WP4.1 The Program schema** (M)
- **Do:** `stl-rebuild.program/1` (E14) as Rust types with `serde` in `stlr-core/src/program.rs`. Every feature the plugin makes today has a Program form: extrude, pocket, hole with pattern, fillet, chamfer, revolve, partial revolve, side extrude, trim.
- **Done when:** a JSON schema is written and round-trip tests pass.

**WP4.2 The builder executes Programs** (L)
- **Do:**
  - `rebuild.rs`, `features.rs`, `multi.rs` and `turned.rs` produce Programs, and one builder (`stlr-plugin/src/builder.rs`) executes them.
  - It records which SolidCraft feature and parameter came from which Program feature.
  - It keeps one coordinate lattice across all features: every value snapped or anchored once, globally, so touching faces from different features share numbers exactly (the main defence against #22139-type refusals).
- **Done when:** this is a pure refactor and the golden results are identical.
- **Status (decisions 167, 168):** done as a refactor: the routes plan Program features and `builder.rs` makes every one of them, keeping a log of what it made; goldens 96 of 96 and user STLs 12 of 12 identical. The coordinate lattice changes numbers, so it is measured as a change of its own before WP4.3.

**WP4.3 Programs in the entries and the agent skill** (M)
- **Do:**
  - `analyse` returns candidate Programs. `build` accepts a Program, and still accepts `recipe/1`.
  - The Program is saved in the design.
  - The skill and the Assistant prompt (`agent/`) explain the Program edits an agent may make: change a kind or size, drop a feature, add one for a residual region, set symmetry, rename. They also say how to compare checks.
- **Done when:** the agent trial is repeated with Program edits on 5 parts, with each edit's effect on the check recorded.

### D7. Phase 5: design intent v2

**WP5.1 Named sketch dimensions and constraints** (L)
- **Do:** E9: datum choice, dimension roles, names, symmetry, equal constraints, and parameter sharing.
- **Done when:** named-dimension recall on the golden set is ≥ 70% (from 40%); every sketch is at 0 degrees of freedom; flex at ±10% and ±25% passes on every matching part.

**WP5.2 Patterns, mirror and standard holes** (M)
- **Do:** E8 and E7's sizing: patterns of any feature, including partial circular ones; mirror; ISO 273 clearance holes with their fit; tap drills when threads are present.

**WP5.3 Snap policy v2** (S)
- **Do:** a value may move to the coarsest preferred value (1, 0.5, then 0.1 mm) beyond the current tenth of the tolerance, but only if the **whole** rebuild's check stays within tolerance. Each snap is logged in the reply.

### D8. Phase 6: new feature types

| WP | Feature | Spec | Done when |
|---|---|---|---|
| WP6.1 (M) | Draft and taper | E5 | drafted-boss matches; tier C draft parts match |
| WP6.2 (M) | Shell | E6 | enclosure-lid matches; inner rounds aren't built twice |
| WP6.3 (M) | Hole stacks on any axis, drill points, threads | E7 | tier C hole parts match; a modelled M10 thread is recognised |
| WP6.4 (L) | Face-graph features: slots, keyways, steps, grooves, ribs, bosses on side faces | E10 | arch-rack matches; tier C ≥ 75% |
| WP6.5 (stretch) | Revolved cuts on prisms (a hex nut's cone chamfer), sweeps and pipes | E10 | tier D stretch parts |

### D9. Phase 7: residual loop

- **WP7.1 (L) Candidates from residual regions** (E11):
  - Generate candidate features for each region and try up to 12 at a time in one `inspect.parameter_variants` call.
  - Keep the best and repeat until nothing improves or the budget runs out.
- **WP7.2 (M) Pruning:**
  - Drop each feature whose removal doesn't make the check worse.
  - Merge adjacent extrudes with the same outline.
  - Fold duplicate parameters.
- **WP7.3 (M) Budget and Continue:**
  - A wall-clock budget field.
  - Cancel keeps the best so far.
  - The search state is saved in the design, and a `continue` entry resumes it.

### D10. Phase 8: the user's STLs and the interface

- **WP8.1 (M) The user's STLs:**
  - Profile each one's residual regions with check v2, and classify them: blend, side feature, text, freeform, kernel refusal.
  - Fix what the phases above should cover, and document the rest.
  - Targets, by area since 2026-12-07 (decision 159). The share of vertices beyond tolerance overweights finely tessellated blends, so it is reported but no longer a target.

    | STL | Area of the STL's surface beyond tolerance | Worst deviation |
    |---|---|---|
    | Built from several sides (perno stond, Dyson, 18 DP, second_box, 20mm) | < 2% | < 1 mm |
    | Turned (HYDRO_4, HYDRO_5, HYDRO_6_1) | < 0.5% | < 1 mm |
    | Refused today (HYDRO_1, Nut, Nut3) | A body and notes (D0 item 2) | – |

    The vertex targets they replace were perno stond < 10%, Dyson < 5%, 18 DP < 15%, second_box < 20%, and 20mm builds.
- **WP8.2 (M) Report panel:** a docked panel (0.53.0's UI-kit tree panels) showing:
  - the verdict, residual regions (click to view) and features with their provenance;
  - the flex results;
  - buttons to rebuild with a different choice.
- **WP8.3 (S) Leftovers:**
  - Freeform and text regions stay in the hidden reference body and are listed with their area and location.
  - An option to leave them out of the verdict, clearly labelled: the verdict then reads "within tolerance except N listed regions", never plain "within tolerance".

---

## Part E. Component specifications

Each component has four parts:
- **Detect:** what in the STL identifies it.
- **Model:** how it's represented.
- **Generate:** the SolidCraft commands that build it.
- **Verify:** how it's tested.

All algorithms must be written from first principles or from published papers. No code from other CAD tools; see Part H.

### E1. Face model

- **Detect:**
  1. **Flat faces:** reuse `segment.rs`'s flat regions (coplanar within 0.2°).
  2. **Curved faces:** within each smooth patch, grow faces by fitting.
     - Seed at the largest unlabelled triangle and fit candidate surfaces to its neighbourhood's **vertices**. Vertices are exact on a CAD STL; facet normals lean by the chord angle.
     - Grow breadth-first while each new triangle's three vertices lie within ε of the surface. Refit each time the face doubles.
     - ε = max(2e-5 × the part's diagonal, 1e-4 mm), so float32 noise passes and a real change of surface does not.
     - Prefer the simplest surface that fits: plane, then cylinder or sphere, then cone, then torus.
  3. **Merge** adjacent faces on the same surface (parameters within ε). Exporters split periodic faces.
  4. **Freeform:** whatever is left is grouped into connected faces marked `Freeform`.
  5. **Edges** are the boundaries between faces, each with its polyline, angle and kind:
     - `Tangent` under 2°;
     - otherwise `Convex` or `Concave`, judged by whether the outward normals turn away from or towards each other across the edge.
  6. **Corners** are points where three or more faces meet.
- **Surface fits:**

  | Surface | Fit |
  |---|---|
  | Plane | Least squares on the vertices. |
  | Cylinder | Axis: the least eigenvector of Σ a·n nᵀ, as `prism::cylinder_axes` does. Then a circle fit of the vertices projected square to the axis (Kåsa, then geometric Gauss–Newton), then a joint refinement. |
  | Cone | Its unit normals lie on a circle of the unit sphere. A plane fitted to the normals gives the axis (the plane's normal) and the half angle (from its offset). The apex and the axis position come from a line fit in the (radius, height) half-plane. |
  | Sphere | Algebraic least squares, then geometric refinement. |
  | Torus | Axis: the distinct eigenvector of the normals' scatter. Its position: the point nearest all normal lines. Then a circle fit in the (radius, height) half-plane gives the major and minor radii. |

  Reject any fit whose largest vertex residual exceeds ε.
- **Model:** `FaceModel` (C2).
- **Generate:** nothing directly. E2–E12 use it.
- **Verify:**
  - Synthetic meshes of each surface, staggered and noised.
  - Blends between planes, between a plane and a cylinder, and three blends at a corner.
  - Golden face-type agreement (WP1.1).
  - Fuzz: no panic, bounded time.

### E2. Blend recognition

- **Detect a fillet face:**
  - It is a cylinder, torus or sphere (or freeform, for variable radii).
  - It is a strip: long along one direction, narrow across it.
  - It is **tangent** to both faces along its long sides; those are its supports.
  - Its radius is small next to them. A boss's wall is a cylinder tangent to nothing along its length.
- **Measure a fillet** by rolling ball:
  1. Sample stations along the strip.
  2. At each, take the face's vertices in a thin slab square to the strip and fit a circle. Its radius is r(s), and the circle must be tangent to both supports within ε.
  3. r constant within ε gives a constant radius. r linear in s gives `VariableFillet(r0, r1)`. Anything else is reported as a residual, not guessed.
  4. On a torus face, r is the minor radius, cross-checked by the stations.
- **Detect a chamfer face:**
  - It is a plane or cone strip, meeting both supports at a **non-tangent** angle, with its two long edges lying on the supports.
  - Measure d1 and d2 as the distances from the virtual sharp edge along each support. Equal values give `distance`. Unequal values give `distance` and `distance2` (or `angle` when atan(d2/d1) is a round angle such as 30° or 60°).
  - SolidCraft's first face is "the one facing up most"; use `flip` to match.
- **Virtual sharp edge:** the intersection of the two supports, trimmed to the blend's extent.

  | Supports | Intersection |
  |---|---|
  | Plane and plane | A line |
  | Plane and cylinder (axis in the plane) | A line |
  | Plane and cylinder (axis square to the plane) | A circle |
  | Plane and coaxial cone | A circle |
  | Anything else | A traced polyline |
- **Chains:** blends joined end to end through tangent edges, with equal kind and size, form a `BlendChain` (closed when it loops).
- **Corners** where three or more chains meet:
  - a sphere patch of the same radius is `Rolling`;
  - a freeform patch starting at a distance d along each edge is `Setback(d)`;
  - a small planar triangle between three chamfers is `ChamferTriangle`.
- **Made by another feature:** blends that are offsets of outer blends by a shell's thickness are marked as made by the shell (E6). Identical blends on each copy of a patterned feature are marked as part of the pattern (E8).
- **Model:** `Blend`, `BlendChain` (C2). The sharp model is the face model with blend faces removed and supports extended to their sharp edges. The section readers (E4) and recognisers (E5–E10) use it.
- **Verify:** see WP3.1, including the mixed cases in Part F.

### E3. Blend building, with fillets and chamfers on the same part

**Order rules.** These build the dependency graph between chains; a chain is built after everything it depends on.

| Rule | Situation | Order |
|---|---|---|
| R1, support | Chain B's support face is a face of chain A. A round over the top edge of a part whose vertical edges are rounded rides on those rounds (golden round-top-plate). | A before B |
| R2, wrap-around | Chain B contains cone or torus pieces coaxial with chain A's cylinders. A chamfer or round that runs round a filleted corner. | A before B |
| R3, end trimming | Chains A and B end at the same corner, and A's face is bounded there by B's surface (A ends on B). | A before B |
| R4, shared corner | Chains meeting in a `Rolling` or `Setback` corner were made together. | One feature (same size), or the same order level with `corner` and `setbacks` |
| R5, shell and draft | Draft before blends. Outside blends before the shell (the shell offsets them). Blends made by the shell are not built. Blends inside after the shell. | As stated |
| R6, holes, pockets, patterns | A hole's or pocket's rim blends come after the hole or pocket. Blends identical on every copy of a pattern are patterned with the feature (`features: [boss, foot fillet]`), unless the pattern was made first and blended after (blends then differ at copies touching each other). | As stated |
| R7, ambiguity | When the rules leave an order open and the outcomes differ. | Try both through safe trials, and keep the lower residual |

**Edge mapping.**
1. After building the sharp body, and again after each blend feature, call `model.edges`.
2. Match each virtual sharp edge to the rebuilt edges lying along it: the middle within tolerance of the curve, and the ends on it. One virtual edge may be several rebuilt edges.
3. Pick by middle points. Never by indexes, which change.

**Grouping.**
- One feature per kind and size at each order level, as a designer would ("Fillet R2: 12 edges").
- `tangent_chain: true` only when the rebuild's tangent chain from a picked edge is exactly the STL chain's edge set. Otherwise false, with every edge picked.

**Options.**
- `corner: rolling` (the default) for sphere corners.
- `corner: g2` with `setbacks` for setback corners.
- Chamfers: `distance2` or `angle`, with `flip` to choose the first face.
- `type: variable` with `radius`, `radius2` and `start` for variable fillets.

**Fallback ladder**, each step through the safe trial:
1. The feature as grouped.
2. The same with `fit: reduce`. Accept only if every `radii_applied` is within tolerance of the measured radius; otherwise the edge stays a residual.
3. Split the group by chain.
4. Split by edge.
5. Leave the edge sharp, with a note naming it and its measured size.

**Generate.** Example: the cover block of F1.

```json
{"command": "solid.fillet",  "params": {"body": "Cover", "edges": [[-40,-25,10],[40,-25,10],[40,25,10],[-40,25,10]], "radius": "corner_radius", "tangent_chain": false}}
{"command": "solid.chamfer", "params": {"body": "Cover", "edges": [[0,-25,20]], "distance": "top_chamfer", "tangent_chain": true}}
{"command": "solid.fillet",  "params": {"body": "Cover", "edges": [[0,-25,0]], "radius": "bottom_round", "tangent_chain": true}}
```

**Verify:** tier B (G1), and Part F's F1 as a golden part.

### E4. Sections and profiles from faces

- **2.5D, for direction d:**
  1. The walls are the faces whose surface is a plane parallel to d or a cylinder with axis d. Sloped walls are E5's.
  2. Each wall traces a line or circle in the sketch frame.
  3. Its height range along d comes from its vertices. Where it ends at a cap-edge blend, the range extends to that blend's other support, the cap's level (the sharp level).
  4. A slab's outline is the walls spanning it, trimmed and chained through the face graph:
     - wall–wall edges are corners;
     - vertical fillets are arcs between their supports, which `remove_fillets` turns into Fillet features as now;
     - vertical chamfers are short lines between their supports, marked for E3 as chamfer chains on vertical edges.
  5. Faces that aren't walls of d (a cross hole, another side's slot) don't affect the outline at all.
  6. The result is `SlabSection` loops, fed to `recipe::build` unchanged.
- **Turned, about axis a:** the faces turning about a give exact (radius, height) segments (WP2.3). They are chained in order, and the half profile is closed along the axis.
- **Generate:** no new commands. The same sketches, from exact numbers, with no `fit_curves_to_section` calls.
- **Verify:** for every golden part, the outline from faces equals the sharp model's true outline (from `build.json`'s dimensions) within 1 µm. In debug builds, compare it with the slice reader.

### E5. Draft and taper

- **Detect:**
  - Planar faces whose normal n meets d at a constant angle: n·d = ±sin α, the same α for a set of faces around an outline.
  - Cones coaxial with an axis parallel to d, with half angle α.
  - The neutral level is where the outline equals the sketch's, usually the base cap.
  - `prism::kind` must return `Draft(α)` for such patches instead of "neither".
- **Generate:**
  - When a whole extrude's outline is drafted uniformly: `solid.extrude` with `taper` (sign by direction), or `taper` and `taper2` for two sides.
  - When some faces are drafted: build straight, then `solid.draft {faces, angle, neutral: {origin, normal}, pull}`.
  - Draft before blends (E3, R5).
- **Verify:** drafted-boss, and tier C drafted parts (a drafted pocket, a drafted boss with a hole, a box with 2° walls and a floor fillet).

### E6. Shell

- **Detect:**
  - For each outer face, look for an inside offset at the same distance t: a parallel plane facing the other way, a coaxial cylinder at r ± t, a torus with minor radius ± t, a concentric sphere.
  - If at least 80% of the outer area has offsets at one t, it's a shell.
  - Outer faces with no offset are the **opening**, the removed faces.
  - Inner faces that are offsets, including inner rounds, are made by the shell.
  - What's left inside (bosses, ribs) is a feature after the shell.
- **Generate:**
  1. The outer solid, with its outside blends.
  2. `solid.shell {faces: [a point on each opening face], thickness: "wall_thickness", direction: "inside"}`.
  3. The inner features: bosses as extrudes from the inside face, holes, ribs.
- **Verify:** enclosure-lid; tier C shelled box variants.

### E7. Holes v2 and threads

- **Detect:** a concave cylinder on any axis, through the face model rather than slabs. Then its **stack**, the coaxial faces in order from the mouth:

  | Faces at the mouth or bottom | Hole |
  |---|---|
  | A cone (82°, 90°, 100° or 120°) at the mouth | Countersink |
  | A larger cylinder, then a flat annulus | Counterbore |
  | A cone at the bottom (118° or 120°) | Drilled blind hole (`tip_angle`) |
  | A flat bottom | Blind |
  | Open at both ends | Through |

  The start face is found with a ray (`onto_surface`, already in place).
- **Standard sizes:**
  - A diameter equal to an ISO 273 clearance (fine, normal or loose) for an M size becomes `clearance: "Mx"` with that fit.
  - A counterbore matching an ISO 4762 head becomes `head: "ISO 4762"`.
  - A tap-drill diameter is only a suggestion in the reply ("may be an M8 tapped hole"), never built as a thread unless threads are seen.
- **Threads:**
  - **Detect:** a near-cylindrical region whose vertices' radius oscillates between a minor and a major diameter, with period p along the axis (helical faces).
  - **Generate:**
    - external: build the plain cylinder at the major diameter, then `solid.thread {face, designation: "M10x1.5", modeled: true}`;
    - internal: `solid.hole {thread: "M10", modeled: true}`.
- **Verify:** tier C hole parts.

### E8. Patterns, mirror and symmetry

- **Detect:**
  - Group congruent Program features: same kind, the same sketch loop up to a rigid transform, the same depth and start type.
  - Lattices of translations give a linear or 2D pattern, including slanted directions.
  - Rotations about one axis give a circular pattern: `count`, plus `angle` for a partial arc ("partial arcs include both ends").
  - Pairs related by a reflection give a mirror. Symmetry planes of the whole part, found by mapping faces onto faces under reflection, make sketches symmetric (E9) and pair features for `solid.mirror`.
- **Generate:**
  - `solid.pattern.rectangular {features, dir1, count1, spacing1, dir2?, count2?, spacing2?}`.
  - `solid.pattern.circular {features, axis: {origin, dir}, count, angle?}`.
  - `solid.mirror {features, plane}`.
- **Verify:** tier C patterned slots and bosses, a partial bolt circle, a mirror-symmetric bracket. The goldens' patterned holes must stay patterned.

### E9. Sketch intent v2

- **Datum:**
  - Put the sketch's origin where the designer probably did: on the part's symmetry axes when it has them, else at a corner of the base outline, else the world origin.
  - Constrain the outline to it (coincident or symmetric).
- **Dimension roles:**

  | Role | Dimensioned as |
  |---|---|
  | Overall | The outline's length and width (`<feature>_length`, `<feature>_width`). |
  | Openings | Width and length, position from the datum edges. |
  | Round edges | Radii, unless they are Fillet features. |
  | Slanted lines | Angles. |
  | Walls | Thickness, for pairs of parallel lines bounding a wall. |
  | Hole positions | From datum edges, or the pattern's first hole. |
- **Constraints:** equal lengths and radii; symmetry about the datum axes when the outline is symmetric; concentric arcs.
- **Names:**
  - Create named parameters as dimensions are added (`sketch.dimension {value: "plate_length = 80"}`), or rename SolidCraft's `dN` parameters afterwards (`parameters.rename`).
  - Equal values with the same role share one parameter, through `=` expressions.
- **Keep:** degrees of freedom at 0 (`sketch.solve`), and the flex test at ±10% and ±25%.
- **Verify:** named-dimension recall (WP0.4's metric) against each golden's `design.json`.

### E10. Face-graph features

Work on the faces the main reading leaves unexplained, grouped into connected sets. Each group is matched against patterns on the attributed adjacency graph (faces as nodes, edges labelled convex, concave or tangent):

| Pattern in the face graph | Feature | Built with |
|---|---|---|
| Two parallel planar walls facing each other, a floor between them with concave edges, open at one or both ends, rounded ends optional | Slot or keyway | A sketch on the face it opens from; extrude cut to the floor (`distance`, or `to` the floor) |
| A wall and a floor, open at the sides | Step | Extrude cut from the side |
| A ring of coaxial concave faces on a turned part (rectangular or round section) | Groove: O-ring, circlip | In the revolve profile, or a revolve cut |
| A thin slab between two parallel planes, joined by concave edges | Rib or web | `solid.rib {sketch, curves, thickness, depth}`, or an extrude of the rib's outline |
| A convex cylinder with a cap on a face that isn't a cap of the main direction | Boss on a side | Extrude join from that face (sketch on it), through the safe trial |
| A cone cutting a prism's top edges (a hex nut's chamfer) | Revolved cut | `solid.revolve` cut of a triangle about the axis |
| Many small faces on a planar face | Text or embossing | Not built. Reported as a leftover (WP8.3) |

- **Verify:** tier C slot, keyway, step, rib and groove parts; arch-rack's rails ending in posts (a bar along X ending on the posts' cylinders: extrude `to` the cylinder face, with `extend_to_face`).

### E11. Residual loop and pruning

- **Input:** check v2's residual regions, each with:
  - its sign: missing material (the STL outside the rebuild) or extra;
  - its dominant face types from E1;
  - its area and largest deviation.
- **Candidates per region:**

  | Region | Candidates |
  |---|---|
  | Missing material on a convex patch | An addition from the region's dominant normal, or a boss |
  | Extra material | A pocket, trim or hole from the dominant normal of the STL faces under it |
  | A blend band | The measured fillet or chamfer (E2) |
  | Freeform or text | None (a leftover) |
- **Trials:**
  - Each candidate becomes a Program feature, parked or sized per E13.
  - Batch up to 12 candidates per `inspect.parameter_variants` call.
  - Score each one: share beyond tolerance, then mean deviation, then the volume guard.
  - Keep the best that improves the score, and repeat until nothing improves or the budget is spent.
- **Pruning:**
  1. For each feature, a variant with it removed: a sized feature set back to its tiny size, a parked feature moved away. Not by configurations: `config.preview` of a failing row ends the run (decision 117).
  2. Drop the feature if the score doesn't get worse.
  3. Merge adjacent extrudes with the same outline, and fold parameters with equal values and roles.
- **Verify:** planted faults:
  - a missing boss;
  - an extra pocket;
  - a blend left sharp.

  Each must be found and fixed, or reported, by the loop.

### E12. Check v2

- **Exact surfaces:** plane, cylinder, cone, sphere and torus from `model.faces`. Only splines and "other" faces use the mesh with the chord allowance, and the reply counts how many points were measured that way.
- **Statistics each way:** max, mean, p50, p95, p99, and the count and share beyond tolerance.
- **Residual regions:**
  1. Cluster the STL vertices beyond tolerance through the mesh's edge adjacency.
  2. For each region, record: vertex count, area, centroid, bounding box, largest deviation and where it is, the faces it lies on (E1, when available), and its **sign**.
  3. The sign comes from (STL point − nearest rebuilt point) · the rebuilt face's outward normal. Where that is unclear, use `inspect.classify_points`, up to 256 points per call.
- **Volume:** reported with the expected faceting bias (each curved face's chord sag), so a difference beyond it is flagged.
- **Verdict:** unchanged: both maxima within tolerance. The new numbers sit beside it, and the leftovers option (WP8.3) is labelled separately.
- **Verify:** unit tests for each surface type's distance and projection, for the clustering, and for the sign.

### E13. The safe-trial layer

One API used by every builder:

```rust
pub enum Trial { Kept { volume_delta: f64 }, Refused { error: String } }
pub enum How {
    Parked { offset_param: String },                   // decision 89: sketch-based extrude/cut
    Sized { size_param: String, safe: f64, real: f64 }, // WP0.2 mechanism A (decision 117): fillet, chamfer; shell, draft to be tested
}
pub fn trial(def: Value, how: How) -> Result<Trial, String>;
pub fn trials(batch: Vec<(Value, How)>) -> Result<Vec<Trial>, String>; // up to 12 per variants call
```

**Rules:**
- No feature is added to the design except through `trial`.
- Base extrudes count as safe only after validating their sketch's profile (closed, unambiguous, not a sliver).
- After a `Refused`, the design must be exactly as before: the feature, its sketch and its parameters are deleted.
- Each refusal is logged with its error, in the notes and in the Program's provenance.

### E14. Program, entries and agent workflow v2

**Schema `stl-rebuild.program/1`:**

```json
{
  "schema": "stl-rebuild.program/1",
  "units": "mm",
  "body_name": "Cover",
  "parameters": [
    {"name": "plate_length", "value": 80, "role": "outline.length", "comment": ""},
    {"name": "corner_radius", "value": 6, "role": "fillet.radius"}
  ],
  "features": [
    {"id": "f1", "kind": "extrude", "name": "Base",
     "sketch": {"plane": {"world": "XY", "offset": 0},
                "loops": [[{"line": [[0, 0], [80, 0]]}, "..."]],
                "dimensions": [{"name": "plate_length", "type": "length", "curve": 0}],
                "constraints": [{"symmetric": ["l1", "l3"], "about": "y_axis"}]},
     "extent": {"distance": "plate_height", "direction": "positive"}, "operation": "new",
     "explains": {"faces": [1, 2, 3, 4, 5, 6], "area_mm2": 9400.0}, "confidence": 1.0},
    {"id": "f2", "kind": "fillet", "after": ["f1"],
     "edges": [{"sharp_edge": [[0, 0, 0], [0, 0, 20]]}],
     "radius": "corner_radius", "tangent_chain": false, "corner": "rolling"}
  ],
  "leftovers": [{"region": 3, "kind": "text", "area_mm2": 42.0}]
}
```

**Rules:**
- Edges and faces are referred to by geometry (sharp-edge endpoints, points on faces), resolved at build time. Never by SolidCraft indexes or names.
- `analyse` returns candidate Programs. `build` takes a Program or a `recipe/1`. The last Program is saved in the design (`storage@0.1`).
- **Agent workflow v2:**
  1. analyse;
  2. choose;
  3. build;
  4. read the check's residual regions;
  5. edit the Program: change a kind or size, drop or add a feature, set symmetry, rename;
  6. build again;
  7. compare checks, reporting both;
  8. name.

  The check stays the user's tolerance, and an edit that makes the part worse is reported as worse.

---

## Part F. Worked examples

### F1. A cover block with fillets and chamfers on the same part

**The part:** an 80 × 50 × 20 block.
- Vertical edges R6.
- The top outline chamfered 1.5, running round the R6 corners.
- The bottom outline rounded R1.
- Four Ø6.6 through holes on a 60 × 30 grid, each top edge chamfered 0.5.

**What the face model shows:**

| Faces | Meaning |
|---|---|
| 1 top and 1 bottom plane | Caps |
| 4 side planes, each narrowed at both ends | Walls |
| 4 vertical cylinders R6, tangent to the side planes | Fillets on the vertical edges |
| Top band: 4 planes at 45° and 4 cone pieces coaxial with the R6 cylinders, one tangent loop, meeting the walls and the top at an angle | One chamfer chain, 1.5 × 1.5. Its cones wrap the R6 fillets (R2), so the R6 fillets came first. |
| Bottom band: 4 cylinders R1 and 4 torus pieces round the R6 axes | One fillet chain, also after the R6 fillets |
| 4 cylinders R3.3 open at both ends | Through holes. Their centres form a 2 × 2 grid. |
| A small 45° cone at each hole's top, 0.5 wide | A chamfer, not a countersink: much narrower than the hole, so the size rule says chamfer |

**The Program,** in order (the order follows E3's rules):
1. Base: a rectangle 80 × 50, symmetric about the origin; extrude 20. Parameters `plate_length`, `plate_width`, `plate_height`.
2. Fillet R6 on the 4 vertical edges (`corner_radius`).
3. Hole Ø6.6 through from the top, then a 2 × 2 rectangular pattern, 60 × 30 (`hole_diameter`, `hole_pitch_x`, `hole_pitch_y`). Ø6.6 is ISO 273's normal clearance for M6, so it becomes `clearance: "M6", fit: "normal"`.
4. Chamfer 1.5 on the top outline (`top_chamfer`): one pick, `tangent_chain: true`.
5. Fillet R1 on the bottom outline (`bottom_round`): one pick, `tangent_chain: true`.
6. Chamfer 0.5 on the 4 holes' top edges (`hole_chamfer`).

Steps 4 and 5 depend on 2. Step 6 depends on 3. Steps 4–6 are independent of each other.

**Commands.** Each runs through a safe trial. Picks are re-read from `model.edges` after each step:

```json
{"command": "solid.box", "params": {"length": "plate_length", "width": "plate_width", "height": "plate_height", "corner": [-40, -25, 0], "body_name": "Cover"}}
{"command": "solid.fillet", "params": {"body": "Cover", "edges": [[-40,-25,10],[40,-25,10],[40,25,10],[-40,25,10]], "radius": "corner_radius", "tangent_chain": false}}
{"command": "solid.hole", "params": {"position": [-30,-15,20], "clearance": "M6", "fit": "normal", "targets": ["Cover"]}}
{"command": "solid.pattern.rectangular", "params": {"features": ["Hole1"], "dir1": [1,0,0], "count1": 2, "spacing1": "hole_pitch_x", "dir2": [0,1,0], "count2": 2, "spacing2": "hole_pitch_y"}}
{"command": "solid.chamfer", "params": {"body": "Cover", "edges": [[0,-25,20]], "distance": "top_chamfer", "tangent_chain": true}}
{"command": "solid.fillet", "params": {"body": "Cover", "edges": [[0,-25,0]], "radius": "bottom_round", "tangent_chain": true}}
{"command": "solid.chamfer", "params": {"body": "Cover", "edges": [[-26.7,-15,20],[33.3,-15,20],[-26.7,15,20],[33.3,15,20]], "distance": "hole_chamfer", "tangent_chain": false}}
```

(The base would really be a sketch with an extrude, as the plugin builds it. `solid.box` keeps the example short.)

**What would tell the other order:** had the chamfer been made before the R6 fillets, the STL would have mitred chamfer corners (no cones), and the R6 cylinders would end on the chamfer planes. R3 then puts the chamfer first. The golden tier B includes both versions (B1 and B2).

### F2. A drafted, shelled enclosure with bosses

**The part:**
- 100 × 60 × 30 outside, open at the bottom.
- Side walls drafted 2° (outward towards the base); outside vertical edges R5; top edges R3.
- Shelled 2 mm.
- Four Ø7 screw bosses inside with Ø2.5 × 10 holes; R1 at the bosses' feet.

**What the face model shows:**
- Drafted planes and cones at 2° to Z: a draft (E5).
- Outside blends R5 and R3: E2. Inside blends of R3 and R1, the outside ones offset by 2: made by the shell.
- Offset pairs at t = 2 over 95% of the outer area: a shell (E6), with the bottom face as the opening.
- Four coaxial cylinder stacks inside: bosses (E10) with blind holes (E7).
- R1 tori at the boss feet: fillets after the bosses.

**The Program:**
1. Base: an extrude of 30 with a 2° taper (one taper for the whole outline).
2. Fillet R5 on the vertical edges, then R3 on the top edges (R1).
3. Shell 2 mm, removing the bottom face.
4. Bosses: extrude Ø7 from the inside top face down to the base plane.
5. Holes Ø2.5 × 10 on the bosses, as a 2 × 2 pattern.
6. Fillet R1 at the bosses' feet, patterned with the bosses (R6).

**Pitfalls:**
- Building the inner R3 and R1 as separate features doubles them, and the shell then fails or leaves slivers.
- Draft after the fillets changes the radii. R5 says draft first.

### F3. A flange: turned, with holes, a groove and blends

**The part:**
- A hub Ø40 × 30 and a flange Ø120 × 12, a Ø25 bore with a 6 mm keyway.
- An O-ring groove in the flange face.
- C1 chamfers on the outer edges, R2 at the hub–flange junction.
- Six Ø9 holes, counterbored Ø15 × 9, on a Ø90 bolt circle.

**What the face model shows:**
- Coaxial planes, cylinders, cones and a torus: the turned profile (E4). The groove is part of it. A small cone between two faces at 45°, non-tangent, is a C1 chamfer; a torus R2 tangent to both supports is the junction fillet.
- Six identical hole stacks (a cylinder Ø9 under a cylinder Ø15 with an annulus) on a circle: counterbored holes (E7) and a circular pattern of 6 (E8).
  - Ø9 is ISO 273's normal clearance for M8.
  - The recess becomes `head: "ISO 4762"` only if its sizes equal what SolidCraft would make: dk + 2 × head_gap, and k + head_gap. Otherwise it stays a counterbore with explicit `cb_diameter` and `cb_depth`.
- Two parallel planes and a floor in the bore: a keyway (E10), a cut from the bore's end along the axis.

**The Program:**
1. Revolve the profile (with the groove, without the chamfers and the fillet).
2. Chamfers C1 on the circular edges, then fillet R2 (R1/R3 by topology).
3. A counterbored hole, then a circular pattern of 6.
4. The keyway cut.

**Design choice:** profile corner blends become features when they are small next to their neighbours (under 20% of the shorter adjacent profile segment). Otherwise they stay in the profile. A recipe or Program can choose either way.

### F4. A shaft with a keyway, a thread, a cross hole and grooves

**The part:**
- A Ø20 shaft, 120 long, C1 at both ends.
- A circlip groove (1.3 wide, Ø19 at its bottom).
- A 6 × 3.5 × 30 keyway with round ends.
- A modelled M20 × 2.5 thread on the last 25 mm.
- A Ø5 cross hole through the middle.

**Recognition:**
- The coaxial faces give the profile, including the groove and the end chamfers.
- The helical faces give a thread: the diameter oscillates between about 16.9 and 20 mm with a 2.5 mm period, so M20 × 2.5 modelled (E7).
- The keyway is a slot with round ends on the top (E10): a sketch on a plane tangent to the shaft at the top, then a cut 3.5 deep.
- The cross hole is a concave cylinder square to the axis (E7). Its start comes from a ray onto the shaft's surface.

**Order:**
1. Revolve, with the chamfers as features.
2. Thread: on the plain Ø20 face, with `tip: start` if the chamfer is the thread's.
3. Keyway.
4. Cross hole.

### F5. A bent bracket from two sides

**The part:**
- An L profile 4 mm thick, inside bend R4, outside R8, 30 wide.
- Two countersunk holes in each leg.
- Both free corners of each leg chamfered 5 × 5.

**Recognition:**
- The main side (the L's profile) gives one extrude. The bend radii are fillets (E2): concave R4, convex R8, both tangent to their legs.
- Each leg's holes come from that leg's own normal, as hole stacks with a 90° cone at the mouth: countersinks (E7).
- The corner chamfers are plane strips on edges parallel to the leg's normal. Their chains belong to that side, and they are built after the extrude.

**Order:**
1. Extrude.
2. Bend fillets.
3. Corner chamfers.
4. Holes.

Corner chamfers before holes doesn't matter here, so R7 isn't needed.

---

## Part G. Testing and evaluation

### G1. The golden set v2

The 60 frozen parts stay as tier A. New parts are defined in `golden/definitions/`:
1. Check each with `python -I golden/check_parts.py <name>`.
2. Freeze it with `golden/freeze.py`, which appends it as the next number.
3. Commit and push in `golden/originals`.
4. Commit the submodule's new commit in this repository.

Frozen parts never change. A wrong part is replaced by a corrected one under a new name.

**Tier B: blends (parts 61–80)**

| # | Part |
|---|---|
| B1 | Block 60 × 40 × 20: vertical edges R5 first, then the top outline chamfered 2 (`tangent_chain`) |
| B2 | The same block with the top chamfer first, then the vertical edges R5 (a different topology from B1) |
| B3 | Block with every edge R3 (rolling corners) |
| B4 | Block with every edge chamfered 2 (three-chamfer corners) |
| B5 | Block: vertical edges R6, top edges R3, bottom edges chamfered 1.5 |
| B6 | Block with every edge R3 and `corner: g2` with setbacks of 6 |
| B7 | Block with one top edge variable R2 → R6 |
| B8 | Plate with a rounded-rectangle pocket: floor fillet R2, rim chamfer 1 (concave and convex along arcs) |
| B9 | Plate with a Ø20 boss: foot fillet R3, top chamfer 1 |
| B10 | Turned pin: both ends chamfered 1, shoulder fillet R1, a groove with R0.5 at its bottom |
| B11 | L bracket: inside bend R4, outside R8, holes with 0.5 chamfers |
| B12 | Plate with a through slot: top edge R1.5, bottom edge chamfered 0.5 |
| B13 | Star plate: alternating convex and concave vertical corners R2, top edge R1 with a tangent chain |
| B14 | Block with a 30° chamfer given by distance and angle |
| B15 | Hex prism with a 30° cone chamfer at the top (a revolve cut, not `solid.chamfer`) |
| B16 | Wedge: fillet R2 on a 120° edge between sloped planes |
| B17 | T-slot block with R1 in the inside corners |
| B18 | Plate with 4 bosses, each with a foot fillet R1, patterned together with the fillet |
| B19 | Block whose top edges alternate: fillet, chamfer, fillet, chamfer |
| B20 | F1's cover block, exactly as in Part F |

**Tier C: feature types (parts 81–96)**

| # | Part |
|---|---|
| C1 | Box with 2° draft and a floor fillet |
| C2 | Drafted pocket |
| C3 | Box shelled 2 mm from its top, filleted outside |
| C4 | C3 with two ribs |
| C5 | C3 with four bosses and holes |
| C6 | Hole stacks: counterbore, countersink, drilled blind with a 118° tip, spot face, M6 clearance (normal) |
| C7 | A plate with a modelled M6 tapped hole |
| C8 | A modelled M10 external thread |
| C9 | A partial bolt circle: 5 holes over 120° |
| C10 | A row of 6 slots at 15 mm pitch |
| C11 | A mirror-symmetric bracket |
| C12 | A flange face with an O-ring groove |
| C13 | A shaft with a circlip groove |
| C14 | A bore with a keyway, both ends chamfered |
| C15 | A step on a side face |
| C16 | A boss on a sloped face |

**Tier D: realistic parts (parts 97–104)**

| # | Part |
|---|---|
| D1 | F2's enclosure |
| D2 | F3's flange |
| D3 | F4's shaft |
| D4 | F5's bracket |
| D5 | A motor mount: slotted holes, a gusset, chamfers |
| D6 | A pillow block with a tapped grease hole |
| D7 | A gear blank (no teeth): hub keyway, lightening holes, fillets |
| D8 | (Stretch) A swept handle |

Tier D's targets are looser, at first: report and track them, and aim for match as the phases land.

### G2. Metrics and gates

Every golden run reports, per part and per tier:

| Kind | Metrics |
|---|---|
| Geometry | Match (0.05 mm and 0.1% volume); max and p95 each way; share beyond tolerance |
| Tree | Tree similarity (WP0.4); slab fallback yes/no; feature count against the original's |
| Intent | Named-dimension recall; share of sketches at 0 degrees of freedom; flex pass rate at ±10% and ±25% |
| Blends | For tiers B–D, the fillet and chamfer edges reproduced with the right kind and size |
| Time | Seconds per part |

**Gates before committing a change:**
1. `./build.sh` passes.
2. The golden set was rerun in portions, or for an analysis-only change, the parts it can affect plus `--failing`.
3. No part goes from match to differs.
4. No tier's tree similarity or named-dimension recall drops by more than 2 points without a decision explaining why.
5. The user's STLs are rerun when the change touches the sides route, the check or blends, and the CSV row is added.

### G3. The user's STLs

They stay outside the repository. `tools/user_runs.py` (WP0.4) runs them and appends to a local CSV. Their numbers go into FINDINGS.md as a table, never the files themselves.

### G4. Unit tests

Every new `stlr-core` module comes with tests on synthetic exact meshes, plus degenerate inputs. Move pure logic out of the plugin crate (`build_trims`' geometry, `rounds::cut_at`, order rules, edge mapping) into `stlr-core` so it can be tested natively.

### G5. Performance budgets

**Native:**
- Analysis of 100,000 triangles under 3 s.
- The face model under 2 s.

**Plugin:**
- A golden part's median under 5 s.
- second_box-sized parts under 120 s, from about 150 s today.
- Every new step gives progress messages and honours cancel.

---

## Part H. Working rules for agents

- **Read first:**
  - this plan;
  - DECISIONS.md (at least the decisions your area touches);
  - golden/README.md;
  - golden/reports/FINDINGS.md.
- **Log decisions.** Every decision you'd otherwise ask the user about goes into DECISIONS.md as the next number: what was chosen, the alternatives, and why. Work on without asking, unless the step needs the user (below).
- **One build or test at a time.** Never run two `cargo` builds or tests at once. Use `./build.sh` (tests, clippy, WASM, `plugin check`, plugin tests). Run `./build.sh --zip` before golden runs: the runner refuses a stale zip.
- **Run the golden set in portions:** `--batch 10 --index K`, and `--failing` for those that don't match. Fix bugs while a portion runs. A new zip is picked up by portions started after it is built.
- **The golden originals never change.** Only `golden/freeze.py` adds parts. Commit and push in `golden/originals`, then bump the submodule.
- **A failed command ends the plugin run.** Before using a command in the plugin, try it from a script (`solidcraft-cli run`, where failures return errors) or with the probe plugin. In the plugin, send anything that can fail through the safe-trial layer (E13). Add every new command to `stl-rebuild/plugin.json`'s `commands`. Entry names can't contain underscores.
- **Clean-room only.** No GPL code (CGAL among others). No code from FreeCAD, CadQuery or other CAD tools. No data from commercial CAD (Backflip, Fusion, Onshape datasets). Algorithms from published papers or first principles.
- **The user's STLs are never committed** or uploaded anywhere. Their results may be summarised in FINDINGS.md.
- **Always use the latest SolidCraft release** (decision 118): when a newer one is out, download its CLI and SHA256SUMS.txt from the official release, verify the checksum, unpack it next to the others, rerun the plugin tests, the golden set and the user's STLs, and switch the defaults. No need to ask first. Rerun `tools/probe/spikes/` on it too.
- **Ask the user first** before any other download, before pushing, and before creating repositories.
- **Commits:** author email `49355437+glitchau@users.noreply.github.com` (set in the repository's config). Push only when the user asks.
- **SolidCraft's issue tracker:**
  - search the open and closed issues first;
  - comment on an existing issue rather than opening a duplicate;
  - describe the need generically: don't name this plugin or what it does ("a command plugin that builds features from geometry it has measured");
  - use only public or synthetic reproductions;
  - sign with "Written with help from Claude Code."
- **Definition of done for a work package:**
  - code and unit tests;
  - `./build.sh` passing;
  - the golden set rerun, with no regression;
  - the user's STLs rerun when relevant;
  - a decision in DECISIONS.md;
  - FINDINGS.md and REPORT.md updated;
  - an entry in this plan's progress log (Appendix C).

---

## Part I. SolidCraft issues and requests

**Watch:**

| Issue | What it is | When fixed |
|---|---|---|
| tangency-labs/solidcraft#24815 | A failing feature ends a plugin run. | **Fixed in 0.54.0** (#24906) for `timeline.add`; a refused feature command still ends the run. `add_feature_checked` is now a safe trial (decision 119). |
| tangency-labs/solidcraft#22706 | `model.mesh`'s 16,384-triangle cap. | "Rebuild open STL" takes any mesh, and the check samples finer. |
| tangency-labs/solidcraft#24816 | A file field for command plugins. | One Browse… in the file entry. |
| tangency-labs/solidcraft#22139 | Coplanar joins refused (`certified_vertex_gaps`). | 20mm and constrained second_box. |
| tangency-labs/solidcraft#26185 | A panic's message and earlier log lines are lost. | Debug text without the refused-`parameters.change` trick. |
| tangency-labs/solidcraft#26187 | `files.read-file` has no range (1 MiB). | STLs over 1 MiB without the folder field. |
| tangency-labs/solidcraft#26188 | Auto Constrain rounds dimensions to 6 decimals. | Sketches stay exactly on faces after constraining. |
| tangency-labs/solidcraft#26189 | No fuel figure for a finished run. | A fuel budget test (G5) without debug zips. |

**Requests worth filing**, each after searching first and worded generically:
1. A dry-run command that evaluates a feature definition and returns its error without adding it.
2. A section of a body at a plane returned as curves, without creating a sketch. Today each sample is 4 calls.
3. Distances from many points to a body's exact surface. That would replace the check's mesh sampling.
4. `inspect.parameter_variants` accepting suppression switches, as configuration rows do.

---

## Appendix A. The original plan (2026-11-30), condensed

These decisions from before any code was written still hold, unless Part B or a numbered decision says otherwise.

| Topic | Decision |
|---|---|
| Input | STLs exported from CAD first (clean, exact facets). Scans later. |
| Part types | Prismatic or 2.5D, turned, machined from several directions. Not freeform. |
| AI | Hybrid. The plugin does all the geometry and works without AI. An agent can review, choose between candidates, name parameters and fix leftovers. |
| Where | Its own plugin, outside the SolidCraft repository, using only existing commands. |
| Match tolerance | Set by the user per run (default 0.05 mm). The report always shows the measured deviation. |
| Design intent | Snapped and constrained: round values, equal, symmetric and concentric constraints, holes as Hole features, repeats as patterns, main sizes as named parameters. |
| Leftovers | Build every feature it can. Keep the STL as a hidden reference body. Report each region still off. |
| Tests | Parts generated in SolidCraft (exact known answer), plus the user's own STLs. |
| Fillets and chamfers | Separate Fillet and Chamfer features, not arcs in sketches. |
| Sketch placement | On model faces, as a person would draw them. |
| Run time | User-set budget; a Continue entry past the 10-minute compute cap (not built yet: WP7.3). |
| Agents | Claude Code over SolidCraft's MCP server, and the in-app Assistant. |

**The three questions, answered then and still true:**
- **Does it need an AI agent?** Not for the geometry: a CAD STL is exact where it matters. It helps optionally with intent: which reading, what names, how to treat leftovers. The best recent results all share the same loop: propose an operation, run it in a real CAD kernel, measure against the mesh, then keep, fix or drop it. This plugin builds that loop around SolidCraft's kernel.
- **Does the volume match?** Within a small, predictable faceting bias. But volume alone can't see a moved hole or a missing round, so the pass test is two-sided surface deviation, with volume, face counts and the flex test beside it. Part A5's user STLs show why.
- **Does it need to be iterative?** Yes, in three loops:
  - fit per surface;
  - build and check per part, with pruning;
  - editability (the flex test, re-attaching sketches that break).

  Only the first and part of the third exist today: Phases 4 and 7 add the rest.

---

## Appendix B. Sources

**Products and research on mesh-to-CAD** (from the original plan):
- Backflip AI: [Autodesk Fusion add-in](https://www.autodesk.com/products/fusion-360/blog/backflip-add-in-autodesk-fusion/), [engineering.com review](https://www.engineering.com/backflips-back-is-the-mesh-to-cad-ai-real-this-time/), [DEVELOP3D](https://develop3d.com/cad/backflip-introduces-mesh-to-cad/)
- Fusion mesh conversion and face groups: [Autodesk blog](https://www.autodesk.com/products/fusion-360/blog/generate-face-groups-fusion/), [help](https://help.autodesk.com/cloudhelp/ENU/Fusion-Mesh/files/MESH-CONVERT-TO-SOLID.htm)
- Geomagic Design X (regions, auto sketch, Live Transfer): [GoEngineer](https://www.goengineer.com/blog/geomagic-design-x-features-and-tutorials), [CATI on regions](https://www.cati.com/?p=126341)
- CAD-Recode (point cloud → CadQuery, ICCV 2025): [project](https://cad-recode.github.io), [arXiv 2412.14042](https://arxiv.org/abs/2412.14042v2)
- cadrille (multimodal, RL, ICLR 2026): [arXiv 2505.22914](https://arxiv.org/abs/2505.22914)
- CADFit (mesh → CAD program by hybrid optimisation, ICML 2026): [project](https://ghadinehme.github.io/cadfit.github.io/), [arXiv 2605.01171](https://arxiv.org/pdf/2605.01171)
- CADFather (agentic mesh → CAD with tool use): [arXiv 2610.09127](https://arxiv.org/pdf/2610.09127)
- CADReasoner (iterative program editing for scans): [arXiv 2603.29847](https://arxiv.org/html/2603.29847v1)
- StepCAD (LLM policy + geometry-guided search): [arXiv 2610.03799](https://arxiv.org/pdf/2610.03799)
- Fusion 360 Gallery reconstruction environment: [arXiv 2010.02392](https://ar5iv.labs.arxiv.org/html/2010.02392)
- Point2Cyl, ExtrudeNet, SECAD-Net, Point2Primitive: [Point2Cyl](https://arxiv.org/pdf/2112.09329), [ExtrudeNet](https://arxiv.org/pdf/2209.15632), [SECAD-Net](https://ar5iv.labs.arxiv.org/html/2303.10613), [Point2Primitive](https://arxiv.org/html/2505.02043v3)
- Efficient RANSAC shape detection (Schnabel, Wahl and Klein, 2007; the CGAL docs describe it, but CGAL's code is GPL and must not be used): [CGAL shape detection docs](https://doc.cgal.org/5.6/Shape_detection/Shape_detection_2efficient_RANSAC_with_parameters_8cpp-example.html)

**Classic papers for the new components** (find and read the papers themselves; don't use code from implementations):
- I. Kåsa (1976), a circle fitting procedure and its error analysis. Already used in `fit.rs`.
- G. Taubin (1991), estimation of planar curves, surfaces and nonplanar space curves defined by implicit equations. Robust algebraic fits.
- G. Lukács, R. Martin, D. Marshall (1998), faithful least-squares fitting of spheres, cylinders, cones and tori for reliable segmentation (ECCV). For E1.
- S. Joshi, T. C. Chang (1988), graph-based heuristics for recognition of machined features from a 3D solid model (Computer-Aided Design). The attributed adjacency graph, for E10.
- J. H. Vandenbrande, A. A. G. Requicha (1993), spatial reasoning for the automatic recognition of machinable features in solid models (IEEE PAMI). Hint-based recognition, for E10.
- T. C. Woo (1982), feature extraction by volume decomposition. Background for removal volumes from other sides.
- Search terms for E2/E3: "blend recognition rolling ball", "defeaturing blend suppression", "fillet chain vertex blend recognition".

---

## Appendix C. Progress log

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

### 2026-12-01 (later): the golden set (decisions 74–114)

- **Golden set:** 60 parts designed in SolidCraft. Each is exported as an STL, rebuilt, and compared with its original by a separate tool. It grew from 10 to 60 parts, the last 10 on fillets and chamfers.
- **Fixes, each driven by a golden part:**
  - turned arcs and arcs through the axis;
  - holes lying across the build direction;
  - candidate directions named by the normal with the most area;
  - joined extrudes taking only material regions;
  - several sides tried as the main one;
  - outline trims and side additions tried in a copy (parked probes, decision 89);
  - countersinks;
  - cylinder axes as directions;
  - features from the sides after a revolve;
  - chamfers and rounds on full-circle edges;
  - holes across round bars, by sampling more heights and starting holes with a ray;
  - exact snapping where a line meets an arc;
  - the volume guard for sides;
  - sliver regions skipped.
- **Result:** 52 of 60 match, from 6 of the first 10.
- **SolidCraft issues:** #24815 and #24816 filed, comments on #22706 and #22139.
- **Repositories:**
  - the plugin at glitchau/stl-rebuild-solidcraft;
  - the frozen originals at glitchau/stl-rebuild-goldens, a submodule at `golden/originals`.

### 2026-12-01 (evening): review and this plan

A deep review of the code (`stlr-core`, `stlr-plugin`), the golden results and the user's STL
results. It found that:
- the analysis reads sampled sections rather than the STL's exact faces;
- the several-sides route makes no blends;
- fillets and chamfers have no safe trial (#24815);
- the recipe can't express features;
- the check measures only planes and cylinders exactly, and reports no residual regions.

This document now holds the current state (Part A), the review (B), the target architecture (C),
a phased roadmap with work packages (D), component specifications (E), worked examples
including fillets and chamfers on one part (F), the test plan (G), the working rules (H) and
the SolidCraft issues to watch (I). No code changed in this step.

### 2026-12-01 (night): WP0.1 done

- The plugin runs on SolidCraft 0.53.0's CLI unchanged; all 48 plugin tests pass.
- The golden set stays at 52 of 60. filleted-cube improves from 1.25 to 0.68 mm: two trims the old kernel refused now build. Nothing is worse.
- On the user's STLs, 18 DP is identical and 26% faster. second_box's volume moves from −0.07% to +1.26%, with the same share of its surface off. 20mm is still refused, with a different kernel error.
- 0.53.0 is the target (decision 116), and the tools default to its CLI.
- Details are in golden/reports/FINDINGS.md.
- Next: WP0.2, the safe-trial spike.

### 2026-12-01 (night): WP0.2 done

- **The safe trial for fillets and chamfers** (decision 117), shown in real plugin runs: add the feature at a tiny size held in a parameter (with `fit: "reduce"` for fillets), then try the real size in copies with `inspect.parameter_variants`. A failure comes back as a report, and the run carries on.
- **Rejected:** a suppressed feature checked with `config.preview`, which ends the run like the feature itself.
- **Code:** the misleading helpers are renamed. The spike scripts are in `tools/probe/spikes/`, to rerun on each new release.
- **Next:** WP0.3 (check v2), then WP0.7 (blends on every route through the new trial).

### 2026-12-02: SolidCraft 0.54.0, WP0.3 done, WP0.7 started

- **SolidCraft 0.54.0** (pre-release) is the target (decision 119). Its CLI was downloaded and checksum-checked; all 48 plugin tests pass unchanged. It fixes #24815 for `timeline.add`, so `add_feature_checked` is now a real safe trial. The spikes were rerun, with two new ones.
- **WP0.3 check v2:** exact cone, sphere and torus distances; percentiles; the share beyond tolerance; residual regions in the reply, `tools/rebuild.py`'s summary and each golden's `result.json`. The HYDRO_5 torus artifact is gone.
- **WP0.4, first part:** `tools/user_runs.py` appends one CSV row per user-STL run to `../stlr-user-runs/runs.csv`.
- **WP0.7, first step:** the several-sides route makes Fillet features, keeping only refused radii as arcs (decisions 120-121). l-bracket and filleted-cube gain a fillet; the goldens are otherwise identical (52/60). The user's parts' fillet radii are all refused for now, which costs one extra build.
- **Next:** find out why the user parts' fillets are refused; blends on the turned route's side features; WP0.4's golden metrics.

### 2026-12-03: arcs, fillets and rounds on the several-sides route

- **Split arcs joined** (decision 122): a bar's semicircular end read as two arcs no longer becomes two refused fillets. Fillet radii are grouped within the tolerance.
- **Rounds on the several-sides route** (decisions 123-124): the main side's cap edges are rounded last, and arcs the tangent plane can't measure are measured from their circle. filleted-cube now matches: **53 of 60**.
- **Fixes:** checkpoints are forgotten when a trial is kept, and a used one is never restored twice. A refused fillet stops the side's first build early, so retries are cheap again. Unmeasured edges are one note.
- **Next:** pockets through `timeline.add`; arcs kept per corner rather than per radius (18 DP); the turned route's side features with blends.

### 2026-12-03 (later): fillets per corner on every route, WP0.4 done

- **Fillets per corner** (decision 126): a refused radius is retried corner by corner, and only the refused corners stay arcs. The retry now covers the features and turned routes too. Goldens unchanged (53/60); 18 DP unchanged, as all its rounded corners are refused for geometric reasons.
- **WP0.4 done** (decision 127): tree similarity, named-dimension recall, dof-0 sketches, flex pass rate, slab fallback, p95 and share beyond tolerance per part and as a summary in REPORT.md; baseline in FINDINGS.md.
- **WP0.6 done** (decision 128): the base extrude is a run in one piece; rail-frame matches through `features`, and no golden uses the slab fallback. arch-rack improves (2.99 → 1.20 mm).
- **WP0.5, part:** `stlr_core::index::Grid` (used for cap-edge measurement), the STL's search tree built once per run with long facets split, and a quick check for trials, because arch-rack then ran out of fuel. It fits again with under 25% to spare.
- **Phase 0:** WP0.1-0.4 and WP0.6 done; WP0.7 done for fillets on every route (rounds on the turned route's side features are left to WP3); WP0.5 part done.
- **Next:** the rest of WP0.5 (the thresholds module with decision numbers, `PluginError::KernelRefused`, `features::LOOSE` into `Settings`, the grid in `cap_point`, `countersink` and `build_trims`' `clear`), and a fuel-headroom test for the goldens; then close Phase 0.

### 2026-12-03 (night): Phase 0 closed; WP1.1 started

- **Phase 0 closed** (decision 129): WP0.5's thresholds module, typed refusal and `Settings` flag move to WP4.
- **WP1.1, first cut** (decision 129): `fit3d.rs` (plane, cylinder, cone, sphere and torus fits, with Levenberg-Marquardt refinement) and `faces.rs` (region growing on smooth patches, merging, fragment absorption). `golden/faces_check.py` compares each golden STL's faces with the original's: **48 of 60** (gate 55).
- **Next:** chamfer bands on turned parts, extra tori where fillets meet, the merge's speed; then edges and corners (E1 step 5-6) and WP1.2.

### 2026-12-03 (morning): fuel survey, WP1.1 done

- **Fuel** (decision 130): every golden and user STL finishes within 10^11; the request stays. 20mm builds now.
- **WP1.1 done** (decisions 129, 131): 56 of 60 goldens' faces (gate 55), edges with tangent/convex/concave kinds, corners, noise and fuzz tests.
- **Next:** WP1.3 (speed and memory: the user's STLs take 20 s and come out over-split), then WP1.2 (the face model in `analyse`).

### 2026-12-03 (late morning): WP1.2 done, WP1.3 mostly

- **WP1.2** (decision 133): `analyse` reports the face model (`faces`: counts, edges, corners, largest faces with surfaces), within a work budget so it never runs out of fuel.
- **WP1.3** (decisions 132-133): goldens' face models in 6 s (filleted-cube 43,798 triangles well under 2 s); user STLs 1-3 s natively. Memory in 128 MiB not yet measured on a 500,000-triangle file.
- **Next:** Phase 1's gate is met (56/60). Phase 2 (sections and profiles from faces, WP2.1-2.4), or WP3.1 blend recognition from the face model, which the edges' tangent/convex/concave kinds now allow.

### 2026-12-03 (afternoon): WP3.1 blend recognition

- **WP3.1** (decision 134): `blends.rs` finds fillets (radius, convex or concave), chamfers (two distances), their supports and sharp edges, chains and rolling corners. `golden/blends_check.py`: **30 of 30** parts with blends have every one found within 1 µm. The face check is now **60 of 60**. `analyse` reports blends.
- **Next:** WP3.2 (blend order) and WP3.3 (one blend builder replacing `rounds.rs` and the recipe's fillets), or WP3.5 (golden tier B: 20 blend parts) first, to have harder cases to measure them on.

### 2026-12-03 (evening): WP3.5 tier B, WP3.2/3.3 first cut

- **WP3.5** (decision 135): golden tier B (parts 61–80) frozen and run; two runs that ended the plugin fixed (mesh transfer budget, grazing section plane).
- **WP3.2/3.3 first cut** (decisions 136–137): `blend_build.rs` builds the face model's blends (R1 order, chains in one level, edges by position, one feature per kind and size, fallback ladder, rolling corners with the outline rounds). Goldens **72 of 80** (from 63); tier B **16 of 20** (gate met), and the WP3.5 targets filleted-cube, chamfered-cube, round-top-plate and rounded-slot all match. Face check 76 of 80.
- **Next:** setback corners and variable radii (recognition, then `corner: g2`/`setbacks` and `type: variable`), R2–R7 and safe trials for ambiguous orders, the turned route (WP3.4), and block-all-round's route choice; then retire `rounds.rs` where the builder covers it.

### 2026-12-03 (night): variable rounds, setback corners, all-round parts

- **Recognition** (decision 139): variable rounds (cone faces tangent to their supports) and setback corners (fillet sharp edges meeting beyond their ends); a run of scraps in a mostly-fitted patch leaves the rest freeform (G2 corner patches). Blend check 49 of 49.
- **Builder:** `type: variable` and `corner: g2` with `setbacks`; outline corners at setback vertices left for the builder.
- **Routes** (decision 138): rounds all round a part no longer count as a cross hole.
- Goldens **75 of 80**; tier B **19 of 20** (hex-cone-chamfer left: a cone intersect, not a blend). User STLs unchanged.
- **Next:** WP3.4 (the turned route's blends: the user's new HYDRO_1/4/6_1 are turned parts), R2–R7 order rules with safe trials, `fit: reduce` in the ladder.

### 2026-12-03 (evening, later): Phase 2 begun, WP2.3 turned profiles from faces

- **WP2.3** (decision 141): `turn_faces::half_profile` reads a turned part's half profile from the faces turning about its axis, with exact corners where they meet; pieces kept by how much of the turn they cover, junctions left by lugs and slots resolved. The turned route uses it when it gives one profile, else the sections' vote. All 12 turned goldens with an axis read exactly natively; HYDRO_4's worst deviation 5.7 → 2.5 mm.
- **Check** (decisions 142–143): the rebuilt mesh is refined only while a ×3.5 jump stays under the 16,384 cap (SolidCraft's tessellation jumps ×3 at some chords: keyed-shaft's exact rebuild hit 17,770), and rebuilt → STL is measured from the rebuild's exact surfaces, so the chord no longer counts against it (HYDRO_5 0.036 → 0.0083 mm).
- Goldens **75 of 80** (unchanged set).
- **Next:** HYDRO_5's face model (its mesh runs triangles from the bottom across the r 37.5 wall into the fillet: tolerate a group the face model missed), turned parts whose rings are joined by spokes (HYDRO_6_1: revolve the joined profile and cut the gaps, or revolve each ring and join with the spokes), then WP2.1 (2.5D sections from wall faces), WP2.2 and WP2.4.
- **Later:** turned rings joined by spokes (decision 144): the face profile's rings are revolved and joined by the STL's sections across the axis; junctions keep the better-covered path. HYDRO_6_1: vertices beyond tolerance 38% → 0.95%. Goldens 75 of 80 unchanged.
- **Later still** (decision 145): HYDRO_4's two lug sets, its slots (partial revolve cuts clear of the profile), its spokes (section bridging on one body, scored with volume), and a check whose facet-sag allowance is bounded per facet. HYDRO_4: STL vertices beyond tolerance 9.9% → 0.2%, volume −3.2% → −0.15%. Goldens 75 of 80 unchanged.

### 2026-12-07: assessment and new priorities; SolidCraft 0.57.0

- **SolidCraft 0.57.0** (decision 158): goldens 75 of 80 and all 12 user STLs exactly as on 0.56.0. Its coplanar-join fix covers a single displaced corner; 3 of 30 four-corner cases still fail.
- **Assessment and priorities** (decision 159, D0): measured by area, the side-built user STLs leave 1% to 7% of their surface beyond tolerance (7% to 46% of their vertices). WP8.1's per-STL fixes have stopped paying. Next: measure by area, no refusals, outlines from faces (WP2.1, WP2.2, WP2.4); then golden tier C, Phase 4, the new feature types, the residual loop. D10's targets are now by area.
- **SolidCraft requests** are collected in a separate shared doc, written to paste into GitHub: six feature requests and five updates to open issues, each checked on 0.57.0.

### 2026-12-07: measured by area (D0 item 1 done)

- Check v2's reply carries `beyond_area`: the STL's surface beyond tolerance over every residual region, split into missing, extra and mixed, and its share of the STL's surface. `tools/rebuild.py` prints it, `tools/user_runs.py` records it in the CSV, `golden/run.py` adds an Area column and the set's mean and worst (decision 160).
- Over every region the side-built STLs are a little further off than the top-10 bound said: 20mm 8.5% (≥ 6.6%), second_box 7.4% (≥ 7.2%), 18 DP 6.1% (≥ 5.6%), Dyson 1.0%. Goldens 75 of 80; mean area share 0.013%, worst 0.70% (hex-cone-chamfer).

### 2026-12-07: no refusals; fuel request 3e11 (D0 item 2 done)

- A part no route reads is built from stacked section extrudes (`sections` route) with notes on what is still off; failed side and turned builds fall back to it; section joins and a turned part's side features are trials (decision 161). HYDRO_1, Nut, Nut3 and drafted-boss now return bodies; every golden and user STL does.
- The plugin asks for 3e11 fuel (was 1e11); SolidCraft's "Max plugin fuel" must be raised to install it. A work budget (2.25e11, estimated from the plugin's own work) stops optional trials before the cap. arch-rack is back to 0.53% of its surface off, Dyson to 0.89 mm.
- Goldens 75 of 80; surface beyond tolerance mean 0.037%, worst 1.42% (drafted-boss, now built by sections).
- Groundwork for item 3: `stlr_core::slice` cuts the mesh natively into closed polygons and reads them as lines, arcs and circles (switched off in the plugin until it is evaluated, decision 162).

### 2026-12-07 (night): native sections measured, kept off (decision 162)

- `stlr_core::slice` cuts the STL into closed polygons and reads them as lines, arcs and circles; six reading bugs fixed with tests (zero-area facets, coarse rounds, a repeated first point, chamfered squares as circles, arc ends off their circle, slivers).
- As the first choice it made 4 of 5 side-built STLs worse and two goldens fail (73 of 80): the steps after reading were made for SolidCraft's fit. As a fallback for slabs SolidCraft can't close, only 20mm changed, and its Z build was too big for SolidCraft to mesh for the check, which ended the run. Off for now; a 3,500-face guard on the check stays.
- D0 item 3 continues with outlines from the face model (WP2.2), using the cut as the topology. SolidCraft: a mesh's size can't be known before asking (comment on #22706); six feature requests and five updates posted (#27920–#27925).

### 2026-12-08: outlines on the STL's walls measured, kept off (decision 163)

- `stlr_core::walls` puts each line and arc of a section read onto the plane or cylinder wall it lies along, and moves the corners to where the walls meet (tangent junctions at the touching point). Circles go to their exact radius; a few corners move up to 0.8 mm, and the ones looked at were corrections.
- Goldens unchanged at 75 of 80 (rounded-slot's max deviation 0.033 to 0.009 mm). The side-built user STLs got no closer with any reach tried (Dyson 1.0% to between 1.2% and 2.1%; second_box failed on a zero-length line, now guarded): the side route's trials, judged against the rebuild's own sections, flip on small changes of outline. Off (`WALLS = false`).
- Next for item 3: WP2.4, levels from caps and blend supports (enclosure-lid's top slab is its R3 round's band).

### 2026-12-08: WP2.4 measured; item 3 paused (decision 164)

- Only one level among the 12 user STLs comes from a round's band alone (20mm's 22.98, beside its 23.0 cap); among the goldens, only cross holes' tops in three parts that already match. enclosure-lid's top slab is real.
- Item 3 is paused until Phase 4: closer outlines (162, 163) don't make the side-built STLs closer while the side route's trials judge them. Next: item 4, golden tier C.

### 2026-12-08: golden tier C frozen (D0 item 4 done, decision 165)

- Parts 81–96 (draft, shell, ribs, bosses, hole stacks, tapped and external threads, partial bolt circle, slot row, mirror, O-ring groove, circlip groove, keyway, side step, boss on a slope) frozen; 7 of 16 match, 82 of 96 overall.
- Two ended runs without a body; the slab fallback now checks every section for a closed region and joins as trials, so every golden returns a body.
- Next: item 5, the Program and one builder.

### 2026-12-08: the Program schema (WP4.1 done, decision 166)

- `stlr_core::program`: `stl-rebuild.program/1` as serde types (extrude with new/join/cut/trim, revolve, hole with stacks and patterns, fillet, chamfer), `Program::check`, and `schemas/program-1.schema.json`; six round-trip and check tests. Nothing uses it yet.
- Next: WP4.2, the routes produce Programs and one builder runs them, with golden results unchanged.

### 2026-12-08: one builder for every route (WP4.2, decisions 167 and 168)

- `stlr-plugin/src/builder.rs` makes every feature the routes make, from Program features: extrudes (new, join, cut; on a face or a plane; section slabs; side additions and trims tried parked in a copy), holes with stacks and patterns, fillets, chamfers, revolves and circular patterns. Joins, cuts, fillets and chamfers are trials; a feature not made takes its sketch and parameters out again. A log keeps the Program of what was made and which SolidCraft features and parameters came from each feature.
- Program additions: sketch name, face, section, loose curves and regions by point; hole plane and face; fillet second radius, start and setbacks; chamfer second distance; revolve symmetric; parameter units; the pattern kind.
- Goldens 96 of 96 identical (82 match); user STLs 12 of 12 identical. On the way, `timeline.add` turned out to refuse an extent's distance given as a number (HYDRO_4's bridge after part 1): fixed and tested.
- Next: the coordinate lattice as a measured change, then WP4.3 (`build` takes a Program; Programs in the entries and the skill; saved in the design).
