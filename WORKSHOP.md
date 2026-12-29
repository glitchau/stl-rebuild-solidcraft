# STL Rebuild

Turns an STL exported from CAD into the feature tree a person would have drawn to design the part: a base extrude or revolve, then its bosses, pockets, cuts, holes, patterns, fillets and chamfers. The sizes a designer would change are named parameters.

It is made for single parts exported from CAD, with clean, exact facets. It is not for 3D scans, sculpted models or assemblies.

- **It checks its own work.** Every rebuild is compared with the STL in both directions, and the reply gives the largest deviation.
- **It says what is missing.** A region it can't recognise is left out, never filled with slices. The model is still usable, and a note in the design marks each place to finish.
- **It works on STLs from other CAD programs**, not only SolidCraft's own.

## How well it works

Measured with version 0.36.0 on SolidCraft 0.77.0:

- 156 test parts with a known original all match it, each as an editable feature tree. In three of them one size can't be changed yet, because of SolidCraft bugs.
- 43 parts that were not used to develop it all come back complete.
- Of 14 STLs from real projects, ten come back complete. Four are unfinished: most of the part, with the missing features marked.

The full results are in [STATUS.md](https://github.com/glitchau/stl-rebuild-solidcraft/blob/master/STATUS.md).

## Using it

1. Open the STL in SolidCraft and choose **STL Rebuild > Rebuild open STL** on the Model ribbon. For a mesh of more than 16,384 triangles, use **Rebuild STL file** instead and choose its folder.
2. Wait. A simple part takes seconds. A complex one takes several minutes.
3. Read the reply. If the design is unfinished, follow the notes on the "Missing features" plane. Then run **Check against the STL**: it takes away the notes of what you finished.

If a rebuild runs out of SolidCraft's ten minutes, **Read STL only** opens by itself. It finds the design first, and **Build** then makes it.

## What it asks for

- **Read a folder you choose:** only for Rebuild STL file, Read STL only and Analyse STL. It never writes files.
- **The clock:** to finish with a design before SolidCraft's time limit.
- **Commands:** to insert the mesh, build the features and measure the result.
- **More plugin fuel than SolidCraft's default:** recognising a part takes a lot of computing, so the install asks you to allow it.
- **More plugin memory than SolidCraft's default:** 512 MiB instead of 128, for parts with much curved surface.

No network access.

## Help

[Report a problem](https://github.com/glitchau/stl-rebuild-solidcraft/issues). Say which entry you ran and what the reply said. Attach the STL only if you may share it.

Licensed under [Apache 2.0](https://github.com/glitchau/stl-rebuild-solidcraft/blob/master/LICENSE-APACHE) or [MIT](https://github.com/glitchau/stl-rebuild-solidcraft/blob/master/LICENSE-MIT), at your option.
