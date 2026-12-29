# Decisions log

Every design decision, numbered, with what was chosen, the alternatives (*Else:*) and why. The design these decisions serve is [DESIGN.md](DESIGN.md). To find one by its subject, see [decisions/INDEX.md](decisions/INDEX.md).

**This file holds decisions 169 to 250 and takes no new entries.** From issue #54 on, each decision is a file of its own in [decisions/](decisions/README.md), named by the issue and part that make it (decision 54-p2.1).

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

## M1a: the prismatic core (2026-12-08)

185. **The face model stays as accurate as it was; the designer pipeline gives it a larger budget instead.** *(2026-12-08)*
    - DESIGN.md §4.1 asked for a cheaper face model, planes and cylinders first. Three speed-ups were tried and measured against golden/faces_check.py (90 of 96 goldens have the original's faces) and the user's STLs:
      - a cylinder fitted on each seed's neighbourhood before every other kind: 20mm's work fell from 77 to 49 million residuals, but 18 DP and 20mm came out with 12 and 25 more tori;
      - planes and cylinders over the whole mesh before any other fit: 84 of 96, and the setback corners shattered into 476 tori;
      - refitting two neighbouring faces as one only when their parameters are alike: more split faces on 18 DP and 20mm.
    - The user said during the work that the accuracy of the tree matters more than speed. So only the change that leaves every face the same is kept: the pass that tries simpler surfaces looks only at axes the face's normals pass near (20mm 77 → 73 million, perno stond 108 → 107 million).
    - The designer pipeline fits the whole model once with a budget of 120 million residuals (`designer::FACE_WORK`), at most about 2e11 of the 3e11 fuel the plugin asks for. What a model left unfitted becomes a gap.
    - Boundary loops (outer and inner, ordered runs, each with its kind) and exact edge curves (line, circle, or fitted) are added to the model (`BoundaryLoop`, `EdgeCurve`).
    - *Else:* (a) keep the cheap cylinder-first fit and accept the extra faces; (b) raise the plugin's fuel request toward SolidCraft's 1e13 cap.

186. **What the sharp model takes out, and how cuts are sketched.** *(2026-12-08)*
    - A "chamfer" the blend finder reports is a face of the shape, not a cut-off edge, when it joins a chamfer no bigger than itself or cuts as far into a face as that face is wide. Hexagon sides (each a "chamfer" of its neighbours) and a top face between two chamfers were taken out otherwise, and the parts lost their base.
    - Corner patches go with the blends: small curved or freeform faces that meet only blends, other such patches, or faces they run into tangentially, and that no blend rounds (a setback corner split into many small faces by the exporter).
    - A step or slot open to the side is sketched on its plane, past the part's edge by 1 mm (2.5% of the part's size on parts under 40 mm), never on a face; a closed pocket and a through cut are sketched on the face they start from.
    - *Else:* trust every chamfer the blend finder reports; sketch steps exactly to the outline (coincident faces, #2963).

187. **A tie in feature count goes to the tree that draws less, then to cutting from the block.** *(2026-12-08, refining decision 172 after the user said accuracy to how the original was made comes first; confirmed by the user 2026-12-08)*
    - With the same number of features, the tree whose sketches (past the base) enclose less area wins: ribs rather than the gaps between them, a step rather than the block beside it. Only then does cutting from the block win, as decision 172 says.
    - Material standing on a face whose outline is all convex (a plate's top round a boss) is a base with a boss joined, never a block cut down round the boss: on the goldens, designers drew bosses as joins (filleted-boss, boss-fillet-chamfer, patterned bosses).
    - *Else:* decision 172 as written (any tie to cutting), which turned every boss into a cut round it and scored 0.6 on those goldens.

188. **Blends of one kind and size are one feature,** convex and concave together and across levels (a top outline round over a vertical round of the same radius is the same pick), placed at its members' last dependency level. A variable round stays a feature of its own. *(2026-12-08)*
    - *Else:* one feature per level and convexity, which split star-plate-blends' R2 into two features and block-three-blends' rounds into three.

189. **A pattern needs three copies; two alike are one feature.** *(2026-12-08)*
    - Two equal holes are one Hole feature drilled at both points; two equal pockets or bosses at one level are one extrude with both profiles in its sketch. Three or more in a row, a grid or a full circle are the first and a Pattern feature (holes: the Hole's own pattern).
    - Feature patterns are found in tree assembly: copies by a move (rectangular) or a turn about one axis (circular), checked curve by curve.
    - *Else:* a pattern of two, which counted as two features against the golden designers' one or two holes.

190. **An unsized round is taken out of the sharp model and reported as a gap.** *(2026-12-08; reviewed and confirmed by the user 2026-12-08, though it leaves a sharp corner where the STL has a round)*
    - A torus, cone, sphere or freeform face tangent to two or more faces that the blend finder could not size (18 DP's rounded outline corners, whose radius changes with height) is set aside like a blend. Its neighbours' traces meet at the sharp corner, and the face is listed in the gaps.
    - Without it, 18 DP's outline never closed and the whole part came back as one gap with no body; with it, 87% of its surface is explained by a designer tree.
    - This puts a little material where the round was, which decision 170's "gaps are never filled" could be read to forbid. The gap is reported with the face, so an agent can add the round (a fillet, or a variable one) to the Program.
    - *Else:* keep such faces and return no body whenever an outline has an unsized round.

191. **SolidCraft 0.58.1** (pre-release, 8 Dec) is the default CLI, as the latest-release rule says. Checksum verified; unpacked to `C:\dev-ai\solidcraft-0.58.1\cli`. Nothing the plugin uses changed; `solid.extrude` documents `taper`, `to`, `distance2` and `through_all2`, which the builder now uses. *(2026-12-08)*

192. **How the gates are measured in M1a.** *(2026-12-08)*
    - "Built by extrusion" (DESIGN.md §8's G2 target of 0.8) means a golden whose original has no revolve, shell, draft, thread, tapped hole, loft or sweep: 74 of the 96.
    - G4 with gaps: the solid is incomplete by design, so what is built must not add material the STL lacks (the check's extra area at most 0.5% of the STL's surface). A per-feature check of the faces each feature explains is left for M1b.
    - G1 fails a part whose reply has a mode of the retired routes or a feature kind of slab, section, trim or addition.
    - *Else:* G2 over all 96 (turned and shelled parts are M1b and M2); G4 as shape match only (every part with a gap would fail).

193. **Tests of the old routes are kept, marked legacy.** The 25 plugin test cases that checked the retired routes are now `legacy-*.json` with `legacy_routes: true`; new cases check the designer trees of the same test parts, a Program built with `build`, and `analyse`. A recipe given to `build` without `legacy_routes` is refused with a message saying a Program is wanted. *(2026-12-08)*

194. **Holes: coaxial pieces are one hole; a wide cone at the mouth is a countersink.** *(2026-12-08)*
    - Pieces of one cylinder cut apart by a crossing hole are one hole, read from their outermost rims (cross-block's two holes had read as one starting inside the other).
    - A cone the blend finder took for a chamfer round a hole's mouth is a countersink when it cuts in at least half the hole's radius; a narrower one stays a chamfer (countersunk-strip against chamfered-holes, where the golden designers drew a countersink and a chamfer).
    - *Else:* every cone at a mouth a countersink (chamfered-holes' designer drew a chamfer).

195. **Names and dimensions.** *(2026-12-08)*
    - Features are named by role (`Base`, `Boss 1`, `Pocket 2`, `Step 1`, `Cut 1`, `Hole 1`, `Holes 2` for several, `Fillet 1`, `Chamfer 1`, `<feature> pattern`). Holes are renamed after `solid.hole` makes them (it takes no name).
    - Parameters by role: `base_length`, `base_width`, `base_height`, `base_diameter`, `boss_1_height`, `pocket_1_depth`, `hole_1_diameter`, `hole_1_spacing`, `fillet_1_radius`, `chamfer_1_distance`. Values within 0.2 × tolerance (at most 0.01 mm) of a round number are snapped, and levels with them, so features that meet share exact numbers.
    - A rectangle's two sides and a circle's diameter are dimensioned in the sketch with their parameters (`sketch.dimension`, placed as driven if the sketch already fixes them) before auto-constrain does the rest. Hole positions, pattern counts and symmetric sketches are M1b.
    - *Else:* every dimension named by rules (decision 175 chose auto-constrain for the rest).

196. **Profiles are checked before they become features; a refused cut is reported as extra material.** *(2026-12-08, after the first runs on the user's STLs)*
    - The first SolidCraft runs on 18 DP, 20mm and second_box left the big cut that hollows each part out ("its sketch has no closed profile"), so the block stayed whole: 18 DP came out at +278% volume. Two faults: a small concave corner round pushed past the part's edge shrank to nothing, and the corner solver accepted a line that no longer reached the circle.
    - Now every traced profile is checked (each arc's ends on its circle, each curve ending where the next starts, no two curves crossing) and a bad one is dropped at recognition, so assembly picks another tree rather than SolidCraft refusing it. A pushed concave round is left out (it lies past the part's edge, where its neighbours can meet sharp); where a push still can't be made, the exact outline is used. An arc goes the way round that covers most of its run's points.
    - When SolidCraft still refuses a cut, the reply says the material it would have removed is still in the solid and counts as extra in the check. Removing the block it was cut from is not attempted (no automatic repair, DESIGN.md §4.7).
    - *Else:* build the block only when every cut it depends on is made, and otherwise fall back to another tree in the plugin: left for later, as it needs the cover search in the plugin run.

## M1b (from 2026-12-08)

197. **A shell is read from walls that pair up at one thickness, and wins when it explains as much.** *(2026-12-08)*
    - An outer plane (one the whole part lies behind) pairs with an inner plane facing the other way `t` further in; an outer cylinder with a coaxial inner one `t` smaller. The thickness is the `t` most inner area pairs at. The openings are rims: planes whose outer loop runs along paired outer walls and whose inner loop along inner walls. Inner blends that are outer blends offset by `t` (a box's R6 corners come out R4 inside) are the shell's.
    - Read only where it is clearly one: three pairs or more (two with a floor), a wall no thicker than a tenth of the part's size, a cavity at least four walls deep. A washer or a plate with a window stays an extrude with a cut.
    - A tree with the shell is grown alongside each plain one. When both explain the same area, the shell tree wins whatever the feature counts, as the inner faces at one thickness are how a shelled part was made. The shell goes straight after the base, with the outer blends it offsets before it; whatever stands inside (ribs, bosses) comes after it, and cuts whose floor is the shell's inside are not considered (the shell made that cavity).
    - A rib spanning between two walls is a boss whose profile's ends lie on the walls it meets (its top's concave runs), not bridged across them.
    - *Else:* a shell only when it also gives fewer features (it ties with base + pocket on a plain box, and loses on a box with rounded corners, whose inner rounds count as a fillet in the plain tree).

198. **A pattern round part of a circle spans from the first copy to the last.** Holes or prisms evenly spaced on an arc (not a full turn) are one feature and a circular pattern whose angle is the spread from the first to the last (SolidCraft's partial pattern puts copies at both ends), named `<feature>_angle`. The seed is the first counterclockwise, the axis along the sketch's normal. *(2026-12-08)*
    - *Else:* only full circles (partial-bolt-circle's five holes stayed five points of one hole feature).

199. **A base centred on the origin is drawn symmetric about the sketch's axes.** A rectangle whose middle is the origin gets its opposite sides symmetric about the sketch's x and y axes, so it stays centred when its sizes change. Applied only where the drawn sketch's axes are the Program's (a sketch on a world plane, not moved onto a face's own axes); a symmetry SolidCraft refuses is left to auto-constrain. *(2026-12-08)*
    - *Else:* auto-constrain alone, which fixes a corner, so the part grows from that corner.

200. **Drafted walls are a tapered extrude, not a Draft feature.** *(2026-12-08)*
    - Planes leaning up to 15° from the direction, and cones round it, are walls; their traces are taken at the level wanted, so the profile is drawn where the sketch is (a boss's foot, a pocket's mouth) and the extrude tapers to its end. Every wall of one feature must lean by the same angle. The angle is named `<feature>_draft_angle`.
    - Fewest features (decision 172): the goldens' drafted parts were made as an extrude and a Draft, two features where one tapered extrude makes the same faces. The Program and builder have a Draft feature for agents, and for later parts whose walls lean by different angles.
    - *Else:* an extrude and a Draft feature, as the golden designers did (G2 would score drafted-block-foot-fillet and drafted-pocket 1.0 rather than 0.75 and 0.67).

201. **A symmetric part whose halves one sketch draws is not a half and a mirror.** The Mirror feature is in the Program and the builder, but assembly makes none: mirrored-bracket's inverted-T profile is one extrude and its two holes one hole feature, two features where the golden designer used four (half, upright, hole, mirror). A mirror is worth it only when it saves features; finding sets of features with mirror twins is left for when a part needs it. *(2026-12-08)*
    - *Else:* mirror wherever the part is symmetric (more features, decision 172 against it).

202. **A profile that is not a rectangle or a circle has its sizes named where the sketch still rebuilds when they change.** *(2026-12-08, narrowed after the first golden run)*
    - A profile of lines all along the sketch's axes (an L, a step, a T): the lengths of its lines, the longest first and then the shortest up, each kept only when it sets a width or height between two positions the earlier ones don't already tie (an L's overall length and height and its two thicknesses, not a redundant fifth side). Named `<feature>_length`, `_length_2`..., and `_height` (or `_width` on a plane whose y isn't up).
    - A slot (two lines and two round ends of one radius): its width (the ends' diameter) and its straight length.
    - Profiles with slanted sides or corner arcs are left to auto-constrain. The first golden run named those too (a hex across its flats, every arc's radius, every line's length): G5 rose to 87%, but seven parts' flex tests broke (a named length fought the constraints auto-constrain adds, so the size could not change), a star was taken for a regular polygon, and one arc size conflicted outright, ending the run. A size that can't change is no parameter.
    - The builder finds an arc by its centre and its ends (HYDRO_4's concentric arcs had all matched the first one, and the second radius conflicted, ending the run), and dimensions a distance between two curves (`to`).
    - *Else:* only rectangles and circles (G5 76% offline); or every size, with the flex failures.

203. **A shell's inside never touches its outside.** An inner face that shares an edge with an outer face is no cavity's: the spool test part (a flange with a hub and a bore) paired its flange's top with its bottom and its bore with its hub at 6 mm, and was read as a shelled hub. Inner faces beside outer ones are dropped before the shell is judged. *(2026-12-08)*

204. **Known: the face model on a shallow cone differs between the native build and the plugin's WASM.** The 3° cone test part fits as one cone natively (a tapered extrude, 100% explained) but as cone and cylinder pieces in the plugin, which then recognises nothing. Rust's maths functions differ between the two targets and the fit is borderline. The cone case stays a test of the current result (`rebuild-tapered-cone`, no body); tapers are tested on the drafted square, which builds within tolerance. Making the face model's cone fits stable across targets is a follow-up for the face model (M2 needs cones). *(2026-12-08)*

205. **Blends that make whole tangent chains are picked one edge a chain, the chain followed.** A fillet or chamfer group whose blends are all whole tangent chains (more than one blend each) picks one edge of each chain, the longest, with `tangent_chain` on, as a designer does (a box's bottom round all round from one edge). Picking every piece with the chain off built the same solid, but after a resize the picks went astray (shelled-box's bottom R2 failed the flex test, where the golden's own original, picked as one chain, rebuilds). Groups with loose blends keep a pick per blend and the chain off. *(2026-12-08)*

206. **A shell is tried on the timeline, then made with `solid.shell`.** A shell added with `timeline.add` keeps its face pick as a fixed point, so when the height changes the pick is off the top and the shell fails ("no face at"); `solid.shell`'s pick follows the face. The builder tries the shell on the timeline (a refused command would end the run), deletes the trial, and makes it with the command. Posted as tangency-labs/solidcraft#28744. *(2026-12-08)*

207. **The plugin asks for SolidCraft's most fuel, 1e13, and the designer face model may use 5 billion residuals.** The user asked not to optimise for the fuel limit, and to set it as high as it goes where that improves the output. The face model was the one place fuel limited the result (120 million residuals, decision 185, with the native tools using no limit). At up to 1,600 fuel a residual, 5 billion stay under 8e12, leaving the rest for building. Installing in the app asks the user to approve the figure; the CLI tools pass `tools/plugin-limits.json` (now 1e13). The legacy routes' budgets are left as they were (decision 173). *(2026-12-08)*

208. **Both pipelines run, and the better solid is kept (the user's direction).** *(2026-12-08, after the user said 0.8.0 "worked extremely well", that it "needs to be a combination of both", and that HYDRO_4's 0.8.0 tree, a revolve with partial-revolve lugs and slots in patterns, is how a person would make it)*
    - `rebuild` and `rebuild-mesh` build the designer tree first. Within tolerance, it is kept. Otherwise the design goes back (a checkpoint) and the routes of 0.8.0 run (turned, extrusions, sides, sections, the slab fallback). The one whose solid has less of the STL's surface beyond tolerance is kept; on a near tie (within 0.1% of the surface) the designer tree, which is then made again. The reply says which (`route`: designer or routes) and how far off each was (`compared`), with a note.
    - This reverses parts of decisions 169, 170 and 173 and DESIGN.md §2 rules 1 and 3 and §10: the routes are now the fallback when the designer tree falls short, and their features (slabs, sections, trims) can be in a default run, so G1 counts them. `legacy_routes: true` still runs the routes alone. The designer work goes on (M2–M5): each milestone moves more parts onto designer trees, which win whenever they are within tolerance.
    - *Else:* designer trees only with gaps (the user found the shapes too far off), or 0.8.0 alone (its trees are slices on most prismatic parts).

## M2 (from 2026-12-09)

209. **Partial revolves: lugs, slots and windows read from their sides.** *(2026-12-09)*
    - Round a revolved base's axis, faces that turn only part of the way round, with two planes through the axis as their sides, are one partial revolve. Its profile is a side's outline, each run traced exactly in (radius, height) from the face beside it (a small face fitted a hair off the axis traces as the line its vertices lie on). Its angle is the span between the sides, revolved symmetrically from the middle. It joins when the part has material just inside the span at a point of the profile (a winding-number test on the mesh), and cuts when that is empty.
    - Equal ones evenly round the axis are the first and a circular pattern. Named `lug_<k>_angle` / `slot_<k>_angle`.
    - HYDRO_4 becomes a revolved base and two lug sets, each patterned; HYDRO_6_1 a base with lugs, slots and bosses, each patterned. A group with more than two sides (a stepped lug) is left as a gap for now.
    - *Else:* only full revolves, the rest gaps (as M2 began).

210. **A revolve explains only the faces on its sharp profile, and keeps drawn any corner whose round or chamfer is a face of the shape.** A group of faces turning round the axis can be left out of the profile at a junction (HYDRO_6_1's lug ring); the base no longer claims those faces, so they show as gaps or are made by partial revolves. A corner round or 45° cut that the blend finder did not take as a blend stays in the sketch: no Fillet or Chamfer feature would bring it back. *(2026-12-09)*

211. **A base of separate rings stays several bodies until a join merges them.** A revolved profile of loops apart makes several bodies; the designer run keeps them all and gives every join (a bridge, a spoke, a boss) all of them as targets, so it merges them, as the turned route did. Before, everything after the base was built on the first ring only (HYDRO_6_1's disc and its 54 holes went missing, 40% off). *(2026-12-09)*

212. **A rib or spoke spanning between walls of the part joins it, even standing on nothing.** A prism whose profile ends on the walls it meets (its top's concave runs) is a join onto those walls, sketched at its far end, when it has no face to stand on (a spoke flush with the part's bottom between two rings). HYDRO_4's spokes still aren't read: their sides slope at 45°, past the 15° a tapered extrude takes. *(2026-12-09)*

213. **Known, for later:** HYDRO_5's barrel-like cylinder is fitted as a torus, because a few fillet triangles of its long tessellation strips landed in its face; its turned profile then has a corner off its faces, and the designer finds no revolve (the routes build it within tolerance). Face segmentation on sliver triangles is the fix. *(2026-12-09)*

## Goldens like the HYDRO parts, and SolidCraft 0.59.0 (2026-12-09)

214. **SolidCraft 0.59.0** (release, 8 Dec) is the default CLI, as the newest-release rule says. *(2026-12-09)*
    - Downloaded from the release, its checksum checked against SHA256SUMS.txt (a848031b…), and unpacked to `C:\dev-ai\solidcraft-0.59.0\cli`. The defaults are switched in `build.sh`, `golden/run.py`, `tools/rebuild.py` and `tools/probe/run_probe.py`.
    - `./build.sh` passes on it: the unit tests, clippy, `plugin check` and 68 of 68 plugin tests.
    - What 0.59.0 changes for the plugin:
      - joins and cuts of crossing cylinders that were refused now build (cross holes, branch tubes);
      - variable rounds build in more places;
      - a chamfer on a modelled thread's rim builds.

      Designs saved by 0.58 rebuild once when first opened.
    - **Rerun on it:** goldens 1–96 come out exactly as on 0.58.1 (90 of 96 match), and so do the user's twelve STLs. Their runs took longer that evening, but timing the same STLs on both releases gave the same times: the computer's load, not a SolidCraft slowdown.
    - *Else:* stay on 0.58.1 until M2 ends. The rule is always the newest release, and tier D (decision 215) is frozen from 0.59.0, whose designs open fully only in 0.59.0 and later.

215. **Golden tier D: twelve hydroponic-system parts like the user's HYDRO parts, added beside tiers A–C rather than replacing them.** *(2026-12-09, at the user's request for goldens "like the hydro project models", generated in SolidCraft, exported as STLs, rebuilt and compared with the originals, and "more complex")*
    - **What the HYDRO parts share** (read from their face models): a 75 mm tube with a 2.5 mm wall, joined by three-lug bayonets; 45-degree shoulders and chamfers, for printing. The family includes:
      - a hub with three branches rising at 45 degrees;
      - a funnel of 40-degree cones with a hub and four spokes whose sides slope 45 degrees;
      - a ring with a perforated disc of 54 holes and windows;
      - a cap with six holes and lugs.
    - **Tier D is an original system in that style, not copies.** "TS-60" is a 60 mm tube with a 2.5 mm wall, three bayonet lugs in each socket, three L-grooves (an entry slot and a partial-revolve groove) on each spigot, and 45-degree shoulders. The twelve parts (97–108):
      - a tower segment with four 45-degree planting ports, and a three-way hub with three 45-degree branches and an O-ring groove on each, both shelled;
      - a funnel with a spoked drip hub and windows;
      - a perforated strainer (37 holes in rings);
      - an end cap with a hose barb, grip ribs and vents;
      - a 90-degree elbow (a partial revolve of the tube's ring);
      - a 60-to-40 reducer with filleted cone corners and ribs;
      - a pump impeller with six curved vanes and a D bore;
      - a bulkhead fitting with a modelled M24x1.5 thread, and its gland nut with a tapped hole;
      - a net cup with wall and floor slots;
      - a sensor lid with mirrored flats, a counterbored side port, a tapped top boss and a mounting ear.
    - **Drawn as a designer would.** Each part starts from a turned base. Then come branches and ports (joined and patterned), shells, partial revolves for lugs, grooves and windows, extrude cuts for slots, hole rings (a hole and a circular pattern), ribs, threads, fillets and chamfers. That is 6 to 16 features a part, 116 in all; tiers A–C average about 3.5.
    - **Checked before freezing:**
      - each part makes one closed body;
      - every feature's volume change was compared with a hand calculation: each lug +84.04 mm³, each entry slot −171.35, each hole of a 2 mm floor −19.24, the impeller's vanes and D bore, the bulkhead's bore (π·5²·55) and O-ring groove (π(16.5²−13.5²)), and the lid's mirrored flat;
      - every part was rendered.

      Two parts changed before freezing. The tower's ports went from 70 to 85 mm and the hub's branches from 75 to 90 mm (the hub from 100 to 110), so they stand clear of the tube. The hub's branch groove had cut 42 mm³ into the hub's wall.
    - **Frozen from SolidCraft 0.59.0.** `golden/freeze.py` now records the release in each new manifest entry. The goldens repository's README lists tiers B–D, and the new parts are committed there (1c846a1), not pushed. `golden/run.py`'s report gains a table of the gates for each tier.
    - *Else:*
      - (a) Replace tiers A–C. They guard every feature kind against regressions, and frozen parts never change: a result is comparable only while its part stays the same.
      - (b) Copies of the user's HYDRO parts. The user's STLs are never committed or uploaded, and the goldens repository is public.
      - (c) Fewer, bigger parts. Twelve keep each kind of HYDRO feature in two parts or more, and the tier still runs in well under an hour.
    - **First results (plugin 0.12.0, SolidCraft 0.59.0):**
      - 1 of 12 match the original's shape (tiers A–C: 90 of 96). The impeller matches as a designer tree.
      - The strainer keeps a designer tree at 1.6% off (its routes 3.6%).
      - Seven parts fall back to the routes, mostly stacks of section extrudes, and three runs end on a refused command.
      - Tree similarity is 0.237 and named sizes 9.7%, against 0.67–0.93 and 70–86% on tiers A–C.

      Decision 216 lists what the tier shows.

216. **Known, found by tier D, to fix next:** *(2026-12-09)*
    - **The combined pipeline's comparison counts only the STL's side.**
      - `off_share` is the share of the STL's surface beyond tolerance, and the check samples the STL at its vertices.
      - A slot whose walls have every vertex on surfaces the rebuild also has is invisible to it. So a rebuild with the slots left uncut scores 0%.
      - The net cup's routes kept a solid cup (+24% volume, up to 2 mm off the original) over the designer tree (11.1%), though the plugin's own verdict said "outside tolerance".
      - The fix: judge both ways, counting the rebuild's surface beyond tolerance too.
    - **Three refused commands end runs (#25682):**
      - the end cap: a counterbored hole starting in the air (the cap's open interior read as a 49.6 mm counterbore of the 7 mm drain);
      - the reducer: the routes' section on a plane that misses the part (`sketch.fit_curves_to_section`), though the designer tree had explained 97% of it offline;
      - the sensor lid: a circular pattern the kernel's check refuses (B-spline cusps).

      Each needs a check, or a timeline trial, before the command.
    - **Recognition gaps** (the designer's share explained, offline):
      - A turned base whose round faces are broken by patterned ribs, flats or a port is read as extrudes: the end cap (93%, but as 20 extrude features) and the sensor lid (20%).
      - Branches and ports on other axes: the tower 72% and the hub 63% (M3).
      - The elbow's bend, a ring revolved about an axis off the tube's: 19.5%.
      - Threads: the bulkhead 44% and the gland nut 0% (M4).
      - The funnel's spokes, whose sides slope 45 degrees: 96%, as on HYDRO_4.
    - **What works:**
      - The impeller matches: a designer tree with its curved vanes, balance holes and D bore.
      - The strainer keeps a designer tree at 1.6% off: a base revolve, lugs, windows and holes, each patterned.
      - Offline, the designer reads the tower's and the hub's turned base, shell, lugs and bayonet grooves.

## A general approach, and SolidCraft's bugs left to SolidCraft (2026-12-09)

217. **SolidCraft's bugs are fixed in SolidCraft, never worked around in the plugin. A golden that a SolidCraft bug fails is on hold until a release fixes it.** *(2026-12-09, the user's direction)*
    - **A SolidCraft bug** is a command that is valid by its contract (its schema and documented rules) and makes geometric sense, but that SolidCraft refuses or builds wrongly. When the plugin meets one:
      - it is reduced to a minimal reproduction, and posted on GitHub after a search (the post-issues rule);
      - the part goes in `golden/holds.json` with the issue, and leaves the gates and the default run;
      - `python -I golden/run.py --held` runs the held parts again on each new SolidCraft release, and an entry comes out once its part passes.
    - **A command the plugin gets wrong** (invalid input, a wrong reading) is the plugin's to fix. None of tier D's three failures is SolidCraft's:
      - the end cap's counterbore began in the air, and once moved onto the first face it would have cut into the cap's top;
      - the reducer's section plane missed the part;
      - the sensor lid's refused pattern is still to be classified.
    - **Using SolidCraft as documented stays:**
      - `timeline.add` as a trial (what #24815's fix made it);
      - holes started on a face;
      - fillet `fit: reduce`;
      - expressions sent as text;
      - replies kept under the documented 1 MiB and model.mesh caps.
    - **Workarounds for its bugs go,** and the parts that need them go on hold:
      - decision 206's shell made outside the timeline (#28744, fixed upstream on 9 Dec, not yet released);
      - the parked trials of joins and cuts (#25682);
      - the 0.05 mm push past a face for cuts (#2963);
      - the loose-sketch retry (#22139);
      - the stepped mesh refining (#25864).

      They come out with the rework of decision 219, and no new ones are added. `docs/solidcraft-notes.md` lists each.
    - *Else:* keep working around SolidCraft's bugs. The user said not to: SolidCraft is to be fixed instead.

218. **The rebuilt tree need not be the golden's own: it must resemble how a person would design the part.** *(2026-12-09, the user's direction)*
    - Tree similarity to the original (G2, the Jaccard index of feature-kind counts) stops being a target. It marked down trees that are as good or better: one Hole feature for equal holes, a hole drawn into a revolve.
    - **In its place:**
      - **Face-kind agreement.** SolidCraft names each face of an original by the feature that made it and its role (`F2:side:l4`). Each face of the original is matched with the rebuilt feature that explains it, and the two agree when their kinds are compatible (a hole and a revolved cut of a cylinder, a pocket and a cut). The measure is the share of area that agrees.
      - **Designer-likeness checks on any part, golden or not:**
        - designer feature kinds only;
        - one base that is the main body;
        - repeats as patterns or mirrors;
        - holes as Hole features;
        - blends as Fillet and Chamfer features at the end;
        - every feature explaining a coherent set of faces;
        - sketches fully defined, with key sizes named;
        - the flex test passing.
    - G1 and G3 to G7 stay as they are. The runner change comes with decision 219's rework.
    - *Else:* keep G2 as a target, which rewards copying one designer's habits.

219. **The tree is found by trial and error, as analysis by synthesis.** *(2026-12-09; proposed, then adopted as the design and plan when the user asked for the documents to reflect it: DESIGN.md §4 and §8, milestones T1–T6)*
    - **Proposals.** Recognisers propose features, with alternatives wherever a reading is uncertain instead of one guess. Examples:
      - a turned body whose round faces are broken by ribs: a revolve of its whole envelope;
      - an interior: in the revolve's profile, or a hole, or a shell;
      - a "chamfer": a blend, or a face of the shape.

      Axes and directions found in the face model give branches their own axes, and torus faces give an elbow's bend axis. Any region still unexplained gets generic designer features fitted to it: one extrude along a found direction, one revolve about a found axis, or a loft. Never slabs.
    - **Tests.** Each candidate tree is scored in the plugin's own geometry: sample points on both sides of the STL's surface and through its volume, each classified as inside or outside the STL (its winding number) and inside or outside the tree. The tree's features are solids a point is easily tested against. Two-sided by construction, this catches filled-in slots and missing bosses alike. Blends are left a tolerance band and checked by the kernel.
    - **Search.** Beam search in a designer's order (base, joins, cuts, holes, patterns, shell, blends), scored by:
      - fit;
      - a designer-likeness prior (the checks of decision 218, plus conventions: a revolve for turned parts, a shell for even walls, patterns for repeats, principal planes);
      - fewest features.
    - **Verification in SolidCraft.** The best trees are built feature by feature through `timeline.add` trials and measured both ways with `inspect.classify_points`, then with the exact check.
      - A feature SolidCraft refuses sends the search to its next alternative.
      - A valid feature refused by a SolidCraft bug goes to decision 217's rule.
    - **Clean-up.** The finished tree is cleaned up under the same test: repeats into patterns, features a designer would draw in one sketch merged, sizes named.
    - **Why this is general:**
      - proposals only need to include the right reading, not pick it;
      - the STL decides between them;
      - the same code serves goldens and real parts.

      It fixes the one-sided comparison of decision 216, the end cap's wrong counterbore (it would be scored worse than the revolve), the Dyson mount's walls taken for chamfers, and the greedy base choice. It also makes the 0.8.0 routes' role (decision 208) a proposal source rather than a whole-part fallback.
    - **Cost.** An offline test of a tree is about 10^7–10^8 point-feature operations: under a second, and thousands within the 1e13 fuel. SolidCraft is used only for verification, a few builds a part.
    - **Not covered.** Trial and error chooses among proposals; it does not invent feature kinds. Threads (M4) and lofts (M5) still need proposal generators, and branches and elbows need the axis finder above.
    - *Else:*
      - (a) More hand-written rules per failure: golden-tuned, and brittle on real exports.
      - (b) Blind trial and error over trees: the search space is far too large.
      - (c) Every trial built in SolidCraft: about a second each, so hours a part.

220. **When the plugin can't choose between designs, it asks the person, and only then.** *(2026-12-09, the user's direction; DESIGN.md §4.9, milestone T5)*
    - **It asks only when all of these hold:**
      1. two or more complete trees each pass the two-sided check, or tie on it;
      2. the designer-likeness score and the conventions (fewest features; decisions 172 and 187's ties) can't separate them;
      3. they differ in what a person would see when editing the part: the base feature (its kind, axis or profile), which features there are, or what is a pattern, shell or mirror. Sketch planes, dimensions and names never ask: conventions settle them;
      4. a person is running it in the app. Scripts, MCP calls and the golden runner never wait.
    - **How it asks:**
      - It always finishes building its best tree first, so nothing waits half-built, and one Undo goes back.
      - It asks at most one question a run, the closest call, with two or three options. Other near-ties are listed in the reply as alternatives, not asked.
      - **In the app,** the question is SolidCraft's documented follow-up form (`forms@0.1`, in SolidCraft since 0.50.0): a plugin may ask for a filled-in form that opens after a successful interactive run. The form says what was built and what the alternative is, in plain words, with the features that differ. Apply rebuilds with the chosen option; Cancel keeps what was built.
      - **Over MCP or in the Assistant,** the reply's `choices` lists the question and its options and marks the one built. The agent asks the person only when the reply says a person is needed, then calls `rebuild` again with `choices`. The same STL with the same choices always gives the same tree, and `choices` can be given up front.
    - **Kept rare.** The golden runner counts the questions a run would have asked. The target on goldens is none: their designs are known, and conventions should settle them. A question that keeps coming back across parts is a missing convention, so the convention is added instead of asking.
    - *Else:*
      - (a) Never ask, always pick by score. The user wants a say when the plugin is unsure.
      - (b) Ask at every near-tie. Too many questions: the user said only when absolutely required.
      - (c) A docked panel of choices (`ui@0.1`). More machinery than a rare question needs.

## T1: measured both ways, workarounds removed (2026-12-10)

221. **T1, part 1: results are measured both ways, G2 is face-kind agreement, and four SolidCraft workarounds are gone (plugin 0.13.0).** *(2026-12-10)*
    - **The STL's test points** (`stlr-core::sample`). Each sampled facet gets a point on each side, standing off twice the tolerance plus its own sag, labelled by construction. A point is kept only while its own facet is still the nearest. Volume points on a jittered grid are labelled by winding number. The check classifies them against the solid (`inspect.classify_points`) and reports `both_ways`: the area whose points the solid holds on the wrong side (missing, extra), and the volume.
    - **The choice between the designer tree and the routes** takes the largest of:
      - the STL's area beyond tolerance;
      - that surface share;
      - the volume share.

      It is capped at 1. A facet wrong on one side counts its whole area, so an uncut slot counts in full.
      - *Else:* the area share alone (the routes' solid net cup scored 5% where its slots are 10% of the surface); or a weighted sum (no basis for the weights).
    - **What it changed on the goldens:** no match changed. The net cup's routes now score 11.6% off, not 0%. The designer tree scores 20.4% both ways, so the routes are still kept. "The net cup keeps its slots" waits for T3–T4's proposals and search; the measure now tells the truth about both.
    - **On the user board:** HYDRO_4 and HYDRO_1 now keep the routes' trees. HYDRO_4's designer tree left its sloped spokes and a cone face as gaps (2% short, 5.8% off both ways), which the STL-side measure read as 0%. The routes' tree (1.6%) is the revolve with patterned lugs the user called designer-like (decision 208). The new 3-Way Planting Module is nearly all gaps (T3).
    - **Known blind spot:** a sheet of no thickness (boss-on-slope: volumes equal, a face 6 mm off) is seen only by the vertex check's rebuilt-to-STL side, whose verdict already says "outside tolerance".
    - **G2 is face-kind agreement** (decision 218), in `golden/face_kinds.py`. SolidCraft names faces by timeline feature id (`F2:side:l6`), and the `.sc` file's document.json gives each id's type and operation. Each face of the original is matched with the rebuilt face on the same surface (through a point on it; a cylinder's centroid is on its axis) and nearest by centroid. The share is the area whose features agree in kind:
      - every cut and hole is one kind;
      - extrude and box adds are one kind, revolve adds another;
      - a cylinder primitive is either;
      - patterns and mirrors count as their seeds;
      - fillet, chamfer, shell, draft and thread are each their own.

      An original scores 1.0 against itself. The Jaccard index of kind counts is still reported beside it. G8 counts `choices.person_needed` (0 until T5).
    - **Removed** (decision 217's list):
      - the shell made twice, now kept as tried on the timeline (#28744);
      - joins and cuts tried parked through `inspect.parameter_variants`, now moved into place and tried with `timeline.add` (#25682);
      - the 0.05 mm push of cut sides in the sides and turned routes (#2963);
      - `loose_sketches`, gone from the dialog and tools/rebuild.py; a recipe asking for it is refused (#22139).

      On the goldens only the shell's removal showed: open-box, rect-tube, shelled-box, shelled-box-ribs and shelled-box-bosses still match, but each fails one flex test. #28744's fix was merged after 0.59.0, the newest build, so the five are on hold (golden/holds.json).
    - **Kept: the check's mesh refined in steps of at most 15% (#25864).** It only keeps `model.mesh` under its documented 16,384-triangle cap, like the reply-size guards, and changes no feature. One coarse mesh was tried: the rebuilt-to-STL side then read 0.11–0.21 mm on curved faces, and five plugin tests that match failed. The table in docs/solidcraft-notes.md says so.
    - **Still open in T1:** the three tier-D runs ended by a refused command (end cap, reducer, sensor lid; decision 216) need checks before the command, or a hold if SolidCraft's. Tier D's 0.46 face-kind agreement is T3's work.

222. **T1, part 2: no tier-D run ends on a refused command any more (plugin 0.13.1).** *(2026-12-10)* Each of decision 216's three was the plugin's own input or a command sent without a trial:
    - **End cap: a counterbore checked against the material before `solid.hole`.** The cap's open interior was read as a 49.6 mm counterbore, 20 mm deep, of the 7 mm drain. The barb wasn't built, so the body was solid for exactly 20 mm along the axis. The counterbore would have consumed the whole hole, which `solid.hole`'s documented rule refuses.
      - The builder now samples down the counterbore and just past its floor. It also checks the documented rule: wider than the hole, and shallower than a blind hole.
      - A reading that fails is left out, and its faces become a gap.
      - *Else:* drop counterbores much wider than their hole in the recogniser (a guess at a ratio, not general).
    - **Reducer: a rebuild's section is read only where the plane crosses the rebuild.** The sides route reads the rebuilt body's section to compare it with the STL's. The rebuild was shorter than the STL, so the plane, inside the STL's extent, missed it.
      - The guard now also checks the body's own box along the plane's normal.
    - **Sensor lid: circular patterns are timeline trials.** `solid.pattern.circular` refused by SMLib's check ended the run (#25682). Patterns are now added as timeline features (names accepted), so a refusal comes back as a reason.
      - The pattern's copies, or a patterned hole with its seed, become a gap.
      - Its sides route also drew an arc whose centre was not a number (sent as null, refused). `draw_mapped` now returns an error the route falls back from.
    - **Results:** all 12 tier-D parts run to the end. G2 on tier D is 0.512, from 0.463; the other tiers are as on 0.13.0, and no part changed its match.
    - **Open:**
      - The sensor lid's designer pattern ("Step 3 pattern") is refused with B-spline cusp failures. It is a suspected SolidCraft bug, to reproduce from scratch before posting. The part is not held, because its designer tree explains only about 20% of it: recognition is the bigger gap (T3).
      - The sensor lid's `analyse` runs past the 30 s guest time (7.9 s natively, 189 faces from 35k triangles): speed work for T3–T4.
      - The legacy sides trims tried in place are now refused in a few places ("faces that bound no material", coincident edges), where the parked copies were not. They are reported and left out; the routes are not extended (§10).

## T2: the tester (2026-12-10)

223. **T2 done: the plugin tests a Program's solid at any point in its own geometry, three-valued, and agrees with SolidCraft on every matching golden (plugin 0.14.0).** *(2026-12-10)*
    - **`stlr-core::evaluate`.** Each feature is a solid a point is tested against, combined in order (new, join, cut, intersect, trim). The answer is in, out or unknown:
      - extrudes: the even-odd material of the sketch's loops, or the regions its points pick; every extent; taper as an offset with the height;
      - revolves: radius and height into the profile, angle against the span;
      - holes: bore, counterbore, countersink and drill point, at every start of their pattern;
      - patterns and mirrors: the point mapped back through each copy;
      - shells: a point of the body is wall when a face other than an opening lies within the thickness along one of 26 directions. An exit counts as through an opening only on its plane and going across it.
      - Unknown: a band round each blend's sharp edges and a wedge round each drafted face; section sketches and loose curves.
    - **Blend bands come from the blend's corner angle.** A round meets its faces r / tan(a/2) from the sharp edge.
      - The angle a is read on a circle round the edge's middle, on the body before any blend, plus 10%.
      - A chamfer's band is 1.5 times its larger distance.
      - Blend features now record the sharp edges they round in `explains.sharp_edges` (polylines of at most 64 points). The builder still picks edges by `edges`. A Program without them gets a ball round each picked point.
      - *Else:* a fixed band of 1.5r missed the star plate's 36-degree points (3.1r). A fixed 4r passed but left 25% of points unknown, up to 92% on filleted parts: too blunt for the search.
    - **Sizes** are evaluated from the parameters, with + - * /, a leading minus, brackets and mm or deg (the drafted goldens use `-name`).
    - **The check** (`golden/tester_check.py`, the `tester` example): the STL's test points, classified by the tester and by `inspect.classify_points` on the rebuilt body.
      - All 84 matching goldens agree at 99.9% or better: 100.000% of 309,500 points.
      - The tester leaves 7.9% of points unknown on average. The most is rect-tube's 51% (a 5 mm round and a 3 mm shell on a 40 mm tube).
      - It takes at most 1.5 s a part, natively.
    - **Next (T3):** proposals, then the search that uses this tester to score candidate trees both ways (T4).

## T3: proposals (from 2026-12-10)

224. **T3, part 1: the designer's trees are measured offline both ways, and the best few starting bases are built and the nearest kept (plugin 0.15.0).** *(2026-12-10)*
    - **An offline measure.** `evaluate::score` classifies the STL's test points with the tester (T2) and compares them both ways, with no SolidCraft. The `tree` example prints it, and `golden/offline_score.py` runs it on every golden (golden/reports/offline.json), or with `--user` on the user's STLs (kept outside the repository).
      - Faces explained is not fit: ribbed-tray and rail-frame "explained" every face and were 69% and 51% off. A base drawn from an end rib's outline fills the space between the ribs.
      - The baseline: 88 of 108 goldens fit offline (under 0.1% both ways).
    - **The base: the best few tested, not the first.** `choose` ranks every starting base by its cover, as before. `assemble` builds the first four and keeps the one the tester finds nearest the STL (the larger of the surface and volume shares). It keeps the earlier one unless a later one is 0.1% nearer, and stops at the first that fits. It is the first piece of T4's search, taken now because the proposals were already there.
      - Offline: 89 fit, and hinge-leaf now fits. Rail-frame goes from 51% to 4.8% off, ribbed-tray from 69% to 22%, the end cap from 47% to 35%.
      - *Else:* score every start (up to 8 bases, each with each shell): up to twice the time for the few parts where the fifth or later wins.
    - **The STL's test points are sampled once per part,** and on a closed mesh the volume points are classified a column at a time: one ray up each column, its crossings signed by the facets' facing. The sum above a point is its winding number, so overlapping shells count as inside, as they did. Golden arch-rack (79k facets): 11 s to 1.5 s natively.
      - *Else:* parity of the crossings. It would read a region covered by two shells as outside.
    - **In SolidCraft:**
      - No golden changed its match (91 of 108).
      - hinge-leaf now keeps a designer tree within tolerance.
      - Rail-frame's designer tree is 4.8% off there too, matching the offline score, but the routes are nearer (0.45%).
      - Tier D keeps 3 designer trees, not 5. Funnel-spoked's tree did not change, but its volume share moved with the volume points' new positions (0.8% to 2.5% offline; 9.3% against the routes' 5.9% in the plugin).
      - The user board keeps the same tree on every STL. 18 DP's designer tree went from 26% to 16% off.
    - **Known:**
      - About 1,000 volume points make the volume share noisy on parts that fill little of their box, enough to flip a close designer-or-routes choice. More points, or points only near the part, are for T4.
      - The user board's run times roughly doubled on every STL, including ones whose trees did not change. That points at the machine's load, not this change.

225. **T3, part 2: a clean-up drops features that make the tree worse, turned profiles close across broken corners, and the runs go in parallel (plugin 0.16.0–0.17.0).** *(2026-12-10)*
    - **Clean-up** (DESIGN.md §4.8, brought forward). After the base is chosen, each feature other than a blend is tried out of the tree, with the patterns and mirrors that copy it. The removal is kept when the tester finds the tree at least 0.1% nearer the STL. The removed feature's faces become a gap. At most 30 trees are tried.
      - A removal must not make the surface share worse, nor leave more points unknown. Without that guard the user's Extruder Cable Holder traded surface for volume (76% to 85% off). 18 DP's unknown points rose from 2% to 46%: a dropped feature left a blend's corner unreadable, its band widened, and fewer known points looked like a better fit.
      - Offline: the end cap went from 35% to 3.2% off (a "step" cut through its top plate dropped), the reducer from 25% to 4.9%, ribbed-tray from 22% to 11%.
      - In SolidCraft (0.16.0) the end cap and the reducer keep designer trees: 3.6% and 4.2% off, against the routes' 7.4% and 4.6%. Tier D keeps 5 designer trees, from 3. The user board is unchanged.
    - **Broken corners in a turned profile.** A corner's chamfer or round that flats or a port cut doesn't turn all the way round, so the side and the top it joined never met. The profile couldn't close, and no revolve was proposed (the sensor lid: "no piece of the profile is left").
      - Two straight groups (radius, height or slant) with an end that meets nothing now meet where their lines cross. It must be past both ends, within 5% of the profile's extent.
      - Unit tests cover a bridged chamfer and two ends too far apart.
      - Offline: the sensor lid went from 95% to 19.5% off, with 77% of its faces explained (from 8%), on a revolved base. In SolidCraft (0.17.0) it keeps a designer tree at 20.5% off, against the routes' 87%, and its flex failure is gone.
      - No other golden or user STL changed.
    - **Results, 0.17.0:**
      - 91 of 108 match, as before.
      - G1 86 of 103 (from 83 on 0.15.0); G2 0.905; G7 99 of 103.
      - Tier D keeps 6 designer trees, and its face-kind agreement is 0.574.
    - **Runs in parallel** (the user's request). `golden/run.py`, `golden/tester_check.py`, `golden/offline_score.py` and `tools/user_runs.py` take `--jobs N`. Each part or STL runs in its own folder and SolidCraft process, and `tools/rebuild.py` gained `--plugins` for that.
      - With 14 jobs on this 16-core machine, all goldens take about 12.5 minutes (sequential, about 45) and the user board about 12 (sequential, about 70).
      - Each part's own time is about 50% longer from sharing the CPU, so one job is for when timings matter.

226. **A sketch is drawn with the numbers a person types: two decimal places in mm (issue #15; plugin 0.17.1).** *(2026-12-12)*
    - **What is rounded** in the designer tree: where a profile's lines along the axes lie, its arcs' centres and radii, a circle's centre and diameter, the levels a prism runs between, and the points of holes in no pattern. SolidCraft's auto-constrain measures the sizes that have no name off the drawn points, so rounding only the named sizes would leave most of them long.
      - *Else:* round every corner. A hexagon's corners are not round numbers, and its sides would come out unequal.
    - **Points keep nine places, not six.** SolidCraft measures an arc's radius from its end points, and ends on six places made a 6 mm radius 5.999999.
    - **A half step goes away from zero:** 3.175 is drawn as 3.18. A circle types its diameter, so a 6.35 mm circle stays 6.35.
      - *Else:* allow a third place where the value ends in 5. The user asked for two.
    - **An outline keeps its fitted numbers** when rounding would move a joint more than half the tolerance, slant a line that runs along an axis, or undo parallel, square or equal slanted lines.
    - **A tolerance under 0.025 mm keeps the finer steps,** as half of 0.01 mm would be too large a share of it.
    - **Not rounded:** the sizes of Hole, Shell, Fillet and Chamfer features, pattern spacings, and corners between slanted lines.

227. **A cut's regions are found in the sketch's own frame (issue #15; plugin 0.17.2).** *(2026-12-12)*
    - A sketch on a face has the face's origin and axes. The points that name a cut's regions were read as if the sketch had the Program plane's. Typed levels (decision 226) put more sketches exactly on their face, and the user's 18 DP lost five pockets.
    - **When the face's outline splits what was drawn,** the sketch goes on the plane instead, as a join's does.
      - *Else:* leave the cut out, as before. Its material would stay in the solid.

228. **The routes' sketches are typed too (issue #15; plugin 0.17.3).** *(2026-12-12)*
    - **Typed:** the slabs' outlines, the turned profile, its bridges and lugs, the side trims' outlines, and the levels between slabs.
    - **Levels and outlines go together.** With only the outlines typed, a side's edges lay microns off the faces they meet, and SolidCraft refused more trims.
      - *Else:* leave the levels as read, and type only the outlines.
    - **A trim's region is tested by a point inside it** where its outline chains, not by its centroid: a bent region's centroid can lie outside it.
    - **No region is cut that is larger than the whole difference of the two outlines.** Where that difference can't be worked out exactly, it is sampled on a grid. Without this, 18 DP's first Z trim cut an L-shaped wall (2,200 mm³ instead of 300).

229. **Dimensions that follow from others are round too, where the sketch takes it (issue #15; plugin 0.17.4).** *(2026-12-12)*
    - Auto-constrain picks what to dimension. Some of what it picks is long though the points are round: the length of a slanted line, or of a line that ends on an arc.
    - **What is round is dimensioned first,** in a sketch where auto-constrain alone leaves something long: radii, centres, the run and rise of slanted lines, then corners. Auto-constrain does the rest. The choice with fewer long dimensions stays.
      - *Else:* always dimension this way. Sketches that were fine would lose the plain lengths a person gives them.
    - **A dimension that is still long takes its value at two decimal places,** and SolidCraft solves the sketch again with its constraints kept.
      - **Only in the designer tree.** In the routes' trees no point moves, and a dimension that is still long stays. Their slabs and trims touch each other, and moved by up to 0.01 mm they made three of the user's STLs fit worse: 18 DP went from 6.1% to 7.4% off, second_box from 7.3% to 8.5%, perno stond from 3.9% to 4.4%.
        - *Else:* round them there too. Long dimensions on the user board would fall to 22%, not 46%.
      - No point may move more than 0.2 of the tolerance (0.01 mm), and no round coordinate may move off its number. Without the second rule, the gusset's slanted edge at 42.43 put a corner at 40.005, and the dome of golden domed-knob left its axis.
      - Each group of up to 16 is tried in a copy of the design first (`inspect.parameter_variants`). About one sketch in ten has a group that conflicts with its constraints, and a refused `parameters.change` would end the run. A group that fails is halved; at most 30 groups are tried in a sketch.

230. **Long dimensions are a gate, G9 (issue #15).** *(2026-12-12)*
    - **What is counted:** sketch dimensions in mm that are not a whole number of hundredths. Angles and driven dimensions are left out. Only the solver's last-digit noise, under 0.000000001 mm, is let through, as in the plugin's own rounding.
      - *Else:* let through 0.00001 mm. That hid 161 dimensions on the user board, such as a 1 mm radius measured as 0.999993.
    - **The target is none,** as issue #15 asks, though the routes' trees keep theirs (decision 229). So G9 fails today, as G1 does, and shows how far off the set is.
      - *Else:* set the target at today's count. A target that follows the result would hide what is left.
    - **What stops them creeping back** is the comparison with the last commit: a golden run ends by naming each part that has more long dimensions than the committed results.
    - **The user board counts them too,** in two new columns of `tools/user_runs.py`.

231. **Equal holes are split into rings before they are left as points (issue #16; plugin 0.17.5).** *(2026-12-13)*
    - A group of equal holes was tested as one row, grid or circle. Three rings round one centre are none of these, so every hole became a sketch point with two dimensions: 54 points on the user's HYDRO_6_1.
    - **Now each ring of three or more evenly spaced holes is one hole and one circular pattern,** in the designer tree and in the routes. The holes in no ring stay as points. A group that makes one pattern is drawn as before.
    - **The rings must take in at least two thirds of the group.** Four holes of an uneven field can be evenly round its middle by chance, and one pattern among many loose points reads worse than points alone.
      - *Else:* pattern any ring found. A 4 × 4 grid that lacks a hole would become one ring of four and eleven points.
    - **Rows are not split out.** No part is known that needs it.

232. **Rings of one size share their sizes (issue #16; plugin 0.17.6).** *(2026-12-13)*
    - Each ring split from one group had a diameter parameter of its own, so a person had to change three numbers to resize HYDRO_6_1's holes. Its rings now use one diameter, with one depth, counterbore and countersink where they have them.
    - **In the designer tree and for `build`, a parameter that several features use is added once.** The builder used to copy it as `_2`, `_3`, for every later feature. This also covers a Fillet or Chamfer made edge by edge, whose edges now share one radius.
    - **The routes share only between equal groups of one side.** They use a name again for another size, such as each side's `hole_1_diameter`.
      - *Else:* share by name there too. A side's holes would take another side's diameter.
    - **Holes that only happen to be equal keep their own sizes,** such as a blind hole and a through hole of one diameter. Nothing says they should change together.

233. **T3, part 4: a prism on another axis than the base's is a branch, joined to the part, and trees with branches are tested beside those without (plugin 0.18.0).** *(2026-12-12)*
    - **Before,** `grow` took a second solid prism only as another base: "another solid prism is a second body". A port or a branch stands on the part on its own axis, so it was never joined. The tower segment's four ports were left out (44,800 mm² of its surface), though their prisms were among the candidates and its shell already opened at their ends.
    - **The rule:** an additive prism whose direction is more than about 25° from the base's (cosine under 0.9) may join as a branch (`Branch 1`, `branch_1_height`). The axis finder (part 3) shows these are the ports and branches: four at 45° on the tower segment, three on the three-way hub.
    - **Both kinds of tree are tested.** `choose` runs twice: grown as before, and grown with branches.
      - The four best plain trees are tested, exactly as before, then the two best trees with branches.
      - The nearest plain tree and the nearest branch tree are each cleaned up (decision 225) before the last choice. A branch tree wins only by being at least 0.1% nearer.
      - *Else:*
        - Every start grown both ways in one ranking: master's own tree fell out of the four tested (golden hinge-leaf lost its fit, 0% to 3.7%).
        - Only the nearest tree cleaned up: the end cap's plain tree is 35% off before its clean-up and 3.2% after, the branch tree 4.8% either way, so the branch tree won.
        - Every tested tree cleaned up: total time up about 7 times.
        - Only prisms with one end face as branches: it lost gusset-angle and ribbed-tray, and the hub fell back.
    - **Offline (108 goldens):** the mean surface off goes from 6.33% to 5.02%; 89 fit, as before. No golden got worse. The tower segment went from 53.5% to 3.2% off, the three-way hub from 71.7% to 12.1%, ribbed-tray from 11.0% to 2.0%, the reducer from 4.9% to 0.9%, arch-rack from 22.0% to 8.9%, the sensor lid from 19.5% to 14.2%. The user's tilted-branch part went from 59% to 11% off, and their cable holder from 76% to 60%.
    - **Time:** the analysis of all goldens took about 10% longer in total. The tower segment, which builds and cleans a 13-feature tree, takes 5.3 s natively against 2.0 s.
    - **In SolidCraft (all goldens, held parts, the user board):**
      - No golden changed its match (91 of 108).
      - G2 0.905 to 0.909, tier D's 0.574 to 0.609; G5 65.1% to 65.6%. The sensor lid's designer tree went from 20.5% to 15.3% off.
      - The tower segment still keeps the routes. SolidCraft refuses the shell after its branches ("the offset is refused at face 8"). Its base revolve is read as already hollow, and each branch prism starts 50.7 mm out along its axis, inside the tube's bore. The tester approximates the shell and doesn't see the clash.
      - The original is a solid revolve, a port joined and patterned, then a shell with six openings. Proposing that reading is a later part of #6, not a SolidCraft bug.
      - The user board keeps the same tree on every STL.
    - **Not yet:** equal branches round an axis are separate features, not one and a circular pattern (the tower's four ports, the hub's three branches). Revolved branches, where a port's own end faces close a turned profile, are not proposed either.

234. **T3, part 4b: a shelled tube with branches is also read the way the original was made: a solid revolve, the branches, then a shell open at every end (plugin 0.19.0).** *(2026-12-12)*
    - **Why:** decision 233 joined the tower segment's ports, but SolidCraft refused the shell after them. The base revolve was read as a hollow tube, its bore running from end to end, and each port's prism started inside that bore, so the ports blocked it. The original is a solid revolve, a port joined and patterned, and a shell open at both tube ends and every port.
    - **The reading** (`solid_base` in `assemble.rs`): where a tree has a shell, and its base is a full revolve whose single profile has a straight end cap at its lowest and at its highest height, a variant tree is built and tested beside it.
      - The profile's inner chain between the two caps (the bore) is replaced by the axis, so the base is solid.
      - The two end caps become openings of the shell, by a point on each.
      - Everything else stays.
      - The tester chooses, as for every other alternative (decision 219).
      - *Else:* read every shelled revolve as solid. A turned part made hollow in its revolve, with no shell, would lose its reading. Testing both costs one tree more.
    - **Offline:** only the tower segment changes. Its surface off goes from 3.2% to 3.8% and its volume off from 12% to 0%, with the original's tree. The other 107 goldens and the user's STLs are unchanged.
    - Two unit tests: a shelled tube is read solid and open at both ends; a tube with no shell has no such reading.
    - **In SolidCraft (all goldens and the held parts):**
      - The tower segment keeps its designer tree at 0.6% off, against the routes' 58%: a solid revolve, four branches, a shell open at six faces, the lugs, the L-grooves and a chamfer.
      - No golden changed its match (91 of 108).
      - G1 86 to 87 of 103; G2 0.909 to 0.917 (tier D 0.609 to 0.676); G4 90 to 91; G5 65.6% to 65.9%.
      - Tier D keeps 7 designer trees, from 6.
    - **G7 loses the tower segment** (99 to 98 of 103). Its shell's face picks stay fixed points when a branch's height moves 10%: SolidCraft #28744, fixed upstream after 0.59.0, which holds the five shelled goldens (decision 221). The tower is not put on hold: it doesn't match the original anyway, and a hold would hide this gain from the gates. When a release has the fix, its flex test should pass.

235. **T3, part 4c: equal branches evenly round an axis are one branch and a circular pattern (plugin 0.20.0).** *(2026-12-16)*
    - **Before,** each branch was a feature of its own: the tower segment's four ports were `Branch 1` to `Branch 4`, each with its own height, and a person had to change four numbers to change one port.
    - **The rule** (`branch_ring` in `assemble.rs`): a branch, and every other branch that is it turned about one axis, become one branch and a circular pattern when they lie evenly round a full turn. "Turned" means the same kind, taper, profile and levels, ends and centres within 0.2 of the tolerance (at least 0.001 mm).
    - **The axes tried, in order:** the base revolve's axis, then the axis finder's (part 3), largest area first. A prism within about 25° of the axis is along it, not round it.
    - **Two branches round an axis make a pattern too,** half a turn apart. Two parallel prisms share one sketch (decision 189), but two branches have no plane in common.
      - *Else:* leave two branches as two features. A person sizes both at once.
    - **Only a full turn.** Branches over part of a turn stay separate: no golden or user STL has them.
      - *Else:* pattern over an angle, as holes do (decision 198).
    - **No new proposal:** the tree and its fit are the same; only its features change. The tester is not run again.

236. **T3, part 4d: a branch that turns about its own axis is also proposed as a revolve, closed where it stands on the part (plugin 0.21.0).** *(2026-12-16)*
    - **Before,** a revolve was only proposed about an axis whose faces close a whole profile. A branch's walls run down into the part it stands on and end there on a curve, so its profile never closed. The golden three-way hub's branches were read as two extrudes each, with their O-ring grooves left as gaps.
    - **The root:** on an axis more than about 25° from a base's (an axis a whole revolve was made about), a wall that ends without meeting anything is carried on to the root, the height along the branch's axis nearest the base's axis. A line across the root closes the profile. A designer starts a branch from the middle of the part, as the original hub's branches do.
      - *Else:* end each wall at its lowest point. The walls end on a curve, so the profile would have a slanted, made-up foot.
    - **Two proposals for each branch:** the profile as it is (a tube where it has a bore), and solid: the bore taken out and the end cap carried on to the axis, its bore left to a shell open at its end (as decision 234 reads a shelled base). The tester chooses.
    - **A branch revolve joins a tree, never starts one.** As a start it was taken for the base, and the hub's tree came out 50% off in volume.
    - **Only one loop with a straight bore and a straight end cap has a solid reading.** No golden or user STL needs more.
    - **The shell opens every solid branch's end,** by a point in the middle of its cap as it was, unless the shell finder already opens that cap. The solid reading only makes sense with that opening: without it, the hub's branches stayed closed and its volume was 19% off, against 11% with them.
    - **A sketch plane through a slanted axis is rounded as the axis is.** The axis was written to six decimal places and its plane exactly, and SolidCraft found the axis off the plane ("the revolve axis does not lie in the sketch plane"). The base's and the lugs' axes are round, so they never met this.
    - **The flex test fails on the hub (G7):** six of its twelve size changes fail in SolidCraft.
      - Three fail because the shell's openings stay fixed points when a branch's end moves: SolidCraft #28744, fixed after 0.59.0.
      - Three fail with "the profile crosses the revolve axis". Nothing in a branch's sketch holds the line along its axis there. Leaving out the dimensions of lines that end on the axis did not help, and lost two named sizes. Whether auto-constrain holds points on a frame plane's axis, as it does on a world plane's, is the next part's first question.
    - **Not yet:** equal revolved branches as one branch and a pattern.

237. **A revolve's sketch holds the lines drawn on its axis there (T3, part 4e; plugin 0.22.0).** *(2026-12-16)*
    - **Why:** on the three-way hub, three of the flex test's size changes failed with "the profile crosses the revolve axis" (decision 236). SolidCraft's auto-constrain placed the line along the axis by the lengths of the lines that meet it, not on the sketch's axis. A size that moved those lines moved it off the axis.
    - **The rule:** in a revolve's sketch, when the revolve's axis is one of the sketch's own (x or y), each line drawn on it has both ends held on that axis (`sketch.constraint.coincident` with the axis) before auto-constrain. Auto-constrain then leaves out the lengths that would fix the same thing.
      - *Else:* leave out the named dimensions of lines that end on the axis. Tried on the hub: the flex test failed the same way, and two named sizes were lost.
    - Checked first by hand in SolidCraft, on the hub's own design: with Branch 1's axis line held, the sizes that crossed the axis rebuild, and only the shell's fixed opening fails (SolidCraft #28744).
    - **For every revolve,** bases too, not only branches: a base's line on its axis is held the same way. It moves nothing in a sketch that rebuilds as it is.
    - **A line counts as on the axis within 0.0001 mm.** A slanted axis's plane is drawn through rounded directions, which put the ends of the hub's second branch's axis line 0.000016 mm off it. With 0.000001 mm, only the first branch was held.
    - **The hub's rim chamfer is now four features, one per edge.** SolidCraft refuses the three branch rims chamfered together ("the largest distance that fits is 0.811 mm") but takes 1 mm on each rim alone. Three plain tubes on a plate don't show it, so it is not posted on SolidCraft's tracker until a plain repro shows it.

238. **T3, part 4f: equal revolved branches round an axis are one branch and a circular pattern (plugin 0.23.0).** *(2026-12-16)*
    - **As decision 235 does for branch prisms:** a revolved branch, and every other that is it turned about one axis, evenly round a full turn, become one branch and a circular pattern. The axes tried are the base revolve's, then the axis finder's.
    - **Compared through the world.** Each branch's sketch is on its own frame plane, from the point of its axis nearest the world origin, with its own radial direction. So the first branch's profile is placed in the world, turned, and read as radius and height about the other's axis.
      - *Else:* compare the sketches' own coordinates. The hub's three branches' sketches start at different points along their axes, so equal branches would not compare equal.
    - **The tree and its fit are the same;** only its features change. The golden three-way hub's three branches become `Branch 1` and `Branch 1 pattern` of 3, as the original was made.

239. **T3, part 5: a bend is proposed as its ring revolved part of a turn (plugin 0.24.0).** *(2026-12-16)*
    - **Before,** a revolve was only proposed about an axis that some face turns all the way round. A bend's tori cover only part of a turn, so the golden elbow's bend, most of its area, was a gap: 91.6% of its surface off offline.
    - **The rule** (`bends` in `revolve.rs`): about each axis the axis finder reports as at least half torus by area (part 3), the tori that don't turn all the way round and share one centre and one major radius are a ring. Each minor radius is a circle of the ring's sketch, centred on the major radius: a tube's outside and its bore. The span is the turn the tori cover, past the widest gap between their vertices, snapped to 0.01°.
    - **The sketch is at the middle of the span, the revolve split evenly either side,** as the partial revolves here are drawn.
      - *Else:* sketch at one end, as the original elbow does. The Program's partial revolves are all symmetric, and a one-sided one is a builder change of its own.
    - **A bend's bore is taken whether the sharp model keeps it or not.** The elbow's bore torus reads as a concave round. A blend that a chosen feature takes is already left out of the blends.
    - **No bend about an axis within about 25° of one that turns mostly cylinders and cones.** Such tori are a turned body's threads or rounds. The golden gland nut's thread fits tori about an axis tilted a little off its own, and read as a bend it failed in SolidCraft.
      - *Else:* only skip axes near a whole revolve's. The gland nut's thread keeps its body from closing a whole profile, so that list was empty there.
    - **Only a ring with material in it:** the middle between its circles, at the middle of the span, must be inside the part.
    - **Not yet:** the elbow's socket and spigot join a bend base as branches. Offline the elbow now keeps the bend as its base, at 36.6% off, but reads its socket and spigot as cuts.
    -

240. **T3, part 6: a rib flush with the face it stands on is a rib, and a short arc goes the short way (plugin 0.25.0).** *(2026-12-17)*
    - **Why:** the golden end cap has twelve grip ribs round its flange. Only the eight off the world axes were found as ribs; the four at 0°, 90°, 180° and 270° were missed. Two things went wrong with those four.
    - **A prism's own bottom lies wholly inside its profile** (`wholly_within` in `extrude.rs`). The ribs stand flush with the flange's underside, one large face. Whether a face was a prism's bottom was judged by one point: the middle of its largest triangle. On the end cap that point lay under the rib at 0°, so the whole underside counted as that rib's own bottom, and the rib was read as a solid of its own, not one standing on the part. Now a bottom must lie wholly inside the profile for the boss-or-solid choice. The faces a prism explains are found as before.
      - *Else:* use the stricter test for the faces a prism explains too. Tried: it changed many other candidates, and the end cap's tree took a tilted extrude for its base (7.8% off, from 3.2%).
    - **The way round an arc is judged by the run's points between its ends** (`trace_loop`). A run's points at an arc's own ends are fitted a micron or so off the corners, which can put them on the long way round. On the rib at 0° both ends did, against its one middle point, and the rib's inner end became an arc of nearly the whole circle.
    - **The end cap, offline:** its twelve ribs are one boss and a circular pattern of 12, and its tree has 10 features, from 16; its surface off goes from 3.18% to 2.29%.
    - **The flange's underside is left a gap** (1115 mm²). The misread rib used to claim it. The revolve and the ribs make it together, and no one feature does.

241. **T3, part 7: a region fit — two plane faces facing each other across empty space are a slot cut between them (plugin 0.26.0).** *(2026-12-17)*
    - **Why:** the golden net cup's twelve wall slots were gaps, 8.9% of its surface off. Each slot is a rectangle sketched in a radial plane and cut 2 mm either side of it, through the cup's conical wall. Its two sides are planes facing each other; nothing runs along the cut but its two short ends. The extrude recogniser traces a profile from walls along the cut, so it never proposed the slot.
    - **The rule** (`region::fits`, run after every other recogniser, on the faces none of their candidates explains): two unexplained plane faces with opposite outward normals, each in front of the other, with one outline (areas within 20%, each one's middle inside the other's) and empty space between them, are one cut along their normal from one to the other. Each face takes part in one such pair at most.
    - **Its profile is a rectangle round the outline, as a slot is drawn,** not the outline itself. Square to the slot's own ends, where plane faces beside it run along the cut; else the smallest rectangle. Where the outline runs along a curved wall, the rectangle passes just outside it, in empty space.
      - *Else:* the outline's convex hull. It fits as well, but draws 20 short lines for a rectangle.
      - *Else:* always the smallest rectangle. On the net cup it leans with the wall, clips the wall's corners at the slot's ends (0.43% off) and is not how the slot was drawn.
    - **Only planes facing each other, as a first region fit.** Part 7 of #6 names other regions: one extrude along a found direction, one revolve about a found axis. They come as later parts, with a golden each.
    - **Not yet:** the twelve slots are twelve cuts (opposite pairs share a sketch), not one cut and a circular pattern.
    - Versioned 0.26.0 because #34, in review, holds 0.25.0 and decision 240.
    - **A cut that would take the whole body away is left out** (the user's Dyson wall mount: the slot between its two plates, read before the plates' base, held all of a small first extrude). SolidCraft then removes the body, and the run ended on the next feature that named it. The designer build now takes a checkpoint before each cut and goes back to it when no body of that name is left, as a refused feature is left out. Plugin case `build-cut-takes-whole-body`.

242. **T3, part 7b: equal cuts round an axis are one cut and a circular pattern (plugin 0.27.0).** *(2026-12-17)*
    - **As decision 235 does for branches:** a cut, and every other cut that is it turned about one axis (the base revolve's, then the axis finder's), evenly round a full turn, become one cut and a circular pattern. Three or more: two equal cuts are drawn in one sketch where they can be (decision 189).
    - **Found before equal prisms are paired.** Otherwise two opposite cuts, which share a normal, are paired into one sketch first, and the ring loses them. The golden net cup's twelve wall slots became ten cuts that way.
    - **A cut is the same either way round.** The region fit (decision 241) takes a slot's normal from whichever of its two faces comes first, so equal slots can point opposite ways. A cut that is not the seed turned is also tried seen from its other side (`flipped`): its frame's normal and y turned round, its levels and profile mirrored to match.
    - **The golden net cup:** its twelve wall slots are one cut and a pattern of 12, as the original's are (its six floor slots already were one cut and a pattern of 6). Its tree has 7 features, from 14 (the original has 8), and still fits its STL exactly offline.

244. **The face model does less repeated work; its output is unchanged (issue #11, part 1).** *(2026-12-17)*
    - **Why:** `analyse` stopped at the plugin's 30 s of guest time on the golden threaded rod, and the bulkhead fitting and sensor lid were near it. Profiled natively, the face model took 11.5 of the sensor lid's 14.6 s and 37 of the threaded rod's 37 s. Most of that was the same test done again.
    - **`swallow` tests each neighbouring face once.** It tested whether a bigger neighbour was trusted once for every triangle beside a small face, and each test is a pass over the neighbour's vertices. Faces found trusted are remembered, since here a face only grows and stays trusted. On the threaded rod this took 6.2 s; it now takes 0.01 s.
    - **`merge` finds each face's vertices once,** where it found them again for every pair a face is in.
    - **`merge` remembers the pairs it found not to be one surface,** by a 64-bit fingerprint of both faces' surfaces, bit for bit, and their triangles. A later `merge` skips a pair whose faces are unchanged. The third pass on the threaded rod went from 4.4 s to 0.02 s. A fingerprint collision would skip one pair's test; with a few thousand pairs that is about a chance in 10¹².
    - **Near copies of a known axis are tried once.** Axes parallel within about 0.6° and within 10 ε of each other beside the facets being fitted refine to the same surface.
      - *Else:* looser (about 2.6° and 50 ε). It saved nothing more on the threaded rod, whose thread's axes are further apart.
    - **Result:** all 110 goldens give the same tree, program for program, and the total native time is 18% less. In SolidCraft, `analyse` takes 17 s on the bulkhead fitting (was 30 s) and 20 s on the sensor lid (was 24 s).
    - **Not yet:** the threaded rod still stops at 30 s. Its thread's faces are fitted as hundreds of tilted cones, and `merge` tries a refit on each of about 2,600 such pairs, twice. Reading a thread as a thread is T6 (#9).
250. **#11, part 2: a refit through two faces is tried only when the smaller lies near the bigger one's surface (no output change).** *(2026-12-18)*
    - **Why:** after part 1 (#38) the golden threaded rod's `analyse` still stopped at the plugin's 30 s. Its thread is fitted as about 900 tilted cylinders and 230 cones, and `merge` tried a refit on every adjacent pair that didn't already lie on one surface: 5,642 refits, 3.2 s of its 11 s natively.
    - **Measured:** the refits that joined two faces had the smaller face's farthest vertex within 5.7 ε of the bigger face's surface (27 on the rod, 5 on the golden funnel, at 0 ε). Of the 5,615 that failed on the rod, 3,601 had it beyond 50 ε; on the sensor lid 115 of 229, and on the bulkhead fitting 75 of 235, beyond 100 ε.
    - **The rule:** a refit through both is tried only when every vertex of the smaller face is within 100 ε of the bigger face's surface. Both together fit about the bigger one, so a refit can't take in points that far off it.
      - *Else:* not refitting turned faces whose axes are more than 10° apart. On the rod that held (joined faces were 5.8° apart at most), but on the golden funnel small cone pieces with axes 20° and more out were joined to its cone by a refit. Without them the funnel lost its revolve (0% → 86% off offline).
    - **Not yet:** reading the thread as a thread (T6, #9), which would leave its faces whole.

243. **The final check's volume share uses 8,000 points, and a closed mesh's point budget bounds its columns (issue #10; plugin 0.27.1).** *(2026-12-17)*
    - **Why:** the volume that the STL and the solid don't share was measured with about 1,000 points on a grid through the STL's box. On a part that fills little of its box, few land in the material, and the share moved by several percent when the points moved. The golden funnel-spoked's offline share went from 0.8% to 2.5% when the grid changed, with the same tree, and in SolidCraft the routes then won.
    - **Measured on the funnel's tree,** shifting the points four ways: at 1,000 points its volume share ranged 0.0–2.5%, at 4,000 0.0–1.8%, at 16,000 0.3–1.1%.
    - **The final check** (`both_ways` in the plugin), which keeps the designer tree or the routes, now samples 8,000 volume points. SolidCraft classifies them against the rebuilt body, and the STL's side is labelled a column at a time, so they cost little guest time.
    - **The tester's own points stay at 1,000.** It scores every tree it builds; at 4,000 points the golden hub's analysis took 22% longer (18.6 s against 15.2 s natively), and #11 already has parts near the 30 s guest limit.
      - *Else:* 4,000 points everywhere. It would also steady the tester's choices, at that cost.
    - **A closed mesh's budget bounds columns, not points.** The budget (1.5e8 point-facet passes) was written for a winding number per point; on a closed mesh one pass labels a whole column, about the cube root of the points. Without this, 8,000 points would have been cut to 4,285 on a 35,000-facet STL. The tester's 1,000 points are unchanged on every golden.
    - **Result:** the golden funnel-spoked keeps its designer tree again (3 revolves, 2 patterns and a chamfer, against the routes' outline trim and bridge); G1, G3 and G4 now pass on it. No other golden changed its tree or route. On the user's 13 parts every route stayed the same; HYDRO_6_1's volume share went from 4.9% to 4.0%, and the final check took about 5% longer.

245. **A sketch whose level was only typed off its face still picks the face (issue #13, part 1).** *(2026-12-17)*
    - **Why:** the golden boss-on-slope's rebuild had a sheet of no thickness. Its boss's level along the slope's normal, 37.9473, was typed to 37.95 (decision 226), and the face pick was moved onto that plane with it, 2.7 µm off the slope. The builder found no face there and sketched on the plane, so the boss floated over the slope as a second shell, its bottom disc a sheet 6 mm from the STL. The two-sided check cannot see a sheet, and both pipelines scored 0% off.
    - **The pick stays on the face** when typing the level moved it by no more than typing may move a size (`move_tol`, half the tolerance). The builder then sketches on the face, so what the sketch adds or cuts starts on the body.
    - **A pick farther off still moves onto the plane:** such a sketch is meant to be on a plane of its own.
      - *Else:* leave the level untyped when it lies on a face. The Program would then show 37.9473 where a person types 37.95, and the face is where the person sketched anyway.
    - **Result:** boss-on-slope's boss is sketched on the slope and joins it: one shell, 7 plane faces where there were 8, 0.012 mm off at most where it was 6 mm, within tolerance and a match. No other golden and none of the user's 13 parts changed.
    - **Not yet:** the plugin's choice between the designer tree and the routes still can't see a sheet (#13's second part).
