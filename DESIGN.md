# STL Rebuild: design

**This is the plugin's design.** The plan it was built by is finished (§8). What comes next is in the [open issues](https://github.com/glitchau/stl-rebuild-solidcraft/issues).
- The slice-based design was retired on 2026-12-08 (decision 169). Its documents are in git history at the tag `legacy-slice-design`, and nothing in them is to be followed. Code comments that cite decisions 1–168 refer to the decision log at that tag.
- On 2026-12-09 the design moved from reading the part once to **trial and error** (decisions 214–220). The plugin proposes the ways the part could have been made, tests them against the STL, and keeps the one that matches it and reads as designed.

Related documents:
- Decisions 169–250: [DECISIONS.md](DECISIONS.md); later ones, one file each: [decisions/](decisions/README.md); all of them by subject: [decisions/INDEX.md](decisions/INDEX.md).
- SolidCraft's platform facts and limits, and what the plugin does not work around: [docs/solidcraft-notes.md](docs/solidcraft-notes.md).
- Progress: [STATUS.md](STATUS.md).

---

## 1. What the plugin is for

STL Rebuild takes an STL of one part, exported from CAD, and makes a feature tree in SolidCraft that reads as a person's design of that part:
- a base extrude or revolve;
- the bosses, ribs, pockets, slots, cuts and holes that shape it;
- its patterns, mirror, shell and draft;
- the fillets and chamfers that finish it.

Sketches sit on sensible planes and faces, and the sizes a designer would change are named parameters. Any single part is in scope; assemblies are not.

**The tree must read as a person's design, but need not be the one the part was made with** (decision 218). One Hole feature for equal holes, or a bore drawn into a revolve's profile, is as good as the original designer's own choice.

**The STL is the reference, both ways.** The rebuilt solid matches the STL within the run's tolerance: no material missing where the STL has it, and none added where it has none. What no designer feature reproduces is reported as a gap (decision 170).

**The tree is the product; closeness to the STL is a test.** A short, recognisable tree with one reported gap beats an exact match made of slices.

## 2. Rules for every change

1. **No slices.** Never build the part, or any region of it, from:
   - stacked section extrudes;
   - one extrude per level;
   - extrudes of the difference between two outlines.

   These exist only in the legacy routes (§10).
2. **Explain faces, not volume.** Every feature stands for a set of the STL's faces of the kind that feature makes:
   - an extrude's walls and caps;
   - a revolve's turned faces;
   - a hole's cylinder, counterbore and drill point;
   - a fillet's round.

   No feature may exist only to move the shape closer to the STL. A region fit (§4.4) is one designer feature that reproduces a region's faces, never a stack.
3. **Test, don't guess** (decision 219). Where a reading is uncertain, propose the alternatives and let the STL decide between them. A rule that prefers one reading ranks proposals; it never removes the others.
4. **Compare both ways** (decisions 216 and 219). Every comparison of a solid with the STL counts missing and extra material alike.
5. **Designer conventions settle ties** (decisions 172, 176, 187, 218):
   - fewest features;
   - then the tree that draws less, then cutting from the block;
   - sketches on principal planes, symmetric where the part is;
   - repeats as patterns, holes as Hole features;
   - blends last, as Fillet and Chamfer features.
6. **Ask the person only when absolutely required** (decision 220, §4.9).
7. **Key sizes are named** (decision 175). Overall sizes, diameters, depths, hole positions, and pattern counts and spacings are named parameters, and every sketch ends fully defined.
8. **The check is never loosened.** The tolerance is the user's; never raise it to make a tree pass.
9. **SolidCraft's bugs are fixed in SolidCraft** (decision 217). The plugin uses SolidCraft as documented and never works around its bugs. A part that a SolidCraft bug fails is on hold until a release fixes it (§7.1); the bug is reproduced and posted on GitHub.
10. **The plugin proposes, the AI refines** (decision 171). The plugin's own tree must be complete without an AI, because the in-app button runs it alone. An agent improves the tree through the Program (§6), never by adding geometry to close a gap.

## 3. Feature vocabulary

The plugin builds each of these today (decision 177), on the SolidCraft version that `build.sh` names.

| Feature | Command | Used for |
|---|---|---|
| Extrude: new, join, cut, intersect; blind, through all, up to a face, two sides, symmetric; taper | `solid.extrude` | Base, bosses, ribs, pockets, slots, steps, through cuts; drafted walls (taper) |
| Revolve: full or partial, about any axis; new, join, cut | `solid.revolve` | Turned bases, grooves, lugs, windows, slots, bends |
| Hole: simple, counterbore, countersink, drill point | `solid.hole` | Holes and hole stacks on any axis |
| Thread, modelled (decision 178) | `solid.thread`, or `solid.hole`'s thread | Threaded holes and shafts |
| Linear, grid and circular (full or partial) patterns; mirror | `solid.pattern.*`, `solid.mirror` | Repeated and symmetric features |
| Shell, with open faces or none | `solid.shell` | Boxes, enclosures, branched tubes and closed hollows with an even wall |
| Draft | `solid.draft` | Walls leaning from a pull direction, where a tapered extrude can't make them |
| Loft, through two sections or more | `solid.loft` | Transitions between profiles |
| Sweep, along an open or closed path, in one plane or several | `solid.sweep` | Bent rods and tubes; grooves along a path; twisted teeth |
| Coil | `solid.coil` | Springs; helical tracks |
| Ellipse and spline, in a sketch | `sketch.ellipse`, `sketch.spline.fit_tolerance` | Outlines and turned profiles that no arc draws |
| Knurl: V grooves, one way or crossed (decision 9-p20.13) | `solid.sweep` with a twist | A grip round a nut or a knob |
| Fillet: constant, variable, setback corners | `solid.fillet` | Edge rounds |
| Chamfer: equal, two distances, angle | `solid.chamfer` | Edge chamfers |

