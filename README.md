# STL Rebuild for SolidCraft

A [SolidCraft](https://github.com/tangency-labs/solidcraft) plugin that turns an STL exported from CAD into the feature tree a person would have drawn to design the part:
- a base extrude or revolve;
- the bosses, ribs, pockets, slots, cuts and holes that shape it;
- its patterns, mirror, shell and draft;
- the fillets and chamfers that finish it.

Sketches sit on sensible planes and faces, and the sizes a designer would change are named parameters. The plugin then checks the rebuild against the STL. Regions it can't recognise as designer features are left out and reported, never filled with slices.

It is meant for single parts exported from CAD (clean, exact facets), not for scans or assemblies.

**State (2026-12-08):** the plugin is being redesigned around this goal. The design is [DESIGN.md](DESIGN.md), and progress is in [STATUS.md](STATUS.md). Until milestone M1a lands, the code still builds parts the retired way:
- runs of slab extrudes along one direction;
- outline trims and side additions from the other sides;
- stacked section extrudes for parts it can't read.

## Using it

Install `dist/stl-rebuild-<version>.zip` in SolidCraft 0.57.0. The plugin asks for 3 × 10^11 fuel, more than SolidCraft's default "Max plugin fuel" (10^11), so the install asks you to allow it. It adds:

| Entry | Where | What it does |
|---|---|---|
| Rebuild open STL | Model ribbon, menu | Rebuilds the mesh body that's open or selected (File › Open, or File › Insert › Mesh…). |
| Rebuild STL file | STL files group, menu | Rebuilds an STL from a folder you grant read access to. |
| Analyse STL | STL files group, menu | Shows how it would build the part. Changes nothing. |
| Build | STL files group | Builds what it is given (for agents). |
| STL Rebuild Help | STL files group, menu | The workflow, for people and agents. |

Each run has a tolerance, 0.05 mm by default. The reply lists the features made, the volume difference and the largest deviation in both directions. Agents working through SolidCraft's MCP server should call `stl-rebuild.help` first.

From the command line, `tools/rebuild.py` installs the plugin into a scratch folder and rebuilds STL files with the SolidCraft CLI:

```
python -I tools/rebuild.py part.stl --tolerance 0.05 --out out/runs
```

## Building

You need:
- Rust, with the `wasm32-unknown-unknown` target;
- [`wasm-tools`](https://github.com/bytecodealliance/wasm-tools);
- Python 3;
- a SolidCraft 0.57.0 CLI.

By default, `build.sh` uses the CLI at `../solidcraft-0.57.0/cli/`. Set `SOLIDCRAFT_CLI` to use another.

```
./build.sh            # test, lint, build, check the package, run the plugin's own tests
./build.sh --zip      # also write dist/stl-rebuild-<version>.zip
```

## Layout

| Path | What's there |
|---|---|
| `DESIGN.md` | The design, its rules and its milestones. Read it first. |
| `DECISIONS.md` | Design decisions 169–250, with the reason. Decisions 1–168 belong to the retired design: see the git tag `legacy-slice-design`. |
| `decisions/` | Every later design decision, one file each, named by the issue and part that made it. |
| `STATUS.md` | Where the work stands. |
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

## Known limits

- A command SolidCraft refuses ends the plugin's whole run ([tangency-labs/solidcraft#25682](https://github.com/tangency-labs/solidcraft/issues/25682)), so every feature that can fail is first tried safely.
- A plugin can read at most 16,384 triangles of an open mesh body, so "Rebuild open STL" refuses larger meshes. Use "Rebuild STL file" for those.

## Licence

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or [MIT licence](LICENSE-MIT), at your option.
