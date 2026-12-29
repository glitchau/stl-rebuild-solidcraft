# The golden set

Parts designed in SolidCraft, exported as STL, rebuilt by the plugin, and compared with the originals. Tiers A–C (parts 1–96) are small parts, one or a few features each; tier D (97–108) are larger hydroponic parts that combine many features, as real parts do; tier E (109–110) are small parts whose equal holes make several patterns; tier F (111–114) are small parts with a loft between two sections or a round section swept along legs and bends; tier G (115) is a file of two separate bodies; tier H (from 116) are everyday parts that the plugin had never met when they were first rebuilt. Of those, the ones that don't pass every gate yet are tier U, listed in `not_yet.json`. Each original's feature tree is known, so a rebuild is judged on its tree as well as its shape: the gates G1–G9 in [DESIGN.md §7](../DESIGN.md#7-measuring-success).

[reports/REPORT.md](reports/REPORT.md) and `reports/results.json` hold the numbers of the last release's run on `master` (only a release PR commits them; CONTRIBUTING.md, "Releases"): the gates for the whole set and for each tier, each part's result, and the parts on hold. A part is judged on whether its tree reads as designed, not on whether it is the original's own tree (decision 218).

The retired slice-based design's numbers on tiers A–C stay as the baseline to beat (decision 182):
- 82 of 96 match the original's shape;
- only 36 of 96 trees have the original's mix of feature kinds;
- the mean tree similarity is 0.675.

## Layout

| Path | What's there |
|---|---|
| `originals/` | The frozen parts: a submodule of [stl-rebuild-goldens](https://github.com/glitchau/stl-rebuild-goldens). Each part's `original.sc`, the script it was built from, its design dimensions and its measurement, listed with a SHA-256 in `manifest.json`. These never change. |
| `definitions/` | The parts' definitions as SolidCraft command scripts: `parts.py` (parts 1–14) and `batch2.py` to `batch14.py`. `batch6.py` is tier B (blends, 61–80), `batch7.py` tier C (feature types, 81–96) and `batch8.py` tier D (a hydroponic system in the style of the user's HYDRO parts, 97–108: more complex parts of 6–16 features, decision 215). `batch9.py` is tier E (repeated features in several patterns, 109–110, issue #16), `batch10.py` tier F's lofts (111–112, issue #9) and `batch11.py` its sweeps (113–114). `batch12.py` is tier G (several bodies in one file, 115, issue #128). `batch13.py` is tier H (parts it had never met, 116–134, issue #446), and so is `batch14.py` (135–156: a part or more for each kind of shape added in issues #422, #425, #426 and #435 to #441). Only used to add new parts. |
| `reports/` | `REPORT.md` and `results.json`, which the runner rewrites. Commit them only in a release PR. |
| `run.py` | Runs the parts through the plugin and compares each rebuild with its original. |
| `arrivals.py` | What may have happened to an STL on its way, for `run.py --arrives`. |
| `freeze.py` | Adds newly defined parts to the frozen set. |
| `check_parts.py` | Builds definitions and checks that each makes one closed body, before freezing. |
| `out/<part>/` | Each run's files and the part's latest `result.json` (not committed). |

## Running

```
git submodule update --init          # once, for golden/originals
./build.sh --zip                     # the runner installs dist/stl-rebuild-<version>.zip
cargo build --release -p stlr-core --example compare
python -I golden/run.py                          # every part
python -I golden/run.py cross-drilled wedge      # some parts
python -I golden/run.py --failing                # the parts that didn't match last time
python -I golden/run.py --batch 10 --index 2     # the third portion of 10
python -I golden/run.py --held                   # the parts on hold for SolidCraft fixes
python -I golden/run.py --jobs 6                 # six parts at a time
python -I golden/run.py --style strips --jobs 6  # every part, meshed as most CAD programs do
python -I golden/run.py --arrives rounded --jobs 6  # every part, its STL changed on its way
python -I golden/tester_check.py --jobs 6        # the tester against SolidCraft (T2)
python -I golden/build_twice.py                  # six parts built twice in one design
python -I golden/offline_score.py [--user]       # the designer's trees scored offline (T3)
python -I golden/faces_check.py --jobs 6         # the faces found, on three meshes of each part
```

`--jobs N` runs N parts side by side, each in its own folder and SolidCraft process (`tools/user_runs.py` takes it too). The results are the same, but each part's time is noisier, so use one job when the timings matter.

**Mesh styles.** `run.py` rebuilds each part from SolidCraft's own export, whose triangles are kept from being thin. Most other CAD programs write long thin ones, with points only at a wall's ends. `faces_check.py` reads each part from both kinds, and from a coarse one, and compares the faces found with the original's. `run.py --style strips` (or `coarse`) rebuilds whole parts from the other meshes, and lists those that match only on SolidCraft's own. Its results and report go to `out/<style>/`, so `reports/` stays about SolidCraft's own export.

**As they arrive.** The goldens lie at the origin, square to the axes, with exact points. An STL from outside may not. `run.py --arrives KIND` changes each STL before the rebuild (`arrivals.py`) and judges the result by the same gates:

| KIND | The STL is |
|---|---|
| `moved`, `away` | moved by odd numbers, or 4 m away |
| `turned`, `tilted` | turned 30° about Z, or tilted by odd angles |
| `rounded` | written with two decimals (0.01 mm) |
| `missing` | without one of its triangles |

A moved or turned part is compared with its original in the same place. G2 isn't measured there, and parts of several bodies are left out. The results go to `out/<KIND>/`. The next plain run, or `--report`, adds the section "As they arrive" to the report: one line for each kind, with the parts that pass every gate as they are and not as they arrive. Results of another build of the plugin don't count. `copies.py` compares designs from changed STLs without SolidCraft, which is faster, and `faults.py` tries more kinds of damage on a few parts.

Each run takes its own copy of the plugin's zip, so you can rebuild the plugin while one is going. A run that starts after the rebuild uses the new zip. Each part's result is kept separately, and the report is put together from the latest result for every part.

For each part, the runner:

1. checks `original.sc` against the manifest's SHA-256 and copies it to `out/<part>/`. Originals are never rebuilt.
2. exports it as an STL at SolidCraft's standard quality, as a user would.
3. rebuilds that STL with the plugin's file route at a 0.05 mm tolerance.
4. compares the rebuild with the original on fine exports (0.01 mm chord), using `crates/stlr-core/examples/compare.rs`, separately from the plugin's own check.

A part's **shape matches** when it is within 0.05 mm everywhere and its volume is within 0.1%. A part of several bodies (tier G) matches when each body does: each rebuilt body is compared with the original nearest it. The tester check and the offline score leave it out, as they read an STL as one part. A shape match alone is not success: a stack of slab extrudes can pass it.

The runner already reports how close the tree is to the original's (`tree_similarity`, the Jaccard index of feature-kind counts) and whether the slab fallback was used. M1a adds the rest of the gates and makes them the report's headline.

**Long dimensions** (G9) are the sketch dimensions with more than 2 decimal places in mm, which a person would not type. The report counts them for the set, for each tier and for each part, and lists them by feature. When a part has more than in the last commit's `results.json`, the run ends by naming the part. `python -I tools/long_dims.py DESIGN.sc` lists them for any saved design.

## Parts on hold

The plugin never works around a SolidCraft bug (decision 217). A part that fails because of one is listed in `holds.json` with the SolidCraft issue, the date and why. A held part is left out of the gates and of a default run, and the report lists it under "On hold".

When a SolidCraft release comes out:
1. run the held parts with `--held`;
2. take out the entry of each part that now passes.

## Parts that don't pass yet

A part whose rebuild is off, or misses a gate, for a reason that is the plugin's own is listed in `not_yet.json` with the issue that will mend it: tier U. It runs with the others and has its own lines in the report, but the gates leave it out. The run says when one passes every gate. Then take out its entry, in the pull request that mends it, and it is in tier H. A golden that passes a gate never goes back to tier U: that is a regression.

## Adding parts

1. Define the part in a file under `definitions/`, with its design dimensions and the features it is made from.
2. `python -I golden/check_parts.py <name>` builds it and checks it. A part of several bodies says so with `bodies=`.
3. `python -I golden/freeze.py <name>` saves it into `originals/` as the next number.
4. Commit and push in `golden/originals`, then commit the submodule's new commit here.

Frozen parts never change, because a result is only comparable while its part stays the same. To correct a part, define it again under a new name, and freeze that.