## 4. Pipeline (decision 219)

```
STL → mesh → face model → blends → sharp model → proposals → search (tests in the plugin)
    → verification in SolidCraft → clean-up → a question, only if needed → reply
```

| Stage | What it holds or does |
|---|---|
| Face model | Faces on exact surfaces; edges, each convex, concave or tangent; corners; boundary loops |
| Blends | Fillets, chamfers, their chains and corners |
| Sharp model | The blends taken out, their supports meeting at the sharp edges |
| Proposals | Candidate features, each with the faces it explains. Alternatives wherever a reading is uncertain, and region fits for what nothing explains |
| Search | Candidate trees in a designer's order, tested in the plugin's own geometry against the STL, both ways, and scored by fit, designer-likeness and size |
| Verification | The best tree built in SolidCraft a feature at a time through timeline trials, measured both ways, then by the exact check |
| Clean-up | Repeats into patterns, sketches merged, sizes named; each change kept only if the test still passes |
| Question | Only when two designs tie and differ in a way a person would see (decision 220) |
| Reply | The tree, its parameters, the gaps, the alternatives and any question, and the Program |

### 4.1 Face model (`faces.rs`, `fit3d.rs`)

- **Faces.** The mesh is split into faces. Each face is on a plane, cylinder, cone, sphere or torus, or is freeform. The model also has:
  - the edges between faces (convex, concave or tangent);
  - the corners where three or more faces meet;
  - each face's boundary loops (`BoundaryLoop`);
  - each edge's exact curve (`EdgeCurve`).
- **Other exporters' meshes** come in slivers and strips, where SolidCraft's own exports don't. So:
  - a triangle joins a face only when its three corners lie on that face's surface;
  - the simplest surface that fits within tolerance wins (a cylinder over a cone whose apex is a kilometre away, or over a strip of tori);
  - tiny faces never break a loop;
  - the native build and the plugin give the same faces (decision 204).
- **Cost.** The face model's accuracy comes first (decision 185). It gets 5 billion residuals of the plugin's 1e13 fuel (decision 207). Whatever it leaves unfitted is still reached by region fits and the tests: they measure volume, not faces.
- **Time.** SolidCraft stops a job after 600 s of the plugin's own work, and leaves nothing of it. The plugin counts that time by SolidCraft's clock, without the time of the commands it runs. After 240 s the face model ends as it does at its work budget, after 360 s no more trees are looked for, and after 420 s the best one is no longer added to: it is built, with its gaps and a note (decision 315-p2.1). The note names `read`, a job that only reads and may look for trees until 510 s, and `build` then builds what it kept (decisions 383-p1.1 to 383-p5.1).

### 4.2 Blends (`blends.rs`)

The blends module finds:
- fillets (cylinder, torus or sphere faces);
- variable rounds (cones);
- chamfers (planes and cones);
- for each, its two supports and the sharp edge it replaced;
- chains of blends, and rolling-ball and setback corners.

A blend it is unsure of is proposed both ways, as a blend and as a face of the shape (§4.4). The Dyson mount's walls, taken for chamfers, emptied its model.

### 4.3 Sharp model (`sharp.rs`)

Blend faces are taken out, and their supports meet along the traced sharp edges; each restored edge takes its convexity from the blend. Every proposal is made on the sharp model, so a rounded boss reads as a boss and a chamfered hole as a hole. The blends come back at the end as Fillet and Chamfer features, one per kind and size, in dependency order (decision 188).

Also set aside (decisions 186, 190):
- corner patches (small faces meeting only blends);
- unsized rounds (a curved face tangent to two faces that no blend explains), which are reported as gaps.

A "chamfer" as wide as a face it cuts, or one joining a smaller chamfer, is a face of the shape and stays.

### 4.4 Proposals (`recognise/`)

Each proposal gives:
- the feature's kind and sizes;
- its sketch and plane;
- the faces it explains;
- a confidence.

**Recognisers.** Each reads one kind of shape, in a file of its own (§9). The main ones:

*Extrusion features* are found for each candidate direction d (the normals of large planes, the axes of large cylinders):
- Walls are faces that run along d. A plane or cone leaning from d by one small angle, up to 15°, is a tapered wall (decision 200).
- Caps are planes square to d.
- A profile comes from a cap's boundary loop. Each edge is replaced by its wall's exact trace on the cap's plane, and corners are where neighbouring traces meet; nothing is sampled. Every profile is checked before it becomes a proposal (decision 196).
- The edges at a loop's two ends say what the feature is:

| Loop | At one end | At the other end | Feature |
|---|---|---|---|
| Outer (material inside) | convex cap | convex cap | A solid prism: the base, or a body to join |
| Outer | convex cap | concave edges onto a face | A boss or rib standing on that face |
| Outer | concave runs onto walls | | A rib or spoke spanning between walls (decision 212) |
| Inner (material outside) | concave floor | convex opening | A blind pocket, cut from the opening's face |
| Inner | convex opening | convex opening | A through cut |
| Open to the side | concave floor | the part's outline | A step or slot, sketched past the edge |
| Inner, round | | | A hole (below) |

