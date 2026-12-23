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
`stl-rebuild.rebuild`, `stl-rebuild.rebuild-mesh`, `stl-rebuild.choose`, `stl-rebuild.build` and
`stl-rebuild.help`. If they aren't listed, the plugin isn't installed or enabled: tell the user, and don't rebuild the
part by hand instead.

**The plugin proposes, you refine.** Its own tree is complete without you. Your job is to make it
read better, at the feature level, by editing the Program and building it again. The geometry
comes from the STL and the check runs at the user's tolerance: nothing you do may make a part look
better than it is.

## Rules

- Ask the user for the file, its units and the tolerance if they haven't said. Don't pick the
  tolerance yourself, and never raise it.
- The file is a path inside the folder approved for the plugin at install. For a file over 1 MB,
  pass that folder as `folder` too.
- When the STL is already open in SolidCraft (a mesh body in the design), use
  `stl-rebuild.rebuild-mesh`: just `tolerance`, and `mesh: [{"type": "body", "name": ...}]` when
  the design has more than one mesh. It takes meshes of up to 16,384 triangles.
- Each plugin call is one undo step. Undo the last rebuild or build before building again, or the
  design ends up with two bodies.
- Never add a feature only to close a gap. Add one for a gap only when you can say which of the
  gap's faces it explains and what kind of feature made them.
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
   - `gaps`: each region no feature explains, with `area_mm2`, `faces`, `surfaces`, `centre`, `bbox`
     and `why`;
   - `verdict` and `check`: how far the solid is from the STL (gaps count as off);
   - `flex_test`: whether the tree rebuilds with each parameter 10% larger;
   - `choices`: `null`, or two designs that fit the STL equally well (see "When two designs fit");
   - `program`: the tree as data (schema `stl-rebuild.program/1`).
3. Refine the Program where it helps a person read and edit the part:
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
4. Undo the rebuild, then `stl-rebuild.build` with `program` (the edited JSON, as text), `file` and
   `tolerance`. An edit that makes the part worse is reported as worse: compare the verdict, the
   gaps and the deviation with the run before, and keep the better tree.
5. Report to the user: the tree in a sentence or two, the verdict, the gaps (where and what kind of
   surface), the volume difference, the largest deviation and the flex test, as the reply gives
   them.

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
- Edges are named by a point on them; faces by the face model's ids in `explains`.
- `stl-rebuild.help` has the full list.
