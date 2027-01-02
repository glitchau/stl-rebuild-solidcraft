---
name: stl-rebuild
description: Rebuild an STL exported from CAD as the feature tree a designer would draw in SolidCraft (extrudes, cuts, holes, patterns, fillets, chamfers, named parameters) with the STL Rebuild plugin, then refine that tree by editing its Program. Use when the user asks to rebuild, convert, reverse-engineer or "make editable" an STL in SolidCraft.
---

# STL Rebuild

The STL Rebuild plugin reads an STL of one part, recognises the features a person would have
drawn from its faces, and builds them in SolidCraft: a base extrude, bosses, pockets, steps, slots,
through cuts, holes (counterbored, countersunk, drilled), patterns, then fillets and chamfers. Key
sizes are named parameters and every sketch is fully defined. It checks the result against the
STL at the user's tolerance.

What it can't recognise is **left out of the solid and reported as a gap** (where, how big, which
faces). It never fills a gap with slices or stacked extrudes. When nothing is recognised there is
no body, only the gaps.

You drive it through SolidCraft's MCP server. Its entries are tools named `stl-rebuild.analyse`,
`stl-rebuild.rebuild`, `stl-rebuild.rebuild-mesh`, `stl-rebuild.choose`, `stl-rebuild.build`,
`stl-rebuild.check` and `stl-rebuild.help`. If they aren't listed, the plugin isn't installed or enabled: tell the user, and don't rebuild the
part by hand instead.

**The plugin proposes, you refine.** When its tree is complete, your job is to make it read better,
at the feature level, by editing the Program and building it again. When it is unfinished, finish
it first, one gap at a time (see "Finishing a design from its gaps"). The geometry
comes from the STL and the check runs at the user's tolerance: nothing you do may make a part look
better than it is.

## Rules

- Ask the user for the file, its units and the tolerance if they haven't said. Don't pick the
  tolerance yourself, and never raise it.
- The file is a path inside the folder approved for the plugin at install. For a file over 1 MB,
  pass that folder, or one inside it, as `folder` too: SolidCraft ends the run for any other,
  unless the same STL is open in the design already.
- When the STL is already open in SolidCraft (a mesh body in the design), use
  `stl-rebuild.rebuild-mesh`: just `tolerance`, and `mesh: [{"type": "body", "name": ...}]` when
  the design has more than one mesh. It takes meshes of up to 16,384 triangles.
- Each plugin call is one undo step. Undo the last rebuild or build before building again. Without
  that, the design keeps the old part in the same place as the new one. Do so only to compare the
  two: the new body, features and parameters get names of their own (`bracket 2`, `Base (2)`,
  `base_width_2`), as the reply lists them. An extrude up to a face (`extent.to`) follows the old
  part's face there, so undo first when the Program has one.
- Never add a feature only to close a gap. Add one only when you can say what kind of feature is
  missing there. Leave a gap you can't name, and tell the user where it is.
- Which of two equally good designs to build is the user's decision, not yours. Ask when the reply's
  `choices` has `person_needed: true`, and only then (see "When two designs fit").
- Never pass `ask`. It is for SolidCraft's own form, and a run of yours that would open a form fails.
- Don't use `legacy_routes: true`. It runs the retired slice-based routes, kept for comparison only.

## Workflow

1. `stl-rebuild.rebuild` (or `analyse` first to see the candidates and the proposed Program
   without changing the design).
2. Read the reply:
   - `features`: each SolidCraft feature made, its `kind` and how many faces it explains;
   - `parameters`: the named sizes. When one of them, made 10% larger, breaks a feature (a cut that no
     longer reaches the part, say), its result in `flex_test` is not `ok` and lists it in `broke`;
   - `design` (from `rebuild`, `rebuild-mesh` and `build`): `complete`, `unfinished` (kept with its gaps),
     `routes` (a solid of an older method; `gaps` says where it is off) or `not usable`;
   - `gaps`: each place where something is missing or wrong, with `area_mm2`, `at` (a point on the
     surface there) and `why`, and most with `bbox`, their box in mm. See "Finishing a design from
     its gaps";
   - `verdict` and `check`: how far the solid is from the STL (gaps count as off);
   - `flex_test`: whether the tree rebuilds with each parameter 10% larger. `results` has those tried
     alone. On a large part, `together` names those that held when changed several at a time: likely
     safe, but not proven one by one. `untried` names those there was no time for. A diameter or radius
     that holds but also shifts faces no size places has `moves`: the `feature` and by how many `mm`
     (a shoulder placed by a slope alone, say). Tell the user, or give that place a size of its own.
     `moves_untried` names those not looked at for this;
   - `mended`: only when the STL had small faults: what was mended before it was read, and where
     holes were closed. Tell the user;
   - `choices`: `null`, or two designs that fit the STL equally well (see "When two designs fit");
   - `program`: the tree as data (schema `stl-rebuild.program/1`).