- The extent comes from the cap planes: blind, through all, or up to a face.

*Holes* are concave cylinders, whole or broken out, on any axis, with their coaxial stacks (decision 194):
- a counterbore;
- a countersink;
- a drill point;
- a thread.

*Revolves:*
- Faces that turn all the way round one axis give a half profile, a revolved base or a revolved cut (decision 210).
- Faces that turn part of the way round, between two planes through the axis, are partial revolves (lugs, windows, slots), joined or cut by a test on the mesh and patterned round the axis (decision 209).
- A base of separate rings stays several bodies until a join merges them (decision 211).

*Shells* are walls paired at one thickness, with their openings and inner blends (decisions 197, 203).

*Patterns:* full and partial circles, grids and rows; mirror where it saves features (decisions 189, 198, 201).

**Alternatives** (decision 219). Where a reading is uncertain, every plausible one is proposed:
- a turned body whose round faces are broken by ribs, flats or ports: a revolve of its whole outline, with the breaks as features of their own, beside the extrude reading (the end cap, the sensor lid);
- an interior: in the revolve's profile, a hole stack, or a shell (the end cap's interior is not a counterbore);
- a blend the finder is unsure of: a blend, or a face of the shape;
- the base: each of the largest prisms and revolves, not only the first;
- equal features: a pattern, a mirror, or one feature with several profiles.

**The axis finder.** Axes from cylinders, cones and tori, and directions from plane normals, clustered across the whole part:
- every branch or port of a multi-axis part gets its own revolves and extrudes (the tower's ports, the hub's branches, HYDRO_1);
- a torus's axis gives a bend, a partial revolve of a ring about it (the elbow).

**Region fits.** A region of the STL that no proposal explains gets the simplest designer feature that reproduces it:
- one extrude along a found direction (its profile the region's section, its extent the region's span);
- or one revolve about a found axis;
- or one loft between two sections.

Region fits are tested like any other proposal, and are never stacks.

