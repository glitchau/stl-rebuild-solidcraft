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
