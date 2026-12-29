# SolidCraft: what a command plugin can and can't do

Facts about SolidCraft that shape how STL Rebuild builds features, as of **SolidCraft 0.77.0** (2026-12-30), the version that `build.sh` names. A line marked *(tried)* was tried on 0.77.0 with a script of its own. The other lines are in use by the plugin on 0.77.0, or give the version they were seen on. The state of each issue is its state on 2026-12-30. Go through this file when the version changes, and take out what no longer holds.

## The plugin runtime

- **Commands.** A command plugin may call only the commands its manifest lists (`stl-rebuild/plugin.json`, `commands`).
  - One run is one undo step.
  - Entry names can't contain underscores (`rebuild-mesh`, not `rebuild_mesh`).
  - A running app reloads plugin menus only on restart.
- **Fuel.** The plugin asks for 1e13, SolidCraft's most (decision 207).
  - SolidCraft's default "Max plugin fuel" is 1e11. Installing in the app asks the user to approve the higher figure, which can go up to 1e13.
  - The CLI has no install review, so the tools pass `--plugin-limits tools/plugin-limits.json`.
  - `plugin.run` reports the fuel a run used when it ends.
  - The plugin estimates its own fuel as it goes: about 1,900 per nearest-triangle test plus 1,350 per surface-fit residual, plus 1.5e9.
  - A face-model fit costs about 2e9 fuel per million residuals.
- **Other limits:**
  - memory: the default "Max plugin memory" is 128 MiB. The plugin asks for 512 (decision 423-p1.1), which the user approves at install, as the fuel. Not approved, no entry runs at all (`over_ceiling`); the tools allow it in `tools/plugin-limits.json`;
  - compute: up to 10 minutes of the plugin's own time per job (host calls don't count);
  - no run inside a run: `plugin.run` from a plugin is always refused, whatever is approved (0.73.0). A run that ends well can open a form of its own plugin, and OK there starts a new job (decision 383-p1.1);
  - no network.
