# STL Rebuild for SolidCraft

A [SolidCraft](https://github.com/tangency-labs/solidcraft) plugin that rebuilds an STL exported from CAD as an editable feature tree: sketches, extrudes, revolves, holes, patterns, fillets and chamfers, with named parameters. The result can be edited as if a person had modelled it. The plugin then checks the rebuild against the STL and reports how far off it is.

It is meant for STLs exported from CAD (clean, exact facets). It is not for scans or freeform shapes.

## What it can rebuild

- **Extruded parts**: plates, brackets and blocks made by extruding along one direction, with pockets, islands, holes (plain, counterbored and countersunk), hole patterns, and rounds and chamfers on the caps.
- **Turned parts**: shafts, pulleys, knobs and bushes made with a revolve, plus holes, keyways and flats cut from the sides.
- **Parts made from several sides**: a main extrusion, then openings, added material and trimmed outlines read from the other directions (cross holes, slots through walls, chamfered edges).

When it can't rebuild a part within the tolerance, it builds what it can, keeps the STL as a hidden reference body, and says where the rebuild is still off.

On the [golden set](golden/README.md), 60 parts designed in SolidCraft, 52 rebuild to within 0.05 mm everywhere and 0.1% on volume. The details, and what doesn't work yet, are in [golden/reports/FINDINGS.md](golden/reports/FINDINGS.md).

## Using it

Install `dist/stl-rebuild-<version>.zip` in SolidCraft 0.57.0. The plugin asks for 3 × 10^11 fuel, so first raise SolidCraft's "Max plugin fuel" setting to 300000000000 (the default, 10^11, refuses the install). It adds:

| Entry | Where | What it does |
|---|---|---|
| Rebuild open STL | Model ribbon, menu | Rebuilds the mesh body that's open or selected (File › Open or File › Insert › Mesh…). |
| Rebuild STL file | STL files group, menu | Rebuilds an STL from a folder you grant read access to. |
| Analyse STL | STL files group, menu | Shows the directions and features it would use, and changes nothing. |
| Build | STL files group | Builds exactly the recipe it is given (for agents). |
| STL Rebuild Help | STL files group, menu | The workflow and the recipe format. |

Each run has a tolerance (0.05 mm by default). The reply lists the features made, the volume difference and the largest deviation in both directions. Agents working through SolidCraft's MCP server should call `stl-rebuild.help` first.

From the command line, `tools/rebuild.py` installs the plugin into a scratch folder and rebuilds STL files with the SolidCraft CLI:

```
python -I tools/rebuild.py part.stl --tolerance 0.05 --out out/runs
```

## Building

You need Rust with the `wasm32-unknown-unknown` target, [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools), Python 3 and a SolidCraft 0.53.0 CLI. By default `build.sh` uses the CLI at `../solidcraft-0.53.0/cli/`; set `SOLIDCRAFT_CLI` to use another.

```
./build.sh            # test, lint, build, check the package, run the plugin's own tests
./build.sh --zip      # also write dist/stl-rebuild-<version>.zip
```

## Layout

| Path | What's there |
|---|---|
| `crates/stlr-core` | The geometry: reading STLs, finding directions, slabs and sections, fitting lines and arcs, snapping to round values, recipes, the deviation check. Plain Rust with no SolidCraft dependency. |
| `crates/stlr-plugin` | The plugin: it turns recipes into SolidCraft features through the plugin's commands interface, and checks the result. |
| `crates/probe-plugin` | A small plugin used to reproduce SolidCraft behaviour for bug reports. |
| `stl-rebuild/` | The plugin's manifest and its test cases. |
| `golden/` | The golden set: the runner, the part definitions and the reports. The frozen original designs are in [stl-rebuild-goldens](https://github.com/glitchau/stl-rebuild-goldens), a submodule at `golden/originals`. |
| `tools/` | Command-line rebuilds, test fixtures, and the probe's runner. |
| `agent/` | The skill and prompt for an agent that reviews rebuilds. |
| `DECISIONS.md` | Every design decision, numbered, with the reason for it. |
| `PLAN.md` | The original plan and progress log. |

Clone with `--recurse-submodules` to get the golden originals too.

## Known limits

- SolidCraft (0.52.0 and 0.53.0) ends a plugin's whole run when a feature it adds fails, even when the plugin would handle the error ([tangency-labs/solidcraft#24815](https://github.com/tangency-labs/solidcraft/issues/24815)). The plugin tries cuts and additions in a copy first, but it can't do that for fillets and chamfers. So it only adds a round or chamfer it has measured with confidence, and complex parts can still fail.
- A plugin can read at most 16,384 triangles of an open mesh body, so Rebuild open STL refuses larger meshes. Use Rebuild STL file for those.
- Not supported yet: tapered (drafted) round walls, corners where three rounds or chamfers meet, and rounds along curved edges.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT licence](LICENSE-MIT), at your option.
