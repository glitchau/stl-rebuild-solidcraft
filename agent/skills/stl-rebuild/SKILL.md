---
name: stl-rebuild
description: Rebuild an STL exported from CAD as an editable SolidCraft feature tree with the STL Rebuild plugin, then give the features and parameters design names. Use when the user asks to rebuild, convert, reverse-engineer or "make editable" an STL in SolidCraft.
---

# STL Rebuild

The STL Rebuild plugin turns an STL that came out of a CAD program into sketches, extrudes,
revolves, holes, patterns, fillets and chamfers with named parameters, and checks the result
against the STL. You drive it through SolidCraft's MCP server. Its entries are tools named
`stl-rebuild.analyse`, `stl-rebuild.rebuild`, `stl-rebuild.rebuild-mesh`, `stl-rebuild.build` and
`stl-rebuild.help`. If
they aren't listed, the plugin isn't installed or enabled: tell the user, and don't try to rebuild
the part by hand instead.

Your job is the plugin's **intent**: which reading of the part to build and what things are
called. The geometry always comes from the STL, and the check always runs at the user's tolerance.
Nothing you do may make a part look better than it is.

## Rules

- Ask the user for the file, its units and the tolerance if they haven't said. Don't pick the
  tolerance yourself, and never raise it to make a part pass.
- The file is a path inside the folder approved for the plugin at install. For a file over 1 MB,
  pass that folder as `folder` too.
- When the STL is already open in SolidCraft (a mesh body in the design), use
  `stl-rebuild.rebuild-mesh` instead: no file or folder, just `tolerance`, and `mesh:
  [{"type": "body", "name": ...}]` when the design has more than one mesh. It takes meshes of up
  to 16,384 triangles; for a finer one, use `rebuild` with the file.
- Each plugin call is one undo step. Undo a rebuild before building again, or the design ends up
  with two bodies.
- Report the verdict, the volume difference, the largest deviation each way, the flex test and the
  notes as the plugin gives them. "Outside tolerance" stays "outside tolerance".
- Unconstrained sketches (`loose_sketches`) only after the kernel refuses the constrained build:
  the error says "imprinting on a face failed" or "certified_vertex_gaps". Run the same recipe once
  more with `loose_sketches: true` and tell the user the sketches are unconstrained. Never use it
  for any other failure or to save time.

## Workflow

1. **Analyse.** Call `stl-rebuild.analyse` with `file`, `units` and `tolerance`. It changes nothing.
   Read `candidates`: each has a `route` (extrusions, turned, sides), a `direction`, a `summary`,
   the share of the surface it explains, `plugin_choice`, and the `recipe` that builds it.
   An empty list means this version can't rebuild the part: say why (`plan.why`) and stop.
2. **Choose.** Prefer the plugin's choice. Pick another candidate only when it is clearly how the
   part was designed: a plate extruded through its thickness rather than along its length, a
   turned part revolved rather than stacked. Take a screenshot of the reference if it helps.
3. **Build.** `stl-rebuild.rebuild` for the plugin's choice, or `stl-rebuild.build` with
   `recipe` set to the chosen candidate's recipe **as JSON text**.
4. **Read the reply.** `features` (each with the plugin's name for it), `parameters` (name and
   value), `verdict`, `check`, `flex_test`, `notes`, and `recipe`: the recipe that repeats the run.
5. **Name.** Look at the part (`screenshot`, `body_topology`, `measure`) and decide what each
   feature and parameter is: `base_plate`, `mount_hole_diameter`, `boss_height`, `wall_thickness`.
   Copy the reply's `recipe`, add
   - `features`: `{"Extrude 1": "Base plate", "Hole1": "Mount holes"}`,
   - `parameters`: `{"extrude_1_height": {"name": "base_thickness", "comment": "the plate"}}`,
   undo the run, and call `stl-rebuild.build` with it. Keys are the plugin's names from the reply.
   Parameter names are a letter or `_`, then letters, digits and `_`. A name the design already has
   is skipped with a note.
6. **Confirm nothing loosened.** The named build's `verdict`, `check.volume_mm3` and
   `check.deviation` must equal the unnamed run's: names don't change geometry. If they differ,
   say so.
7. **Summarise** for the user: what was built, the verdict and numbers, the parameters by their
   new names, the notes, and anything left for them to finish by hand.

## The recipe

```json
{
  "schema": "stl-rebuild.recipe/1",
  "route": "extrusions",
  "direction": [0, 0, 1],
  "round_edges": true,
  "loose_sketches": false,
  "body_name": "Bracket",
  "features": {"Extrude 1": "Base plate"},
  "parameters": {"extrude_1_height": {"name": "base_thickness", "comment": "the plate"}}
}
```

- `route`: `auto` (the plugin decides), `extrusions`, `turned` or `sides`.
- `direction`: the extrusion direction, the axis, or the main side. It must be one a candidate
  offers; anything else is refused.
- `round_edges`: put rounded cap edges back as fillets (default true).
- Unknown keys are refused, and so is a tolerance: the tolerance is the run's, not the recipe's.

The last run's recipe is also saved in the design, so the user can repeat or audit it.
