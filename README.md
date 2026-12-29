# STL Rebuild for SolidCraft

A [SolidCraft](https://github.com/tangency-labs/solidcraft) plugin that turns an STL exported from CAD into the feature tree a person would have drawn to design the part:
- a base extrude or revolve;
- the bosses, ribs, pockets, slots, cuts and holes that shape it;
- its patterns, mirror, shell and draft;
- the fillets and chamfers that finish it.

Sketches sit on sensible planes and faces, and the sizes a designer would change are named parameters. The plugin then checks the rebuild against the STL. Regions it can't recognise as designer features are left out and reported, never filled with slices.

It is meant for single parts exported from CAD (clean, exact facets), not for scans or assemblies.

**State:** the plugin works, and it is measured at every release. The current numbers are in [STATUS.md](STATUS.md), and the design is in [DESIGN.md](DESIGN.md).
- It builds a designer tree. When features are missing from a tree that is still usable, it keeps the tree and says what is missing and where.
- When there is no usable tree, it also builds the part the older way: slab extrudes along one direction, outline trims and stacked sections. It then keeps the solid that is nearer the STL and says which one that is. A short unfinished tree (five features at most) also gives way to an older-style solid that fits the STL and is as short.
- Of the 14 STLs from real projects that every release is run on, none needs the older kind of tree now. Four are still unfinished.

## Using it

**New here? The [user guide](docs/guide.md) shows every step with pictures:** installing, rebuilding an STL, changing a size and adding what is missing.

Download `stl-rebuild-<version>.zip` from the [releases](https://github.com/glitchau/stl-rebuild-solidcraft/releases), or build it (see "Building"), and install it in SolidCraft under Preferences > Plugins. `build.sh` names the SolidCraft version the plugin is tested on. An older SolidCraft refuses it, and says which version it needs. SolidCraft looks for new releases of the plugin here and offers them on its card in Preferences > Plugins. The plugin asks for the most fuel SolidCraft allows, which is more than its default "Max plugin fuel", and 512 MiB of memory where the default is 128, so the install asks you to allow both. It also asks to read the clock, so that a slow computer gets a design before SolidCraft's time limit ends the run. It adds:

| Entry | Where | What it does |
|---|---|---|
| Rebuild open STL | Model ribbon, STL Rebuild group, menu | Rebuilds the mesh body that's open or selected (File › Open, or File › Insert › Mesh…). |
| Rebuild STL file | STL Rebuild group, menu | Rebuilds an STL of any size. Open it first (File › Open): the form then fills in its name, and the folder of the last STL. For another folder, press Browse… |
| Read STL only | STL Rebuild group, menu | For an STL that a slow computer can't rebuild in SolidCraft's ten minutes: only reads it, and then opens Build with what it found. Its form opens by itself after a rebuild that ran out of time. |
| Analyse STL | STL Rebuild group, menu | Shows how it would build the part. Changes nothing. |
| Build | STL Rebuild group | Builds what it is given: what Read STL only found, or a Program (for agents). |
| Check against the STL | STL Rebuild group, menu | For a design you finished or changed by hand: says how well it fits the STL now, and takes away the notes of the gaps you closed. Changes no feature. |
| STL Rebuild Help | STL Rebuild group, menu | The workflow, for people and agents. |

### Why it asks for a folder

**The plugin asks for a folder when you install it, and again in the Rebuild STL file form, because of a current limitation in SolidCraft. A plugin can't open a file picker for a single STL: SolidCraft only lets it read files in a folder you have allowed. This is being worked on, so that you can browse straight to the STL (SolidCraft #24816).**

- **When you install it,** you approve one folder that the plugin may always read. Choose the one you keep your STLs in. To change it later, install the same zip again: the window shows the folder, and you can pick another.
- **In the form,** Browse… picks the folder the STL is in, not the STL itself. SolidCraft hands over a file of more than 1 MB only through that field. The form fills in the last folder you used.
- **A folder you haven't approved** works for one run at a time, so pick it again each time. Open the STL first (File › Open), or SolidCraft refuses to put it in the design (SolidCraft #43666).

Each run has a tolerance, 0.05 mm by default. The reply lists the features made, the volume difference and the largest deviation in both directions. Agents working through SolidCraft's MCP server should call `stl-rebuild.help` first.

From the command line, `tools/rebuild.py` installs the plugin into a scratch folder and rebuilds STL files with the SolidCraft CLI:

```
python -I tools/rebuild.py part.stl --tolerance 0.05 --out out/runs
```

### Finishing a design

When the reply's `design` says `unfinished`, the model is most of the part and `gaps` lists what is missing or wrong. Each missing feature is also marked in the design by a note, on the annotation plane "Missing features" (12 at most, and one that counts the rest). Take them one at a time:

1. **Read the note.** "Missing" says which feature to add, such as "a round hole, 22 mm across and 30 mm long, in Base", or how large the place is where the plugin can't name it. "Too much material" usually means that a cut is missing there. The design may already have the feature: a later cut can take a lug away, and a later boss can fill a bore. Then change the order, or cut again.
2. **Add the feature** in SolidCraft, on the rebuilt body. The STL is in the design as a hidden mesh body to measure from.
3. **Run Check against the STL** (`stl-rebuild.check` for an agent). It compares the part with the STL again. The notes of closed gaps go away, the open ones stay, and a place that got worse gets a new note.

An agent can also add the feature to the reply's `program` and run Build, which checks the part again. It does one or the other: building again loses what was added by hand. The steps for agents are in [the skill](agent/skills/stl-rebuild/SKILL.md) and, for SolidCraft's own Assistant, in [this prompt](agent/assistant-prompt.md).

## Building

You need:
- Rust, with the `wasm32-unknown-unknown` target;
- [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools);
- Python 3;
- SolidCraft's command line (`solidcraft-cli`), from [its releases](https://github.com/tangency-labs/solidcraft/releases).

By default, `build.sh` looks for the version it is tested on in a folder beside this repository; the path is at the top of the script. Set `SOLIDCRAFT_CLI` to use another.

```
./build.sh            # test, lint, build, check the package, run the plugin's own tests
./build.sh --zip      # also write dist/stl-rebuild-<version>.zip
```

## Layout

| Path | What's there |
|---|---|
| `DESIGN.md` | The design, its rules, and a map of the code. Read it first. |
| `DECISIONS.md` | Design decisions 169–250, with the reason. Decisions 1–168 belong to the retired design: see the git tag `legacy-slice-design`. |
| `decisions/` | Every later design decision, one file each, named by the issue and part that made it. |
| `STATUS.md` | Where the work stands. |
| `docs/guide.md` | How to use the plugin, with pictures. |
| `docs/solidcraft-notes.md` | What a SolidCraft command plugin can and can't do. |
| `crates/stlr-core` | The analysis, in plain Rust with no SolidCraft dependency: STL reading, the face model (faces on planes, cylinders, cones, spheres and tori), blend recognition, the Program (the feature tree as data), snapping, and the deviation check. |
| `crates/stlr-plugin` | The plugin: it builds the features through SolidCraft's commands and checks the result. |
| `crates/probe-plugin` | A small plugin used to reproduce SolidCraft behaviour for bug reports. |
| `stl-rebuild/` | The plugin's manifest and its test cases. |
| `golden/` | The golden set: the runner, the part definitions and the reports. The frozen original designs are in [stl-rebuild-goldens](https://github.com/glitchau/stl-rebuild-goldens), a submodule at `golden/originals`. |
| `tools/` | Command-line rebuilds, test fixtures, and the probe's runner. |
| `schemas/` | The Program's JSON schema. |
| `CONTRIBUTING.md`, `AGENTS.md` | How a change gets in: large issues, small pull requests, and only maintainers merge. Coding agents start at AGENTS.md. |
| `.claude/skills/` | The contributor skills: issues, pull requests, watching them, and work taken end to end. |
| `.github/` | The issue and pull request templates, and the PR checks (`tools/pr_check.py`). |

Clone with `--recurse-submodules` to get the golden originals too.

## What it can and can't read

Each kind of shape, with a golden part as the example. The goldens are in [stl-rebuild-goldens](https://github.com/glitchau/stl-rebuild-goldens), and [the last release's report](golden/reports/REPORT.md) says how each part came back that was a golden then.

| Shape | What it becomes | Example | Not yet |
|---|---|---|---|
| Plates, blocks, bosses, ribs, pockets, slots, steps | Extrude, on any plane | `pillow-block` | |
| Turned parts, grooves, lugs | Revolve, full or partial | `stepped-shaft` | |
| Holes: simple, counterbored, countersunk, drilled | Hole | `hole-stacks` | |
| Equal features in a row, a grid, a circle or staggered rows, also with places left out | Pattern | `honeycomb-panel` | |
| Fillets and chamfers | Fillet, Chamfer | `block-three-blends` | Some that SolidCraft refuses ([#400](https://github.com/glitchau/stl-rebuild-solidcraft/issues/400)) |
| Even walls, open or closed all round | Shell | `shelled-box`, `closed-float` | |
| Drafted walls | Extrude with a taper | `moulded-case` | Some drafted parts whose STL has two decimals ([#436](https://github.com/glitchau/stl-rebuild-solidcraft/issues/436)) |
| Ellipses and free curves | Ellipse or spline in the sketch | `ellipse-plate`, `spline-plate` | A curved dome on a part that isn't turned ([#435](https://github.com/glitchau/stl-rebuild-solidcraft/issues/435)) |
| Letters, raised or cut in | Extrude of their outlines, not text | `raised-letters` | |
| Metric, inch, trapezoidal and pipe threads (straight and tapered), with up to three starts | Thread | `tapped-hole-m6`, `screw-unf` | |
| Springs, helical tracks | Coil | `spring`, `boss-track` | |
| Gears and ratchets | One tooth and a pattern, or a twisted outline | `timing-gear`, `helical-gear` | Round sizes in a helical gear's outline ([#440](https://github.com/glitchau/stl-rebuild-solidcraft/issues/440)) |
| Rods, tubes and grooves along a path | Sweep | `bent-tube`, `closed-groove` | Some sections that aren't round, on a path that bends in two planes ([#439](https://github.com/glitchau/stl-rebuild-solidcraft/issues/439)) |
| Transitions between two or more outlines | Loft | `lofted-neck`, `square-vase` | |
| A sheet bent once | Extrude of its side, one outline with arcs | `sheet-tab` | |

What it can't read is named in the reply and marked in the design. Scans, sculpted shapes and assemblies are not what it is for.

**What the STL must be like:**
- **closed.** Small faults are mended: a missing, doubled or flipped triangle. An STL with a large opening is refused, and the message says where it is;
- **in millimetres.** Pick another unit in the form if it isn't. When the size looks like another unit, the reply says so;
- **one part,** or up to 10 separate bodies;
- **at most 500,000 triangles;**
- **exact.** With points rounded to 0.01 mm, more features go missing ([#434](https://github.com/glitchau/stl-rebuild-solidcraft/issues/434)). A part that lies tilted can lose some too ([#433](https://github.com/glitchau/stl-rebuild-solidcraft/issues/433)).

## Known limits

- The first session after you install or update the plugin is slower. SolidCraft makes the plugin's fast code after its first run and uses it from its next start. For a large STL, rebuild a small one first, wait a few seconds and restart SolidCraft.
- A plugin can read at most 16,384 triangles of an open mesh body, so "Rebuild open STL" refuses larger meshes. Use "Rebuild STL file" for those, and leave the mesh in the design: the file may then be in any folder.
- A plugin can read at most 1 MiB of a file it is handed, so "Rebuild STL file" needs the folder field for a larger STL. Pick the folder approved at install there, or one inside it: SolidCraft ends the run for any other, unless the same STL is open in the design already. See "Why it asks for a folder".
- An STL that holds several separate bodies gets a feature tree for each of the 10 largest. How they fit together is not modelled.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT licence](LICENSE-MIT), at your option.