3. If `gaps` isn't empty, finish the design first.
4. Refine the Program where it helps a person read and edit the part:
   - rename features (`name`) and parameters (rename the parameter and every expression using it):
     `plate_thickness`, `mount_hole_diameter`, `rib_spacing`;
   - merge two features into one, or split one; reorder features;
   - change a feature's kind where its faces allow (a blind pocket into a through cut);
   - move a sketch to another plane or face;
   - turn equal features into a pattern (`kind: pattern`) or a mirror (`kind: mirror`);
   - hollow the part with a shell (`kind: shell`: `faces`, a point on each opening, and
     `thickness`), or lean walls with a draft (`kind: draft`: `faces`, `angle`, and the neutral
     plane's `origin` and `normal`), where the faces say so; drafted walls are usually one
     tapered extrude (`extent.taper`, degrees, positive widening the far end);
   - drop a low-confidence feature (its faces become a gap).
5. Undo the rebuild, then `stl-rebuild.build` with `program` (the edited JSON, as text), `file` and
   `tolerance`. An edit that makes the part worse is reported as worse: compare the verdict, the
   gaps and the deviation with the run before, and keep the better tree.
6. Report to the user: the tree in a sentence or two, the verdict, the gaps (where and what kind of
   surface), the volume difference, the largest deviation and the flex test, as the reply gives
   them.

## Finishing a design from its gaps

An unfinished design is an ordinary SolidCraft model with something missing or wrong. Take one gap,
the largest first, make the one change that belongs there, check that the gap is gone, and only then
take the next.

**1. Read the gap.** `text` says what is missing where the plugin can tell, such as "a round hole,
22 mm across and 30 mm long, in Base": its `kind`, its size and the feature it sits `on`. The size is
read from the faces to 0.1 mm, so measure before you draw. Gaps with the same `part_of` are one
missing feature. Those with the same `alike` are equal in kind and size, such as the copies of a
pattern, and `text` says where the others are: add the feature once and pattern it. Where `kind` is `unknown`, go by the sort of gap:

| The gap has | What it means |
|---|---|
| `off` | The check found a place where the model and the STL differ. `extra`: the model has material that the STL lacks. A cut, pocket or hole is missing, or a later feature filled one. `missing`: the STL has material that the model lacks. A boss, rib or other added feature is missing, or a later cut took it away. `mixed`: the surface is off both ways, so a feature there probably has a wrong size or place. `sheet`: a face of no thickness is left over, and the feature named in `why` is probably wrong. |
| `faces` and `surfaces`, no `feature` | The plugin read these faces of the STL and found no feature for them. `surfaces` says what they are (`plane`, `cylinder`, `cone`, `torus`, ...). `beyond` says how the model is off there: `off` as above, the area each way and the largest distance. |
| `feature` | SolidCraft refused the feature with that id. `why` says what it said. |

**2. See whether the design already has it.** Then the order of the features is wrong, not their
number. Where the plugin can tell, `undone` names the `feature` that has the shape and those that undo
it (`by`), and `text` ends with it: "the design has it already, in Lug 1, and Step 1 cuts it away".
Without `undone`, look in the `program` for features that reach into the gap's `bbox`:

- `missing`, and an earlier feature adds that very shape: a later cut takes it away. Move the cut
  before it, or remove the cut if the STL doesn't show it.
- `extra` inside an earlier bore, pocket or hole: a later boss or branch fills it. Cut the bore again
  after that feature, with the bore's own sizes.

**3. Otherwise work out the feature.** `bbox` gives its size and place, and `at` a point on its surface.
Where `text` names two features, they are two: add them one after the other.
`stl-rebuild.analyse` changes nothing, and its `candidates` list the shapes the plugin read,
some of which may be the missing one. With `candidates_frame` in the reply, the part lies askew or off
the origin, and the candidates' points and directions are in that frame: its `origin`, `x`, `y` and `z`
are in the design's coordinates. An extrude or a hole comes with its levels or diameter; a turned
shape (`axis_direction`) with its `diameters_mm`, its place `along_axis_mm` from `axis_origin`, its
`angle_deg` if it goes part of the way round, and its outline in `profile_mm`. For any other size,
measure the STL's mesh body: it is hidden in the design under the name in `reference`. If you still
can't name the feature, leave the gap.

**4. Make the change, in one of two ways.** Stay with one of them for a design: undoing a build, or
building again, loses what was added in SolidCraft. So after adding features by hand, also rename and
refine in SolidCraft, not through the Program.

- **Through `build`**, when a Program can hold the feature, so that the plugin checks it:
  1. Take the `program` of the last reply. Add the feature to `features`, after those it needs, after
     any cut that would take it away, and before the fillets and chamfers. Add its sizes to
     `parameters`. Copy the form from a feature of the same kind in the `program`. Equal features
     around an axis are one feature and a `pattern`.
  2. Undo the last run (`edit.undo`), then run `stl-rebuild.build` with that Program and the same
     `file`, `units` and `tolerance`.
- **In SolidCraft**, for a feature a Program can't hold, when a few commands are simpler than an
  edited Program, or when the user has changed the design since the rebuild: draw it with
  SolidCraft's own commands on the rebuilt body (`body` in the reply), with a fully defined sketch
  and named parameters like the others. Then run `stl-rebuild.check`.

**5. Check that the gap is gone** and that there is no new one. If not, undo and look again.

- **After a `build`,** read `design` and `gaps`. `complete` means that nothing is left to finish.
  `unfinished` means that `gaps` lists what this design still lacks. With `complete`, `verdict` can
  still say `outside tolerance`: SolidCraft found nothing off at the places in doubt, but its comparison
  of the whole surfaces (`check.compare`) has regions that count, or could not be made. Report both.
- **After adding a feature in SolidCraft,** run `stl-rebuild.check`. It needs no parameters: it finds
  the part and its STL by itself, uses the rebuild's tolerance, and changes no feature and no size. Its
  `design`, `gaps` and `verdict` mean what a rebuild's do, and `off_percent` says how much is still
  off. It has no `program`, and its gaps never name a feature that was planned (`undone`, `feature`).
  - It refuses with the field `body` or `mesh` when the part was renamed or split: give that field, as
    `[{"type": "body", "name": ...}]`. For an STL over 1 MB of more than 16,384 triangles, pass the `folder` it is in.
  - `moved_mm` in the reply means that the part was moved off its STL. Move it back before anything else.
  - `off_percent` went up, or there is a gap that wasn't there: undo the check and your change.
  - Once at the end, run it with `sizes: true`. `flex_test` then says whether the design rebuilds with
    each named size 10% larger, yours first.

**6. The marks.** Each missing feature also has a note in the design, on the annotation plane
"Missing features" (12 at most, and one that counts the rest); gaps with the same `part_of` share it, and where there are too many, so do those with the same `alike`.
A `build` makes them anew. A `check` takes away the notes of closed gaps, keeps the others and adds one for a new gap; each gap in its reply says its `note`. Don't delete them yourself.

### Example: a mark on a round wall

A cup has a triangle sunk 1 mm into its outside, with a floor that follows the wall. The rebuild makes the cup,
and the triangle as a straight cut, `Cut 1`. One gap is left: "1 face(s) of the STL (cylinder) within 18 x 2.3 x 14 mm,
on Cut 1; the model lacks material here, by up to 2.77 mm".

1. The gap is a cylinder on a cut's floor, 19 mm from the axis, and the wall is at 20 mm. So the floor follows the
   wall, 1 mm deep, and `Cut 1` is the wrong kind of feature. A Program has no feature for that.
2. `timeline.delete {"features": ["Cut 1"]}` keeps its sketch, which has the right outline.
3. `parameters.add {"name": "mark_depth", "expression": "1 mm"}`, then `solid.emboss {"sketch": "Cut 1 sketch",
   "depth": "mark_depth", "mode": "deboss", "face": [0, -20, 3], "targets": ["marked-cup"], "name": "Mark"}`.
4. `stl-rebuild.check {}` replies `design: complete`, no gaps, and the note is gone. Delete the parameter
   `cut_1_depth`, which nothing uses now.

An STL of several bodies has a reply for each in `trees`. `build` checks a Program against the
whole STL, so finish those in SolidCraft. `check` compares each with its own body of the STL.

## When two designs fit

Rarely, an STL can be drawn in two ways that fit it equally well, such as one revolve or two stacked
extrudes. The plugin builds its own choice, and the reply's `choices` lists both: `options` (each
with its `id`, `features` and `kinds`), the id `built`, and `person_needed`.