- **Files.**
  - Files are read only through grants.
  - `files.read-file` returns at most 1 MiB with no offset (#26187), so STLs over 1 MiB need the folder field.
  - Command entries have no file picker (#24816, open; PR #25116, open, adds a `file` control).
  - A folder picked for one run lets the plugin read a file, but `file.insert_mesh` of the same file is refused (#43666, open).
- **Replies over 1 MiB end the run** (#25866). Guards in use:
  - `model.edges`: about 300 bytes an edge, so no more than 2,800 edges;
  - `model.faces`: about 300 bytes a face, so no more than 1,500 faces;
  - `sketch.inspect` once returned 1.58 MB.
- **`eprintln!` output is invisible.** To get debug details out, put them in the `Err` message.

## SolidCraft's bugs are not worked around (decision 217)

The plugin uses SolidCraft as documented. When SolidCraft refuses a valid command or builds it wrongly:
- the bug is reproduced and posted (see "Posting SolidCraft issues" below);
- the golden it fails goes on hold in `golden/holds.json`;
- the hold comes out when a release fixes the bug (`python -I golden/run.py --held`).

The accommodations in the code today:

| Accommodation | Issue | What it is | Status |
|---|---|---|---|
| Risky features tried through `timeline.add`, then kept or deleted | — | The documented safe trial | Keep |
| Hole starts moved onto a face | — | `solid.hole`'s documented rule | Keep |
| Fillets with `fit: "reduce"` | — | A documented option | Keep |
| Expressions sent as text to `timeline.add` | — | The schema takes text for any size | Keep |
| Replies kept under 1 MiB (`model.edges` guard); meshes under 16,384 triangles | #25866, #22706 | Staying inside documented limits | Keep; the issues ask for more room |
| The check's mesh refined in steps of at most 15% | #25864 | Staying under the documented 16,384-triangle cap of `model.mesh`, whose count jumps between close chords; no feature changes | Keep (decision 221: one coarse mesh made the check fail parts that match) |

No new workaround is added.

## Commands that fail

- **A command SolidCraft refuses returns its error to the plugin, and the run carries on** (seen on 0.71.0 with a fillet too large, wrong parameters, a body that isn't there, an extrude of an open sketch, a mesh too fine and 13 variants).
  - The plugin works as if it ended the run, which it did before: what can fail goes through a trial, and placements are checked before they are sent.
- **A failing feature must not stay.** `timeline.add` keeps a feature that fails and returns its `error`. Delete it, or the run is refused when it commits.
- **`timeline.add` refuses a number for an extrude's `extent.distance`** *(tried)*. Send it as text (`builder::extent_text`).
- **`inspect.parameter_variants`** rebuilds copies of the design and reports failures without ending the run: up to 12 variant sets, each changing 1 to 16 parameters *(tried)*. It is the flex test.
  - It rebuilds only what a change reaches. A size set to the value it has gives no warnings at all.
  - `ok` is true when a feature only warns, such as a cut that no longer reaches the part.
- **Fillet `fit: "reduce"`** shrinks a radius that doesn't fit instead of failing, and `timeline.inspect`'s `warning` says by how much. The spikes are in `tools/probe/spikes/`.

## Checkpoints

- `edit.checkpoint` and `edit.restore_checkpoint` go back exactly.
- Restoring one uses it up, and every checkpoint made after it too *(tried)*.
- SolidCraft keeps only the last 16 *(tried)*, so forget unused ones (`"forget": true`), or a caller's own may be dropped.

## Meshes

- **`model.mesh` gives at most 16,384 triangles and 8,192 vertices.** Asking for more is refused, and the error gives the count it would take *(tried; #22706, open)*.
  - The count jumps by about 3 times between nearby chords (#25864, open).
  - The check therefore refines its mesh in steps of at most 15% while the last reply is under 2/7 of the cap.
  - "Rebuild open STL" can read a mesh body of at most 16,384 triangles.
- **A body of more than about 3,500 faces can't be meshed for the check** within that cap, and the check refuses it.

## What SolidCraft refuses, or gets wrong without a message

From the release notes of 0.70.0 to 0.77.0 and the issues still open. The check finds the wrong ones, and the reply names them as gaps.

- **Fillets:**
  - refused: a round that would swallow a hole or a boss, or that runs into the round of the opposite edge. The message says where. `fit: "reduce"` makes the largest that fits;
  - refused: one at the foot of a rounded step, larger than the flat part of the wall, with a hole, slot, rib or pin in the way (0.76.0). SolidCraft's advice is to make the hole or slot after it;
  - refused: the three edges at a recess's corner when the radius equals the recess's depth. They build at 0.001 mm less (#42385, open);
  - wrong: at the foot of a round boss exactly as wide as the flat between two rounded edges, the round is 4 to 13% off (0.75.0);
  - wrong: at the foot of a rib close beside a slot, pocket or groove, a radius larger than the strip between them can leave a ridge along the slot (#42356, open);
  - a copied fillet or chamfer rounds its own edge, or stops with a message where that edge can't be told apart.
- **Chamfers** that are too large can take minutes to be refused: on a loft's foot (#38005, open), or on the rims of a bored ball (#38239, open).
- **Shells:**
  - refused: a wall that is too thick, and a cone with round notches in its rim (#38794, open);
  - wrong: much of a block with slots can stay solid (#37404, open), and a body of two touching solids can come out with one of them filled (#41481, open);
  - wrong: the wall round a closed hollow is left out when the body is several separate solids (#37666, open);
  - wrong: a round bar with an open end can lose the wall round a hole that breaks through that end (#40796, open).
- **Joins and cuts:**
  - refused: a join that would lose part of a body, a cut that would lose a whole piece, and a cut that leaves the body whole although its tool lies inside it;
  - wrong: a slot across a turned block can leave out one of the pieces (#39048, open), and two pieces of one ball can join into a body without a volume (#38714, open).
- **Lofts:** a wall that crosses itself is refused.
- **Circular patterns:** an angle that stacks all copies on the original is refused, and one that stacks some gives a warning.
- **Sizes that can't be changed later:**
  - where a point on a sketch's x axis has its distance from the origin as a dimension, Auto Constrain adds the same length again as a horizontal distance, and the size can't be changed any more *(tried; #43966, open)*. On the y axis, or with a horizontal distance, it can;
  - a hole on a pattern copy's face is lost when a size splits that face (#41120, open);
  - Auto Constrain leaves out the tangent where a line meets an arc on the sketch's origin (#43833, open).

## Geometry and the kernel

- **Near-coincident geometry is refused.** Faces whose corners nearly match but don't (microns or less apart) make booleans fail with `certified_vertex_gaps`.
  - A single displaced corner builds. Of 30 cases with every corner slightly off, 3 failed on 0.57.0 (#22139, open).
  - Features that meet must share exact numbers.
- **A cut whose side lies exactly on a face of the body** can leave a sheet of no thickness (#2963, open). Cuts are drawn as read all the same (decision 221). A plain pocket open at a side builds right *(tried)*.
- **A section plane that grazes a surface is refused.** Skip planes within half the tolerance of the part's extent.
- **`solid.hole` refuses a start point that isn't on a face** *(tried, with the point above the face and inside the body)*. The plugin moves the point itself, with a `view.pick` ray along the drill direction.
- **`inspect.classify_points`** says inside, outside or on for each point against a body's exact faces.

## Commands the plugin uses

- **`solid.extrude`** takes `taper` (degrees; positive widens the far end), `to` (a point on a face parallel to the sketch: up to it), `distance2` or `through_all2` (two sides) and `operation: intersect`. Through `timeline.add` these sizes go as text, as a distance does.
- **`sketch.dimension`** takes `value: "<expression>"` (a parameter's name), `type` (length, diameter...), `if_redundant: "driven"` (a dimension the sketch already fixes is placed as driven instead of refused) and `scale_sketch: false`.
- **`solid.pattern.rectangular`** and **`solid.pattern.circular`** pattern any features by name.

## Model data

- **`model.faces`** gives each face's `surface_type` (plane, cylinder, cone, sphere, torus, spline, other) with its parameters:
  - plane: normal and point;
  - cylinder: origin, axis, radius;
  - cone: apex, axis, half angle;
  - sphere: centre, radius;
  - torus: centre, axis, major and minor radius.
- **`model.edges`** gives each edge's start, middle and end. Fillets and chamfers pick edges by their middles.

## Sketches

- **`sketch.auto_constrain_from_datum`** leaves a sketch fully defined (dof 0).
- **`sketch.dimension`** takes `value: "name = expression"`, which creates a named parameter as it dimensions.
- **The XZ world plane's frame:** x along +X, y down −Z, normal +Y *(tried)*.
- **A feature on a sketch with no closed profile is refused** *(tried)*. Count a sketch's profiles before using it.
- **Two loops that both fit a `{"type": "curves"}` pick are refused as ambiguous.**

## Building and testing

- **Building:**
  - `./build.sh` runs the core tests, clippy, the WASM build, `plugin check` and the plugin tests.
  - `./build.sh --zip` also writes `dist/stl-rebuild-<version>.zip`, which the golden runner and `tools/user_runs.py` install. Build it before their runs.
  - Run one cargo build or test at a time.
  - Never run `cargo fmt`: the repository is hand formatted.
- **Python on Windows:**
  - run it with `-I`;
  - open files with `encoding="utf-8"` (the default is cp1252);
  - write bytes, or pass `newline=""`, where line endings matter;
  - `-I` ignores `PYTHONIOENCODING`, so call `sys.stdout.reconfigure(encoding="utf-8")` instead.
- **Try a new command first** from a script, or with the probe plugin (`crates/probe-plugin`, `tools/probe`), before using it in the plugin.
- **Golden part definitions:**
  - parameters are lengths, so write counts as `x / 1 mm` and angles as `x / 1 mm * 1 deg`;
  - a sketch plane needs both `x_dir` and `y_dir`;
  - the circle command is `sketch.circle.center`.

## Releases

- **Always use the newest SolidCraft release**, pre-releases included. Downloading its CLI is pre-approved.
  1. Fetch `solidcraft-cli-<v>-windows-x64.zip` and `SHA256SUMS.txt` from `tangency-labs/solidcraft`'s releases, and check the checksum.
  2. Unpack it to `solidcraft-<v>/cli`, in a folder beside this repository.
  3. Rerun `./build.sh`, the goldens and the user's STLs.
  4. Switch the defaults in `build.sh`, `golden/run.py`, `tools/rebuild.py` and `tools/probe/run_probe.py`.
  5. Log a decision.

## Posting SolidCraft issues

- Every SolidCraft bug or limit found goes on GitHub (`tangency-labs/solidcraft`):
  1. Search the open and closed issues first.
  2. Comment on an existing issue rather than opening a duplicate.
  3. Post a bug only with a reproduction built from scratch.
- **Describe the need generically.** Never name this plugin or what it does: write "a command plugin that builds features from geometry it has measured".
- Sign posts "Written with help from Claude Code."

**Open issues that matter here** (state on 2026-12-30):

| Issue | What | Effect |
|---|---|---|
| #22706 | `model.mesh` cap of 16,384 triangles | Limits "Rebuild open STL" and the check |
| #25866 | A reply over 1 MiB ends the run | Guards on `model.edges` and `model.faces` |
| #25864 | `model.mesh` counts jump about 3 times | Cautious refine steps |
| #26187 | `files.read-file` has no range | The folder field for big STLs |
| #24816, PR #25116 | A file field for command plugins | No Browse button for an STL |
| #43666 | A folder picked for one run isn't enough for `file.insert_mesh` | The STL has to be open first |
| #22139 | Joins that nearly coincide fail | Exact shared numbers between features |
| #2963 | A cut on a face can leave a sheet of no thickness | None is worked around |
| #41120, #43833 | A changed size loses a hole, or is refused | Goldens and the user's STLs whose sizes can't all change |
| #42385 | Three fillets at a recess's corner | Missing fillets (#400 here) |

Two requests are open too: a section as curves without a sketch (#27922), and features switched on and off in a parameter variant (#27925).