**The 0.8.0 routes' designer-like readings** are proposals too: the turned route's revolve, lugs and slots (decision 208's HYDRO_4 tree).

### 4.5 Tests in the plugin (the tester)

- **Points.** Sample points lie on both sides of the STL's surface, along its normals at the tolerance and a few multiples of it, and through its volume. Each is classified once per run as inside or outside the STL, by its winding number.
- **Features as solids.** Each feature is a solid a point is easily tested against:
  - an extrude: the point in the profile and in the extent;
  - a revolve: the point's radius and height in the profile, its angle in the span;
  - a hole stack;
  - a pattern or mirror: the point mapped back through each copy;
  - a taper, and a shell by its walls' offset;
  - a loft through parallel sections: ruled walls between points of the sections paired corner to corner (decision 9-p7a.1).

  Blends get a band around their sharp edges (1.5 times the radius or distance, which each blend feature's `explains.sharp_edges` records), drafts a wedge round each drafted face, a shell's walls a band at the thickness, and a loft's walls a band where its sections don't pair corner to corner. There the tester answers "unknown", and SolidCraft checks them (§4.7).
- **Checked against SolidCraft** with `golden/tester_check.py`: the same points classified by the tester and by `inspect.classify_points` on the rebuilt body.
- **A tree's error** is the points it classifies differently from the STL, weighted by the area or volume each stands for. Uncut slots and missing bosses both count, which is what the old one-sided measure missed (decision 216).
- **Cost.** A tree is about 10^7–10^8 point-feature tests, under a second. Thousands of trees fit within the fuel.

### 4.6 Search (`search`, in place of the greedy cover)

- **Order.** Candidate trees are built in a designer's order:
  1. the base;
  2. joins, each after the face it stands on;
  3. cuts;
  4. holes and threads;
  5. patterns and mirrors, each straight after its seed;
  6. shell;
  7. draft;
  8. fillets;
  9. chamfers.

  At each step the few best partial trees are kept (a beam).
- **Score:**
  - the fit (the tester's error);
  - designer-likeness: the checks of §7.2 and the conventions of rule 5, including a revolve for turned parts, a shell for even walls, patterns for repeats and principal planes;
  - the number of features.

  Every feature must explain its faces.
- **End.** The search ends when a tree passes the test within tolerance, or when nothing improves it. What is left is a gap.
- **Placement and names:**
  - The base sketch goes on a world plane through the origin when the part sits on one, otherwise on a plane offset along a world axis.
  - The part stays where the STL is.
  - Features are named by role (`Base`, `Boss 1`, `Pocket 2`, `Lug 1`, `Mount holes`), and parameters too (`base_length`, `boss_1_diameter`, `hole_1_spacing`). Values are snapped to the round numbers a designer types (`profile::snap`).

### 4.7 Verification in SolidCraft (`verify`)

- The best tree is built a feature at a time through `timeline.add` trials, SolidCraft's documented way to try a feature (#24815's fix).
- The finished body is measured both ways with `inspect.classify_points` at the tester's points, then by the exact check. Where the body differs from the tester's answer, the feature that made most of those points is the one built differently (decision 7-p3d.2).
- A feature SolidCraft refuses, or one that builds differently from what the tester expected, sends the search to its next alternative; checkpoints go back.
- A valid feature that SolidCraft refuses or builds wrongly is a SolidCraft bug (rule 9). The part goes on hold, and the bug is posted.

### 4.8 Clean-up

Each change is kept only if the test still passes:
- repeats become patterns and mirrors;
- features a designer draws in one sketch are merged;
- sizes are named;
- sketches are drawn symmetric about the origin where the part is (decision 199).

### 4.9 Asking the person (decision 220)

**When.** The plugin asks only when all of these hold:
1. two or more complete trees each pass the two-sided test (a part not wholly rebuilt never asks, decision 8-p1.2);
2. the designer-likeness score and the conventions can't separate them;
3. they differ in what a person would see when editing: the base feature (its kind, axis or profile), which features there are, or what is a pattern, shell or mirror. Sketch planes, dimensions and names never ask; conventions settle them;
4. a person ran it in the app. Scripts, MCP calls and the golden runner never wait.

**How:**
- The plugin always finishes building its best tree first, so nothing waits half-built, and one Undo goes back.
- It asks at most one question a run, the closest call, with two or three options. Other near-ties are listed in the reply as alternatives, not asked.
- **In the app,** the question is SolidCraft's documented follow-up form (`forms@0.1`, in SolidCraft since 0.50.0): a plugin may ask for a filled-in form that opens after a successful interactive run. The form says what was built and what the alternative is, in plain words, with the features that differ. Apply rebuilds with the chosen option; Cancel keeps what was built. The rebuild forms ask only while their "Ask when two designs fit equally well" box is ticked, as it is at first; a script leaves it out (decision 8-p3.1).
- **Over MCP or in the Assistant,** the reply's `choices` lists the question and its options and marks the one built. The agent asks the person only when the reply says a person is needed, then calls `choose` with the answer.
- The same STL with the same choices always gives the same tree, and `choices` can be given up front.

**Kept rare:**
- The golden runner counts the questions a run would have asked (G8). The target on goldens is none: their designs are known, and conventions should settle them.
- A question that keeps coming back across parts is a missing convention, so the convention is added instead of asking.

### 4.10 Builder (`builder.rs`)

- **Kinds it builds:** extrudes of every extent and taper, revolves full and partial about any axis, holes and their stacks, patterns of any feature, shell, draft, mirror, threads, lofts, sweeps, coils, knurls, fillets and chamfers.
- **Kept:**
  - features tried through `timeline.add`;
  - sketches on faces;
  - parameters added as they are first used;
  - named sketch dimensions and symmetry constraints;
  - the log of what each Program feature made.
- **Gone** (decisions 217 and 221): the workarounds for SolidCraft bugs (the shell made twice, parked trials, the 0.05 mm cut push, unconstrained sketches). The parts that needed them are on hold.

### 4.11 Check and gaps (`rebuild::check`, `residual.rs`)

- **The check:** exact distances both ways, the residual regions, and the area beyond tolerance.
- **Both ways** (decisions 216 and 221): the check also classifies the STL's test points (`sample`: points standing off each side of its surface, and through its volume by winding number) against the solid with `inspect.classify_points`. It reports `both_ways`: the STL's area whose points the solid holds on the wrong side, missing and extra, and the volume.
- **SolidCraft's own comparison** (`compare.rs`, `inspect.compare`, issue #431) runs first. In doubt, a place is asked about only in and near its regions (decision 431-p4.1), and the test points' sides come from the model's mesh and from it where they can (decision 431-p5.1). A design that the check's mesh made look off is "within tolerance" where SolidCraft found nothing off at any place in doubt and no region counts (decision 431-p3.1). One body of several, and the routes, are checked without it.
- **Choosing between results** (the designer tree and the routes, when the tree isn't usable) takes the larger of the STL's area beyond tolerance and that share, so an uncut slot counts.
- **Gaps:** the faces no feature explains, and every other place where the solid and the STL part, on either of them, each with its area and place, which way it is off and which feature may be wrong (decision 160-p1.2). They are listed in the reply and in the Program's `leftovers`.
- **Marks** (`marks.rs`, decision 160-p3.1): each missing feature is also a SolidCraft note in the design, at its largest gap, on the annotation plane "Missing features". It says the gap's `text` (decision 160-p2b.1). Another run replaces its own notes and leaves the user's.
- **No automatic repair.** A gap is reported, and an agent may change the Program.

## 5. Entries

| Entry | Behaviour |
|---|---|
| `rebuild`, `rebuild-mesh` | The search and verification (§4). A usable tree is kept with its gaps (decision 160-p1.1). When there is none, the 0.8.0 routes run too, and the solid nearer the STL both ways is kept (decision 208). They also run beside an unfinished tree of at most five features, and win if they fit with no more. `choices` answers questions up front. `legacy_routes: true` runs the routes alone. |
| `analyse` | Returns the face model, the proposals, the trees considered with their scores, the Program and the gaps. Changes nothing. |
| `build` | Builds a Program (the proposed one, perhaps edited by an agent), checks it and reports its gaps. |
| `check` | Compares a design somebody went on with by hand with its STL again, and lists the gaps that are left (decision 444-p1.1). Builds nothing: only the notes at the gaps change, as one undo step (decision 444-p2.1). |
| `choose` | The follow-up form a run asks for when it has a question (§4.9). It shows the options, and Apply takes out the design built before and builds the chosen one, as one undo step. SolidCraft lists every entry in its Plugins menu, so there it says when there is nothing to choose. |
| `units` | The follow-up form of a run whose STL looks to be in another unit than millimetres. It shows both sizes, and Apply takes out the design built before and builds it again in the unit chosen, as one undo step (decision 427-p3.1). |
| `help` | The entries, the agent workflow and the choices. |

**The reply:**
- keeps `features`, `parameters`, `verdict`, `check`, `flex_test`, `notes`, `gaps`, `program` and `route`;
- says in `design` whether the tree is `complete`, `unfinished` (kept with its gaps) or `not usable`, or whether the `routes` built the solid, whose first note and `gaps` then say how much is off and where (decision 160-p1.3);
- says in `bodies` how many separate bodies the STL holds and how big each is, as `analyse` does too;
- with several, has a reply like this for each of the 10 largest in `trees`, and no routes run (decision 128-p2.1);
- adds `choices` (the question, its options, the one built, and whether a person is needed) and `alternatives` (near-ties settled by convention).

The last run's Program is saved in the design.

## 6. AI refinement

- The reply's `program` is the tree as data: every feature with its sketch and sizes, the parameters, the faces each feature explains, each feature's confidence, and the gaps.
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
- An agent asks the person only when the reply's `choices` says a person is needed (decision 220), then calls `choose` with their answer.
- The agent skill (`agent/skills/stl-rebuild/SKILL.md`) and the Assistant prompt (`agent/assistant-prompt.md`) say when to ask and how to pass the answer.

## 7. Measuring success

### 7.1 The goldens

The golden originals are SolidCraft designs whose trees are known. Each is exported as an STL, rebuilt, and compared with the original.

| Tier | Parts | What |
|---|---|---|
| A | 1–60 | Small parts: plates, brackets, turned parts, one or a few features each |
| B | 61–80 | Blends |
| C | 81–96 | Feature types: draft, shell, hole stacks, threads, patterns, mirror, grooves |
| D | 97–108 | A hydroponic system in the style of the user's HYDRO parts (decision 215): complex parts of 6–16 features on a 60 mm bayonet tube, with branches, a funnel, a strainer, an elbow, threads |
| E | 109–110 | Repeated features that make several patterns, not one (issue #16): rings of equal holes in a disc and in a turned dish |
| F | 111–114 | Lofts and sweeps (issue #9): a square-to-round neck on a flange, a rectangle-to-rectangle transition, a bent tube, a rod bent into a U handle |
| G | 115 | Several bodies in one file (issue #128): a left and a right bracket |
| H | from 116 | Everyday parts that the plugin had never met when they were first rebuilt, and a part or more for each kind of shape learned since (issue #446) |
| U | in `golden/not_yet.json` | Parts of tier H that don't pass every gate yet, each with the issue that will mend it. The gates leave them out |

| Gate | Measure | Target |
|---|---|---|
| G1 | Features of the retired kinds (slab, section, outline trim, side addition) in a default run | None |
| G2 | Face-kind agreement (decision 218): the share of the original's surface made by a kind of feature compatible with the rebuilt feature that explains it. SolidCraft names each face by the feature that made it (`F2:side:l4`); `golden/face_kinds.py` matches each face of the original with the rebuilt face on the same surface. Patterns and mirrors count as their seeds; every cut and hole is one kind; a cylinder primitive is an extrude or a revolve. The Jaccard index of kind counts is still reported beside it | At least 0.85 |
| G3 | Feature count against the original's | At most 1.5 times, on every part |
| G4 | Geometry: a match both ways (0.05 mm, volume within 0.1%), or with gaps no extra material | Every part |
| G5 | Named key dimensions recovered | At least 70% |
| G6 | Sketches fully defined | All |
| G7 | Flex test | Passes |
| G8 | Questions a run would ask (decision 220) | None |
| G9 | Sketch dimensions with more than 2 decimal places in mm (decision 230). Angles and driven dimensions are left out. `tools/long_dims.py` counts them in the saved design | None |

- **On hold** (decision 217). A part that a SolidCraft bug fails is listed in `golden/holds.json` with the issue. It is left out of the gates and the default run, and `python -I golden/run.py --held` runs it again on each SolidCraft release.
- **The report** gives the gates for each tier, since tier D is far harder than A–C.
- **As they arrive.** The goldens lie at the origin with exact points, and an STL from outside may not. `golden/run.py --arrives KIND` moves, turns, rounds or damages each STL first, and judges the rebuild by the same gates. Every release runs four kinds. A part that passes as it is and is lost as it arrives is a fault, and one that the last release didn't lose is a regression.

**Baseline to beat** (the retired design, SolidCraft 0.57.0, tiers A–C):

| Measure | Result |
|---|---|
| Shape match | 82 of 96 |
| Mean tree similarity | 0.675 |
| Trees with the original's mix of feature kinds | 36 of 96 |
| Named dimensions recovered | 41.6% |

### 7.2 Designer-likeness checks

These apply to any part, golden or not:
- designer feature kinds only (rule 1);
- one base that is the main body;
- repeats as patterns or mirrors;
- holes as Hole features;
- blends as Fillet and Chamfer features at the end;
- every feature explaining a coherent set of faces (rule 2);
- sketches fully defined and key sizes named;
- the flex test passing.

### 7.3 The user's STLs (the user board)

The user's STLs have no original tree. Each release reruns all of them (`tools/user_runs.py`) and reports, for each:
- which tree was kept;
- how far off it is, both ways;
- the share of its surface explained;
- its features and gaps;
- its time;
- any question it would ask.

Each is also looked at as a person would: does the tree read as a designed part? Goldens of every tier, and these STLs, keep fixes general: nothing is tuned to one part.

## 8. How it was built (history)

The order of part kinds was the user's (decision 174): prismatic, turned, multi-axis, threads. On 9 December 2026 the work became the trial-and-error rework (decisions 219–220), T1 to T6. All of it is finished. Work now starts from an issue, and the order is in the roadmap (#449).

| | What | Finished |
|---|---|---|
| M0 | Design, decisions; old documents removed | 8 Dec |
| M1a, M1b | Prismatic parts: the sharp model, extrusions, holes, tree assembly; shell, taper, patterns, named sizes | 8 Dec |
| Combined | The designer tree, else the older routes, the nearer solid kept (decision 208) | 0.11.0, 8 Dec |
| M2, part 1 | Revolved bases, partial revolves with their patterns | 0.12.0, 9 Dec |
| T1 | Measuring both ways; face-kind agreement (G2) and questions (G8); the user board; no SolidCraft workarounds | 0.13.1, 10 Dec |
| T2 | The tester: point tests for every feature kind | 0.14.0, 10 Dec |
| T3 | Proposals: alternatives, the axis finder (old M3), region fits, other exporters' meshes | 0.32.0 |
| T4 | The beam search, verification in SolidCraft, the clean-up | 0.31.0 |
| T5 | Asking the person | 0.31.0 |
| T6 | Vocabulary: the rest of M2, threads, lofts and sweeps | 0.33.0 |

Code comments and decisions still name these milestones.

**What ends an issue:**
- unit tests;
- `./build.sh` passing;
- all tiers of goldens, and the held parts;
- the user board;
- a decision for each choice made;
- its numbers in the pull request's description. The next release updates STATUS.md.

## 9. Code map

Each source file, once. A file's own first lines say more. A pull request that adds a source file adds its line here, and one that takes a file out takes out its line: `tools/pr_check.py` checks it.

### `crates/stlr-core/src`: the analysis, without SolidCraft

| Module | What it does |
|---|---|
| **The mesh** | |
| `lib.rs` | The analysis half of the plugin. Nothing in it knows about SolidCraft |
| `stl.rs` | Reads STL files, binary and ASCII |
| `mesh.rs` | The welded triangle mesh and its edges |
| `mend.rs` | Mends small faults: missing, doubled and flipped triangles (#432) |
| `settle.rs` | An STL whose points are off their surfaces: how far, and what follows from it (#434) |
| `settle/tidy.rs` | Faces found on a rough mesh, made square to each other |
| `frame.rs` | The part's own directions and origin, wherever it lies (#433) |
| `frame/place.rs` | Puts a design read in that frame where the STL is |
| `units.rs` | The unit an STL was likely written in |
| `index.rs` | A grid over points, to find those in a box |
| `inside.rs` | Whether a point is inside a closed mesh |
| `polygon.rs` | Cuts a flat area into triangles |
| `geom.rs` | Vector helpers |
| `time_up.rs` | Whether the run's time is up |
| **Faces and blends (§4.1 to §4.3)** | |
| `segment.rs` | Splits the mesh into flat faces and smooth patches |
| `fit3d.rs` | Fits planes, cylinders, cones, spheres and tori to points |
| `faces.rs` | The face model |
| `faces/drafts.rs` | The corners of drafted walls |
| `faces/rough.rs` | Edge rounds whose points are only near a circle |
| `faces/rounds.rs` | Rounds whose ridge follows no circle or line |
| `blends.rs` | Finds fillets and chamfers |
| `blends/rolling.rs` | The rest of a fillet whose surface has no kind of its own |
| `sharp.rs` | The sharp model: the faces with their blends taken out |
| `axes.rs` | The axes and directions the part is built on |
| `turn_faces.rs` | A turned part's half profile, from its faces |
| `helix.rs` | Helical surfaces of any lead and section |
| `thread.rs` | Threads, and their standard sizes |
| `thread/shank.rs` | A bolt's head and shank, for a thread that starts at an angle |
| `thread/start.rs` | Which way a thread's groove points where it starts |
| `thread/trapezoid.rs` | Trapezoidal threads of lead screws |
| `thread/tapered.rs` | Tapered pipe threads, NPT and BSPT |
| `knurl.rs` | Knurls |
| **Outlines** | |
| `profile.rs` | Loops of lines, arcs and circles, and the round numbers a designer types |
| `fit.rs` | Fits an outline's arcs to the STL's own points |
| `ellipse.rs` | The ellipse that a run of arcs follows |
| `free_curve.rs` | The run of arcs that is one spline |
| `slice.rs` | Sections of the mesh |
| `union.rs` | The union of sections |
| `lattice.rs` | Alike features in rows, staggered or with gaps |
| `rings.rs` | Equal holes in several rings |
| **Recognisers (§4.4)** | |
| `recognise/mod.rs` | What a proposal is, and the order of the recognisers |
| `recognise/extrude.rs` | Extrusions along one direction |
| `recognise/trace.rs` | Outlines from the walls that bound a cap |
| `recognise/drawn.rs` | Outlines that follow a curve |
| `recognise/revolve.rs` | Turned bases |
| `recognise/spun.rs` | Turned parts whose profile follows a curve |
| `recognise/hole.rs` | Holes and their stacks |
| `recognise/rim.rs` | Through holes read from their rims |
| `recognise/bore.rs` | Stepped bores that no drill makes |
| `recognise/drilled.rs` | Pockets drilled first, such as a hexagon socket |
| `recognise/room.rs` | Round rooms with a rough wall |
| `recognise/shell.rs` | Shells |
| `recognise/hollow.rs` | Turned tubes and cups with branches |
| `recognise/loft.rs` | Lofts |
| `recognise/between.rs` | A loft's sections between its ends |
| `recognise/sweep.rs` | Sweeps |
| `recognise/section.rs` | Sweeps of a section that isn't a round |
| `recognise/lettering.rs` | Letters |
| `recognise/bent.rs` | A sheet bent round, as one outline |
| `recognise/lip.rs` | A lip round a lid as one ring, and what stands on it |
| `recognise/block.rs` | Blocks from their large flat walls |
| `recognise/ring.rs` | A body from the ring of its outer walls |
| `recognise/tower.rs` | Storeys one above the other |
| `recognise/stepped.rs` | Steep tapers in steps |
| `recognise/region.rs` | One feature fitted to faces that nothing else explains |
| `recognise/beside.rs` | The triangles that a line along one direction can meet |
| `recognise/arm.rs` | An arm that ends at a round hub |
| `recognise/cove.rs` | A step rounded over its whole height |
| `recognise/crest.rs` | A wall's round top that rises to a flat |
| `recognise/flat.rs` | Flats across a turned body |
| `recognise/foot.rs` | A boss's foot under a round |
| `recognise/full_round.rs` | A plate's end rounded over its whole thickness |
| `recognise/groove.rs` | Grooves that other cuts split |
| `recognise/level.rs` | The flat between two round-topped walls |
| `recognise/notch.rs` | Flared notches |
| `recognise/obround.rs` | Round-ended slots |
| `recognise/pin.rs` | Short pins and dimples with slanted sides |
| `recognise/rail.rs` | Round bars between two walls |
| `recognise/rib.rs` | Ribs against a round post |
| `recognise/slanted.rs` | A turned body cut off at a slant |
| `recognise/slit.rs` | Slits down a round collar |
| `recognise/slope.rs` | Posts that a round-topped wall climbs to |
| `recognise/slope_round.rs` | The rounds along such a slope |
| `recognise/spoke.rs` | Round spokes, and the ring they carry |
| `recognise/trough.rs` | Cavities as wide as their round bottom |
| `recognise/turn_steps.rs` | Grooves and slots over part of a turn |
| `recognise/undercut.rs` | Bosses on a round wall with a slanted underside |
| `recognise/web.rs` | Thin plates between posts |
| **The tree (§4.5, §4.6, §4.8)** | |
| `program.rs` | The Program: the feature tree as data |
| `kept.rs` | A reading kept for a later run |
| `assemble.rs` | Puts the tree together: order, names and sizes |
| `assemble/search.rs` | The beam search |
| `assemble/ties.rs` | Near-ties, for the question to a person |
| `assemble/places.rs` | Where in the tree rounds and chamfers stand |
| `assemble/rims.rs` | Where a rounded edge is picked |
| `assemble/setback.rs` | Setback corners |
| `assemble/teeth.rs` | An outline that repeats round a circle: a disc and one tooth |
| `assemble/turned.rs` | Pieces turned about an axis of their own |
| `assemble/wall.rs` | A ring's wall, named, with the inner outline measured from the outer one |
| `assemble/corners.rs` | Corners drawn in the outline where they follow a leaning foot's, and a room sized by its wall |
| `assemble/lips.rs` | A lip's distance from the plate's edge, and its hooks held to it |
| `assemble/coil.rs` | Helical tracks as one feature |
| `assemble/letters.rs` | All letters on a flat as one cut |
| `assemble/outline.rs` | Sizes of an outline with slanted sides |
| `assemble/round_outline.rs` | Sizes of an outline with arcs |
| `assemble/follow.rs` | Sizes that follow the wall a feature stands on |
| `assemble/bores.rs` | A bore that a later join fills is cut after it |
| `assemble/open_ends.rs` | A groove drawn past the end it runs out through |
| `assemble/reach.rs` | A join that touches at an edge, carried on into the part |
| `meets.rs` | Whether two cuts share a wall |
| **Testing the tree (§4.5, §4.11)** | |
| `sample.rs` | The STL's test points, inside and outside |
| `evaluate.rs` | The tester: whether a point is inside the solid a Program makes |
| `skin.rs` | How a loft runs between its sections |
| `surface.rs` | Exact surfaces of the rebuilt body's faces |
| `deviation.rs` | How far two meshes are apart, both ways |
| `residual.rs` | Where the STL is still off the rebuild |
| `missing.rs` | What a gap says |
| **Older routes (§10), and what they share** | |
| `prism.rs` | A part as prisms along one direction; its slabs are the older routes' |
| `revolve.rs` | A turned part's axis and profile, voted from sections |
| `recipe.rs` | From sections to features |
| `walls.rs` | Outlines put on the STL's walls |

### `crates/stlr-plugin/src`: the plugin

| Module | What it does |
|---|---|
| **Entries** | |
| `lib.rs` | The component that SolidCraft calls |
| `entries.rs` | The plugin's entries, their fields and limits |
| `host.rs` | SolidCraft's interfaces as plain Rust |
| `heap.rs` | How much memory the plugin's data takes, and when the reading must end for it |
| `form.rs` | What a form fills in by itself |
| `compare.rs` | SolidCraft's own comparison with the STL, and what it settles |
| `sides.rs` | On which side of the model each test point of the check lies |
| `same_mesh.rs` | Whether a mesh body in the design is the STL just read |
| `mended.rs` | The faults mended in a run's STL, for the reply |
| `reading.rs` | The `read` entry |
| `choices.rs` | The question to a person, and the `choose` entry (§4.9) |
| **Building and checking** | |
| `designer.rs` | The designer pipeline, from the STL to the finished tree (§4) |
| `builder.rs` | Makes a Program's features in SolidCraft (§4.10) |
| `dimensions.rs` | A sketch's constraints and dimensions |
| `group.rs` | A sketch whose outline keeps its shape |
| `blend_build.rs` | Fillet and chamfer features |
| `round_sets.rs` | One fillet's edges in the sets a designer would pick |
| `edge_sets.rs` | The edges of a refused fillet or chamfer, in sets that can be made |
| `tries.rs` | The order in which a round's edges are tried |
| `flex.rs` | The flex test: every size 10% larger |
| `others.rs` | The flex test's second half: which diameters and radii also move faces that no size places |
| `rebuild.rs` | The `rebuild` entry, the check (§4.11), and the older routes' choice |
| `amounts.rs` | How much is off at a gap, and which way |
| `marks.rs` | The notes at missing features |
| **Older routes (§10)** | |
| `features.rs` | The older routes' feature tree |
| `multi.rs` | Parts made from several sides |
| `rounds.rs` | Rounded edges along the caps of such a part |
| `turned.rs` | Turned parts, by sections |
| `intent.rs` | The recipe: what a caller may change |

`crates/probe-plugin` is a small plugin that reproduces SolidCraft behaviour for bug reports.

## 10. The legacy routes

- **What they are:**
  - extrusions (runs of slabs);
  - turned (a profile voted from sections, with section bridges and lugs);
  - sides (outline trims and side additions);
  - sections (stacked section extrudes);
  - the slab fallback.
- **Status:** they are the fallback when no usable tree was found (decisions 208 and 160-p1.1, the user's direction), until nothing needs them any more (#448). `legacy_routes: true` runs them alone.
- **Rules:**
  - Don't extend them.
  - They hold no SolidCraft workarounds (decision 217).
  - A crash in them is fixed, since it ends the whole run. The reducer's section plane, which missed the part, is one.
  - Deleting them is the user's call.

## 11. Risks

- **Search cost.** Bounded by testing in the plugin (§4.5), the beam's width and the fuel (1e13). SolidCraft builds only the best trees.
- **The tester's fidelity.** Blends and shells are hard to test exactly in the plugin. They get tolerance bands, and SolidCraft verifies them.
- **The designer score is one judgement of conventions.** Goldens of all tiers and the user board check it, and questions (G8) mark where it can't decide.
- **SolidCraft bugs now hold parts back instead of being worked around.** Some STLs may come out worse until SolidCraft fixes them. #25682 (any refused command ends a run) limits trials to `timeline.add`; fixing it upstream would make trials simpler and faster.
- **Other exporters' meshes.** Slivers and strips break faces (§4.1). Region fits and volume-based tests carry what the faces miss.
- **Interacting features** (a slot through a boss, a pocket cut by a hole). Each proposal rests on its own walls and caps, and the search must not count a face twice.
- **Threads.** Helical faces don't fit the face model's surfaces. They are read from their periodic shape along the axis and matched to ISO metric sizes first.

## 12. Working rules

- **Read first:** this document, DECISIONS.md and decisions/, docs/solidcraft-notes.md and STATUS.md.
- **Log decisions.** Work autonomously (decision 179). Every choice that would otherwise be a question for the user goes into a file of its own in decisions/, in the pull request that makes it: the choice, the alternatives and why.
- **Issues and pull requests** ([CONTRIBUTING.md](CONTRIBUTING.md), [AGENTS.md](AGENTS.md)). Work starts from an issue, which may be large, and lands as small pull requests with detailed descriptions. Agents push their own branches and open issues and pull requests. Only maintainers merge into `master`.
- **No SolidCraft workarounds** (decision 217). A SolidCraft bug is reproduced, posted (search first, generic wording, no plugin named), and its golden put on hold.
- **One build or test at a time.**
  - `./build.sh` runs the tests, clippy, the WASM build, `plugin check` and the plugin tests.
  - `./build.sh --zip` comes before golden runs.
  - Never run `cargo fmt`: the repository uses wide hand formatting.
- **The golden originals never change.** Only `golden/freeze.py` adds parts, and it records the SolidCraft release that saved them.
- **The user's STLs are never committed or uploaded.** Their results may be summarised.
- **Clean room.** No GPL code and no code from other CAD tools. Algorithms come from published papers or first principles.
- **Commits** use the repository's noreply author email.
- **The newest SolidCraft release is always used** (docs/solidcraft-notes.md).