- **When `person_needed` is true**, ask the user before you refine anything. Say which design is
  built and how the other differs, in their words ("one turned profile, or a disc with a boss on
  it"), not by its id.
- **If they keep the one built**, carry on.
- **If they want the other**, call `stl-rebuild.choose` with `choices` set to its id. It takes out
  the design built before and builds the other, as one undo step, so don't undo first. For a file
  over 1 MB, pass `folder` too. If it refuses because the part has been changed since, undo back
  to before the rebuild and run `stl-rebuild.rebuild` with the same `choices`.
- **If the user already told you** which design they want, call `choose` without asking.
- **If you can't ask** (nobody is there to answer), keep the one built and report that there was a
  choice.

## The Program, briefly

```json
{
  "schema": "stl-rebuild.program/1", "units": "mm", "body_name": "Bracket",
  "parameters": [{"name": "base_height", "value": 6}],
  "features": [
    {"id": "Base", "name": "Base", "kind": "extrude", "operation": "new",
     "sketch": {"plane": {"world": "XY", "offset": 0}, "loops": [[{"line": [[0, 0], [90, 0]]}, "..."]],
                "dimensions": [{"name": "base_length", "type": "length", "curve": 0}]},
     "extent": {"distance": "base_height", "direction": "positive"},
     "explains": {"faces": [0, 1, 2, 3, 4, 5], "area_mm2": 11301.7}},
    {"id": "Holes 1", "kind": "hole", "at": [[8, 8, 6]], "direction": [0, 0, -1], "diameter": "hole_1_diameter",
     "pattern": {"type": "grid", "dir1": [1, 0, 0], "count1": 2, "spacing1": "hole_1_spacing"}},
    {"id": "Fillet 1", "kind": "fillet", "edges": [{"point": [0, 0, 3]}], "radius": "fillet_1_radius"}
  ],
  "leftovers": [{"region": 0, "kind": "torus", "area_mm2": 12.5, "faces": [40]}]
}
```

- Extrude `operation`: `new` (the first feature only), `join`, `cut`, `intersect`. `extent`:
  `distance` (left out: through all), `direction` (`positive` or `negative` along the sketch
  plane's normal, or `symmetric`), and optionally `taper` (degrees), `to` (a point on the face it
  goes up to), `distance2` or `through_all2` (two sides).
- A sketch's `face` (a point) puts it on the body's face there when the body has one; `regions`
  (points) pick which regions of the sketch the feature uses.
- A `revolve` has a `sketch`, an `axis` (`origin` and `dir`) and an `operation`. For part of a turn, such
  as a lug, it also has an `angle` in degrees, and `symmetric: true` puts half of it on either side of the
  sketch's plane.
- A `pattern` feature copies earlier ones: `"features": ["Lug 1"], "pattern": {"type": "circular", "axis":
  {"origin": [0, 0, 0], "dir": [0, 1, 0]}, "count": 3}`. Give it the base's own axis.
- A `grid` pattern can leave places out with `"skip": [4, 7]`: place 1 is the feature itself, and they are
  numbered along `dir2` first. With `"centred": true` the copies go out both ways from the feature, in the
  order 0, 1, -1, 2, -2 along each direction. For staggered rows give `dir2` at 60 degrees and both
  directions one spacing.
- Edges are named by a point on them; faces by the face model's ids in `explains`.
- `stl-rebuild.help` describes the entries and names the feature kinds.
