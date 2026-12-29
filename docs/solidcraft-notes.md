# SolidCraft: what a command plugin can and can't do

Facts about SolidCraft that shape how STL Rebuild builds features, rechecked on **SolidCraft 0.71.0** (2026-12-25) where a line says so. The rest was last checked on 0.58.1. They were learned under the retired slice-based design (decisions 1–168, tag `legacy-slice-design`) and still hold. Check them again on each new release.

## The plugin runtime

- **Commands.** A command plugin may call only the commands its manifest lists (`stl-rebuild/plugin.json`, `commands`).
  - One run is one undo step.
  - Entry names can't contain underscores (`rebuild-mesh`, not `rebuild_mesh`).
  - A running app reloads plugin menus only on restart.
- **Fuel.** The plugin asks for 1e13, SolidCraft's most (decision 207; it asked 3e11 before).
  - SolidCraft's default "Max plugin fuel" is 1e11. Installing in the app asks the user to approve the higher figure, which can go up to 1e13 (#20034).
  - The CLI has no install review, so the tools pass `--plugin-limits tools/plugin-limits.json`.
  - `plugin.run` reports the fuel a run used, but only when it ends (#26189).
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
  - Command entries have no file picker (#24816; PR #25116 adds a `file` control).
- **Replies over 1 MiB end the run** (#25866). Guards in use:
  - `model.edges`: about 300 bytes an edge, so no more than 2,800 edges;
  - `model.faces`: about 300 bytes a face, so no more than 1,500 faces;
  - `sketch.inspect` once returned 1.58 MB.
- **`eprintln!` output is invisible.** To get debug details out, put them in the `Err` message. (A panic's message was lost too, until #26185 was closed on 2026-12-14.)

## SolidCraft's bugs are not worked around (decision 217)

The plugin uses SolidCraft as documented. When SolidCraft refuses a valid command or builds it wrongly:
- the bug is reproduced and posted (see "Posting SolidCraft issues" below);
- the golden it fails goes on hold in `golden/holds.json`;
- the hold comes out when a release fixes the bug (`python -I golden/run.py --held`).

The accommodations in the code today:

| Accommodation | Issue | What it is | Status |
|---|---|---|---|
| Risky features tried through `timeline.add`, then kept or deleted | #24815 (fixed) | The documented safe trial | Keep |
| Hole starts moved onto a face | — | `solid.hole`'s documented rule (0.56.0) | Keep |
| Fillets with `fit: "reduce"` | — | A documented option | Keep |
| Expressions sent as text to `timeline.add` | — | The schema takes text for any size | Keep |
| Replies kept under 1 MiB (`model.edges` guard); meshes under 16,384 triangles | #25866, #22706 | Staying inside documented limits | Keep; the issues ask for more room |
| The check's mesh refined in steps of at most 15% | #25864 | Staying under the documented 16,384-triangle cap of `model.mesh`, whose count jumps between close chords; no feature changes | Keep (decision 221: one coarse mesh made the check fail parts that match) |

Removed in T1 (decision 221), with the parts that need them on hold in `golden/holds.json`:
- a shell tried on the timeline, deleted, then made with `solid.shell` (#28744, fixed 9 Dec and released by 0.67.0): the timeline's shell is kept, and its face picks follow the faces;
- joins and cuts tried "parked" through `inspect.parameter_variants` (#25682): now tried in place on the timeline;
- cut sides pushed 0.05 mm past a face (#2963): cuts are drawn as read;
- unconstrained sketches (`loose_sketches`, #22139): the option is gone, and a recipe asking for it is refused.

No new workaround is added.

## Commands that fail

- **A command SolidCraft refuses returns its error to the plugin, and the run carries on** (since #25682 was fixed; checked on 0.71.0 with a fillet too large, wrong parameters, a body that isn't there, an extrude of an open sketch, a mesh too fine and 13 variants). Before, it ended the whole run.
  - The plugin still works as if it did: what can fail goes through a trial, and placements are checked before they are sent.
- **A failing feature must not stay.** `timeline.add` keeps a feature that fails and returns its `error`. Delete it, or the run is refused when it commits (0.71.0).
- **`timeline.add` refuses a number for an extrude's `extent.distance`** (0.71.0). Send it as text (`builder::extent_text`).
- **A fillet setback's `vertex` stays at its coordinates.** A size that moves the corner by more than about 5% of the body fails the fillet (SolidCraft #37630, 0.71.0).
- **A chamfer that just reaches patterned pieces is refused** ("the largest distance that fits" is a thousandth less), though it is made beside one such piece (SolidCraft #37905, 0.70.0).
- **`inspect.parameter_variants`** rebuilds copies of the design and reports failures without ending the run: up to 12 variant sets, each changing 1 to 16 parameters (0.71.0). It is the flex test.
  - It rebuilds only what a change reaches. A size set to the value it has gives no warnings at all.
  - `ok` is true when a feature only warns, such as a cut that no longer reaches the part.
- **Fillet `fit: "reduce"`** shrinks a radius that doesn't fit instead of failing, and `timeline.inspect`'s `warning` says by how much. The spikes are in `tools/probe/spikes/`; rerun them on each release. On 0.69.1 to 0.71.0 their 0.01 mm and 2 mm fillets beside a 5 µm face build, so those files no longer show a failure.

## Checkpoints

- `edit.checkpoint` and `edit.restore_checkpoint` go back exactly.
- Restoring one uses it up, and every checkpoint made after it too.
- SolidCraft keeps only the last 16 (0.71.0), so forget unused ones (`"forget": true`), or a caller's own may be dropped.

## Meshes

- **`model.mesh` gives at most 16,384 triangles and 8,192 vertices.** Asking for more is refused, and the error gives the count it would take (0.71.0; #22706).
  - The count jumps by about 3 times between nearby chords (#25864).
  - The check therefore refines its mesh in steps of at most 15% while the last reply is under 2/7 of the cap.
  - "Rebuild open STL" can read a mesh body of at most 16,384 triangles.
- **A body of more than about 3,500 faces can't be meshed for the check** within that cap, and the check refuses it.

## New in 0.70.0 (its release notes, 2026-12-24)

- **A ball is saved as STL with about a third of the triangles** (PR #36353). Golden round-end-pin's mesh changed, and that showed a fault in the plugin (decision 155-p3.1).
- **Fillet:** a round that would swallow a hole or boss is refused, and the message says where (PR #34293). `fit: "reduce"` can come out larger than on 0.69: that one made some rounds smaller than they had to be.
- **Fillet at the foot of a wall** is refused where a tube, or a boss with a hole through it, stands inside its width (#37977). SolidCraft's advice is to make the fillet first.
- **Fillet or chamfer on both edges of a narrow strip** can cut past the ends of those edges (#36478). One feature for each edge came out right.
- **Loft** through three or more curved sections no longer changes shape with where it lies (PR #33721).
- **Unchanged:** `timeline.add` still refuses a number for `extent.distance`, and `inspect.parameter_variants` still takes up to 12 sets.

## New in 0.76.0 (its release notes, 2026-12-28)

- **Fillets and chamfers:**
  - at the foot of a step whose top edge is rounded, one larger than the flat part of the wall can be refused where a hole, slot, rib or pin is in the way; before, it left a ledge (PR #38918). SolidCraft's advice is to make the hole or slot after the fillet;
  - around the foot of a sloped plate on a bar with a rounded top, a fillet can be refused that 0.75.0 builds;
  - one deeper than a notch that narrows downwards follows the notch's wall (PR #42534).
- **Circular patterns:** an angle that stacks all copies on the original is refused, and one that stacks some gives a warning (PR #40214).
- **Shells:** a small boss over a pocket's edge is hollowed, and a hole through a pocket's side keeps its wall (PR #42261, PR #41890). Some to the outside or to both sides are refused with a message now (PR #42481). One to the inside can still leave one of several touching solids full without a message (PR #41481).
- **Moved faces** beside a fillet that rests on an edge are refused; the plugin moves none (PR #42682).
- **Not in it:** the fix for the chamfer on a rim whose sketch plane is a hair off square (#39425), closed an hour after the release. `three-way-hub` stays on hold.

## New in 0.74.0 to 0.75.0 (their release notes, 2026-12-27)

- **Chamfers:**
  - several edges beside a round face in one step, and a loft's corner and foot edges, come out at the size asked; before, they could be wrong without a message (PR #41384, PR #41235);
  - one a hair larger than the step beside its edge builds again (PR #41096), and so do four sloped edges in one step (PR #41163);
  - one with two distances, on several edges of a shaft's flats in one step, can still come out at the wrong size without a message (#41202).
- **Fillets:**
  - all edges of a thin triangular plate, a rib's foot at a block's rim, and the edge where a hole meets a crossing bore build (PR #40117, PR #34310, PR #41093);
  - at the foot of a round boss exactly as wide as the flat between two rounded edges, the round comes out 4 to 13% off without a message; 0.73.0 refused it. The check finds that;
  - the three edges at a recess's corner are refused when the radius equals the recess's depth, and build at 0.001 mm less (#42385).
- **Copies:** a copied fillet or chamfer rounds its own edge, or stops with a message where the copy's edge can't be told apart (PR #40972).
- **Booleans:** bodies whose solids touch at whole faces, and a cutter that only just crosses an edge, build where they were refused (PR #40753, PR #39348). Intersecting cylinders of almost one radius give their common part (PR #41185).
- **Lofts:** sections of very different size no longer give a body that folds through itself (PR #38783), and a wall that crosses itself is refused (PR #41965).
- **Holes:** one that ends on a slanted far face goes right through (PR #36368).
- **Scripts** can run for up to ten minutes (PR #39110). The notes name no change to a plugin job's 600 seconds.

## New in 0.72.0 to 0.73.0 (their release notes, 2026-12-24 to 2026-12-26)

- **Extrude with a taper:** a side no longer runs through the one across from it, which 0.71.0 could do without a message (PR #39182, PR #38211). A deep inward taper of a slot whose round end is several arcs comes out right too (PR #39874).
- **Shell:**
  - walls beside a ball, on lofts and on thin ducts build again as in 0.70.0 (PR #39070, PR #38766), and open boxes keep feet and pins thinner than the wall (PR #38087);
  - a wall too thick for a small step beside the opening is refused, where it came out too thin at one corner before (#40622);
  - a round bar with an open end can lose the wall round a cross hole that breaks through that end, without a message (#40796). The check finds that.
- **Cuts:** one that would lose a whole piece is refused (PR #39469, PR #39477). A slot right across a turned block can still, rarely, leave out one of the pieces (#39048).
- **Fillets** of opposite edges that run into each other are refused as too large (PR #37358). A face with hundreds of edges takes seconds instead of minutes (PR #38996).
- **Chamfers:** a chamfer larger than the step beside its edge by less than 0.0004 mm can be refused (#40957).

## New in 0.71.0 (its release notes, 2026-12-24)

- **Join** is refused when it would lose part of a body (PR #36166), and **a cut** when it would leave the body whole although its tool lies inside it (PR #38037). 0.70.0 made both without a message.
- **Shell:**
  - a wall that is too thick is refused in seconds instead of minutes (PR #37944);
  - refused in rare cases, where 0.70.0 built it: a part with a ball joined to it (#38780), a cone with round notches in its rim (#38794), and some lofts (#38267, #38173);
  - in rare cases it leaves much of a block with slots solid, without a message (#37404, #38155). The check finds that.
- **Fillets and chamfers** that are too large can take much longer to be refused: up to a minute on a loft (#38005), up to 14 minutes on the rims of a bored ball (#38239).
- **Balls:** two pieces of one ball join in more positions (PR #37341). In rare cases the joined body has no volume (#38714).
- **Cutting many holes out of a ball** in one step takes two to three times as long (#38693).
- **Patterns and plugin limits:** the notes name no change to what the plugin uses.

## Geometry and the kernel

- **Near-coincident geometry is refused.** Faces whose corners nearly match but don't (microns or less apart) make booleans fail with `certified_vertex_gaps`.
  - #22139 was partly fixed in 0.57.0 (PR #26521): a single displaced corner builds, but 3 of 30 cases with every corner slightly off still fail.
  - Features that meet must share exact numbers.
- **A cut whose side lies exactly on a face of the body** can leave a sheet of no thickness (#2963). Cuts are drawn as read all the same (decision 221). A plain pocket open at a side builds right on 0.71.0.
- **A section plane that grazes a surface is refused.** Skip planes within half the tolerance of the part's extent.
- **`solid.hole` refuses a start point that isn't on a face** (0.70.0 and 0.71.0, with the point above the face or inside the body). The plugin moves the point itself, with a `view.pick` ray along the drill direction.
- **`inspect.classify_points`** says inside, outside or on for each point against a body's exact faces.

## Used from M1a (checked on 0.58.1)

- **`solid.extrude`** takes `taper` (degrees; positive widens the far end), `to` (a point on a face parallel to the sketch: up to it), `distance2` or `through_all2` (two sides) and `operation: intersect`. Through `timeline.add` these sizes go as text, as a distance does.
- **`sketch.dimension`** takes `value: "<expression>"` (a parameter's name), `type` (length, diameter...), `if_redundant: "driven"` (a dimension the sketch already fixes is placed as driven instead of refused) and `scale_sketch: false`.
- **`solid.hole` takes a `name`** (0.70.0; 0.58.1 did not), as the patterns and `solid.mirror` do.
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

- **`sketch.auto_constrain_from_datum`** leaves a sketch fully defined (dof 0). It used to round dimensions to 6 decimals; that was fixed by PR #26191 (#26188).
- **`sketch.dimension`** takes `value: "name = expression"`, which creates a named parameter as it dimensions.
- **The XZ world plane's frame:** x along +X, y down −Z, normal +Y.
- **A feature on a sketch with no closed profile is refused.** Count a sketch's profiles before using it.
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
  2. Unpack to `C:\dev-ai\solidcraft-<v>\cli`.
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

**Open issues that matter here** (state on 0.57.0):

| Issue | What | Effect |
|---|---|---|
| #22706 | `model.mesh` cap of 16,384 triangles | Limits "Rebuild open STL" and the check |
| #25866 | A reply over 1 MiB ends the run | Guards on `model.edges` and `model.faces` |
| #25864 | `model.mesh` counts jump about 3 times | Cautious refine steps |
| #22139 | Near-coincident joins fail | Exact shared numbers between features |
| #2963 | A cut on a face leaves a zero-thickness sheet | 0.05 mm clearance |
| #26187 | `files.read-file` has no range | The folder field for big STLs |
| #24816, PR #25116 | A file field for command plugins | A Browse button for `rebuild` |

Feature requests posted on 7 Dec: #27920 to #27925. They cover in-run fuel, checkpoints kept after a restore, sections as curves, point-to-surface distances, trimmed profile boundaries, and suppression in parameter variants.
