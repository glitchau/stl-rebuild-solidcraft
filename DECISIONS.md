# Decisions log

Every design decision, numbered, with what was chosen, the alternatives (*Else:*) and why. The design these decisions serve is [DESIGN.md](DESIGN.md).

**Decisions 1 to 168 belonged to the slice-based design, retired on 2026-12-08 (decision 169).** They are not in this file and are not to be followed. They stay in git history at the tag `legacy-slice-design`, where code comments citing them can be looked up. The platform facts learned under them that still hold are in [docs/solidcraft-notes.md](docs/solidcraft-notes.md).

## The redesign (2026-12-08)

169. **The slice-based design is retired. The plugin's job is now the feature tree a person would have drawn, recognised from the STL's faces.** *(2026-12-08, at the user's request)*
    - **What the user said:** the plugin "takes slices and extrudes them to make a shape closest to the original STL". That is not what is wanted. The output should show how a person would design and create the part: extrudes, cuts, fillets, chamfers and so on.
    - **What the code review found:**
      - Every route started from cross-sections. The part was cut into slabs between its cap levels along one direction, each slab's section was read through SolidCraft, and features were inferred from how sections changed.
      - Anything not a stack of prisms became more slab extrudes. Other directions were patched with outline trims and side additions: the difference between two outlines, extruded across.
      - Parts no route read became stacked section extrudes (the `sections` route), and a feature tree outside tolerance fell back to one extrude per slab.
      - Every choice was judged by closeness to the STL alone, never by how designed the tree was.
    - **The result on the user's parts:**
      - second_box: 73 features (17 stacked extrudes, 17 outline trims, 11 side additions, 24 pockets).
      - 20mm: 54 features. 18 DP: 47. The Dyson mount: 25.
      - HYDRO_1, Nut and Nut3: pure stacks of 17, 8 and 19 section slabs.
    - **On the goldens:** 82 of 96 parts matched the original's shape, but only 36 of 96 trees had the original's mix of feature kinds (mean tree similarity 0.675). 41.6% of the named dimensions came back.
    - **The new design** (DESIGN.md) recognises designer features from the face model's sharp model and assembles the shortest tree. Closeness to the STL becomes a check, and unexplained faces are reported as gaps.
    - **Kept:** the face model, blend recognition, the check, the Program and the builder.
    - **Removed from the working tree:**
      - the old PLAN.md;
      - decisions 1 to 168;
      - golden/reports/FINDINGS.md;
      - the agent skill and the Assistant prompt (both written again in M1a);
      - agent/trial/RESULTS.md.

      The user asked for documentation that conflicts with the new goal to be removed, so other agents don't pick it up later. The tag `legacy-slice-design` (commit 1dbee58) keeps all of it.
    - *Else:*
      - (a) Keep tuning the section routes. That was tried through decisions 152 to 164, and the last rounds changed nothing.
      - (b) Move the old documents to an archive folder. They could still be found and followed.

170. **Gaps are reported, never filled.** *(the user's choice)*
    - A region that can't be recognised as a designer feature (organic shapes, embossed text, an unusual blend) is left out of the solid. The reply says where each gap is, how big, which faces, and what kind of surface. The STL stays as a hidden reference mesh. When nothing is recognised, there is no body, only the gaps.
    - This reverses decision 161's rule that any part comes back with a body (a partial build by stacked sections).
    - *Else:*
      - (a) The nearest designer feature even when it is off (a straight extrude for an unread draft, a loft for a freeform transition).
      - (b) The STL mesh left visible over the gap as a placeholder.

171. **The plugin proposes, an AI refines.** *(the user's choice)*
    - The plugin recognises features and builds a complete tree by itself, so the in-app button keeps working.
    - Claude (Claude Code over MCP, or the in-app Assistant) can then merge, split, reorder, replace and rename features by editing the Program and calling `build`. The check still runs at the user's tolerance.
    - *Else:*
      - (a) The plugin alone, with an AI only naming things.
      - (b) The AI writes the whole tree from the plugin's analysis. Every rebuild would then need Claude.

172. **Fewest features wins; on a tie, cut from the block.** *(the user's choice)*
    - For each part, choose whichever tree is shorter: the block cut down (pockets, slots, holes) or a base built up (bosses, ribs, walls). A tie goes to cutting from the block, as most machined and printed parts are drawn.
    - *Else:*
      - (a) Always cut from the block.
      - (b) Always build up from a base.

173. **The legacy routes stay as an opt-in, off by default.** *(the user's choice, over deleting them)*
    - The legacy routes are extrusions (slab runs), turned (section-voted profile, bridges, lugs), sides (outline trims, side additions), sections, and the slab fallback.
    - Until M1a they are still the default code path. From M1a they run only with `legacy_routes: true`.
    - They are not extended or tuned, and they are never an automatic fallback for the new pipeline.
    - Deleting them later is the user's call.
    - *Else:* delete them now. That was the recommendation, since git history keeps them and the new pipeline doesn't need them.

174. **All four kinds of part, in this order: prismatic, turned, multi-axis, threaded.** *(the user's choice)*
    - First, prismatic printed parts: second_box, 18 DP, 20mm, the Dyson mount, perno stond. The extrude, cut and hole recognition they need is also what multi-axis parts are made of.
    - Then turned parts from faces (HYDRO_4, HYDRO_5, HYDRO_6_1), features on tilted axes (HYDRO_1), and threads (Nut, Nut3).
    - *Else:*
      - (a) Turned parts first, where the plugin was closest.
      - (b) The furthest-off parts first.

175. **Key sizes are named; the rest is auto-constrained.** *(the user's choice)*
    - Named parameters: overall lengths, widths and heights, diameters, hole positions and depths, and pattern counts and spacings.
    - Sketches are symmetric about the origin where the part is, and auto-constrain makes every sketch fully defined.
    - *Else:*
      - (a) Every dimension placed and named by rules, with equal and symmetry constraints and no auto-constrain.
      - (b) Exact shapes only, named later by a person or an AI.

176. **Edge rounds and chamfers are features; sketches stay sharp.** *(the user's choice)*
    - A round that runs the full height of an extrude (a plate's R5 corners) is a Fillet feature, not an arc in the sketch.
    - Arcs stay in sketches only where they are the shape itself: slot ends, round bosses, arcs that aren't corner rounds.
    - Where SolidCraft refuses a fillet, its arc goes into the sketch with a note.
    - *Else:* full-height corner rounds as sketch arcs, with only the cap edges as Fillet features.

177. **The feature vocabulary includes draft and tapered extrudes, shell, loft and sweep, and threads**, besides extrudes, cuts, revolves, holes, patterns, mirror, fillets and chamfers. *(the user's choice)*
    - Each is used only where it fits the part. A loft or sweep is used only where the region is clearly one; otherwise it is a gap (decision 170).
    - All exist in SolidCraft 0.57.0: `solid.extrude` (taper, to a face, through all, two sides), `solid.draft`, `solid.shell`, `solid.loft`, `solid.sweep`, `solid.thread`, `solid.mirror`, `solid.pattern.*`.

178. **Threads are modelled.** *(the user's choice)*
    - Real helical geometry from SolidCraft's thread feature, so a printed part still has working threads. Size and pitch are read from the STL, matched to standard sizes first.
    - *Else:*
      - (a) Cosmetic threads (a thread spec on a plain hole or shaft).
      - (b) Modelled or cosmetic, matching what the STL has.

179. **The work continues autonomously.** *(the user's choice, reconfirmed after the redesign)*
    - Each would-be question is decided and logged here, with its alternatives, and the user reviews and overturns choices later.
    - After each milestone, the work goes straight on to the next one.
    - *Else:*
      - (a) Check in after each milestone.
      - (b) Ask at every modelling-style choice.

180. **Recognition works on the sharp model, and the tree is assembled as a cover of the faces with the fewest features.** *(2026-12-08)*
    - Blends are found first (`blends.rs` exists) and taken out, their supports meeting at the traced sharp edges. A rounded boss then reads as a boss, and the blends come back last as features.
    - Recognisers propose candidates, each with the faces it explains: extrusions (from the convexity of a wall loop's two ends), holes and hole stacks, revolves, shells, drafts, patterns and mirror, lofts and sweeps.
    - Assembly picks the fewest candidates that explain each face once and orders them as a designer would.
    - Profiles come from cap faces' boundary loops, each edge replaced by its wall's exact trace, with nothing sampled.
    - *Else:*
      - (a) Volume decomposition (cells cut by every cap plane, then merged). That makes slabs first, which is the habit being dropped.
      - (b) Pattern-matching feature graphs (attributed adjacency graphs). These are brittle where features interact.
      - (c) An AI writing the tree from pictures. That was rejected by decision 171.

181. **Success is measured by the tree, not only the shape.** *(2026-12-08)*
    - Gates G1 to G7 (DESIGN.md §7):
      - G1: no slab, section, trim or addition features;
      - G2: mean tree similarity to the original at least 0.85;
      - G3: at most 1.5 times the original's feature count;
      - G4: each feature's faces within tolerance;
      - G5: at least 70% of named key dimensions;
      - G6: every sketch fully defined;
      - G7: the flex test passes.
    - The shape match (0.05 mm, 0.1% volume) becomes one column of the report.
    - The retired design's numbers are the baseline: shape match 82 of 96, tree similarity 0.675, the original's mix of kinds 36 of 96, named dimensions 41.6%.
    - *Else:*
      - (a) Shape match alone, which the slab stacks passed.
      - (b) An exact copy of the original tree, which is too strict: a part can be designed well in more than one way.

182. **The retired design's measurements stay as the baseline; its narrative goes.** *(2026-12-08)*
    - `golden/reports/REPORT.md` and `results.json` stay. The runner rewrites both on each run, and `golden/faces_check.py` reads `results.json`.
    - The plugin's `help` text and the legacy code's comments stay until M1a changes the code they describe.
    - The README, STATUS.md and golden/README.md are rewritten for the new design.
    - *Else:* delete the reports too, which would lose the baseline and break `faces_check.py` until the next run.

183. **The unfinished coordinate lattice is stashed, not committed.** *(2026-12-08)*
    - The coordinate lattice (`Loop::snapped_onto` and its failing test in `profile.rs`) was a step for the legacy side trims, which are not extended (decision 173).
    - It is kept in `git stash` ("abandoned 2026-12-08: coordinate lattice for the legacy side trims").
    - *Else:*
      - (a) Commit it, which would add a failing test to legacy code.
      - (b) Discard it, which can't be undone.

184. **Milestones M0 to M5** (DESIGN.md §8), in the order of decision 174. *(2026-12-08)*
    - M0: this redesign.
    - M1a: the prismatic core. It brings the sharp model, extrusion and hole recognition and tree assembly, puts the old routes behind `legacy_routes`, makes `build` take a Program, and adds the gates to the golden runner.
    - M1b: patterns and mirror, shell, draft, and named key dimensions.
    - M2: turned parts from faces. M3: multi-axis parts. M4: modelled threads. M5: loft and sweep.
    - Program-level `build` and the agent skill come in M1a, not last, so the AI refinement of decision 171 is there from the first new tree.
    - *Else:* shell and draft with threads in M4. Tier C and printed boxes need them sooner.
