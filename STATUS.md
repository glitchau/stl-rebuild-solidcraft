# STL Rebuild plugin: status and priorities

As of 2026-12-30 (plugin 0.36.0, SolidCraft 0.77.0). Only a release PR updates this file (issue #54); the shared status doc follows it. Related documents:
- the design and plan: [DESIGN.md](DESIGN.md);
- the decisions: [DECISIONS.md](DECISIONS.md) (169–250) and [decisions/](decisions/README.md);
- SolidCraft's limits, and what the plugin does not work around: [docs/solidcraft-notes.md](docs/solidcraft-notes.md).

## Summary

### Release 0.36.0 (30 Dec)

- **Every golden matches:** all 156, from 114 of 115, and the 151 that count pass every gate. 41 are new: 19 everyday parts, and 22 for shapes learned since. Two of them don't pass every gate yet (tier U), and three wait for SolidCraft, because one of their sizes can't be changed.
- **More of a part's sizes have names:** 89.6% of the originals' sizes, from 82.8%. New are corner radii, arcs, slopes, the spacing of holes, bolt circles, and how many copies a pattern has.
- **An STL can lie anywhere:** a part moved or turned is read in its own directions (#433), and one with rounded or slightly noisy points keeps its design more often (#434). It isn't finished: see "As they arrive".
- **New shapes:** springs and helical tracks, gears and ratchets, free curves and ellipses, drafted parts with rounded corners, bent sheets, lofts through several sections, closed grooves, and sweeps whose section isn't round.
- **Threads:** tapered pipe threads, trapezoidal threads, and threads printed loose, with their clearance (#422). A bolt's thread is cut from its tip.
- **Check against the STL,** a new command: it compares a design you finished by hand with its STL again, and takes the notes of closed gaps away (#444).
- **The form fills itself in** with the open STL and the last folder, and asks which unit an STL is in when its sizes look like another unit's.
- **Your STLs:** ten of 14 are complete, as before. second_box is 0.9% off, from 1.1%, and the others fit as before. One got untidier: seven sketch sizes of Extruder Cable Holder MK3 have more than two decimal places, from none.
- **Memory:** about half as much on most of the heaviest parts, and a reading that nears the limit builds what it has read (#423).
- **It needs SolidCraft 0.77.0.**
- **Known:**
  - Turned by 30 degrees, eight goldens with a thread no longer match: the groove starts at another angle than the STL's (#556 part 10). bulkhead-fitting, turned, ends in an error and gives no design (#556 part 9).
  - HYDRO_1 has two sizes that break a feature when changed, and HYDRO_5 has one (#131). More sizes are tried than before.
  - The check of the 3-Way module takes over two minutes (#444).
- **Next:** parts that arrive moved, turned or rounded (#556), and the roadmap, #449.

### Release 0.35.0 (28 Dec)

- **Nothing got worse on the goldens or your STLs:** all 114 goldens that were run match, and all 842 of their sizes pass the flex test. Your 14 STLs give the same shapes: ten complete, four unfinished. All 43 parts the plugin had never met come back complete, as before.
- **Shorter runs:** your 14 STLs take 11% less time together, the goldens 13%. A complete design no longer builds the older routes too (#450), and the search and the faces do less work twice (#451, #452).
- **Threads:** inch, pipe and multi-start threads are named and built (#455, #456). **Known:** the 1/4-20 UNC bolt has the right size, but its groove starts at another angle than the STL's, so 53% of its surface is off, from 45% (#422 part 8).
- **More shapes:** a closed hollow is cut with its real outline (#457) or is a shell without an opening (#458), and a rounded foot on a pipe or a slope is built (#459).
- **An STL that looks like inches, centimetres or metres is said to** (#460).
- **The plugin asks for 512 MiB of memory** (#461), so everyone who has it is asked to approve it once more. The goldens hold 72 MiB at most.
- **On the Workshop** (#419, #445): SolidCraft finds new releases by itself, a SolidCraft older than 0.75.0 says that it is too old, each entry has an icon under one "STL Rebuild" button, the form says how long a run takes, and the bar moves through named stages.
- **Known:** the size test still stops after about a minute on large designs (#430). The bar stands still while the features are recognised, up to half a minute (#445 part 6).
- **Next:** the roadmap, #449.

### Release 0.34.0 (28 Dec)

- **Parts the plugin had never met:** all 43 come back complete, from 40 (#405).
- **A rebuild that runs out of time leads on to a full reading:** `read` finds the design without building it, and `build` makes it. Each is a job with 600 s of its own (#408 to #411). A rebuild that has time enough stays one job. The forms have not been tried by hand in the app.
- **Your STLs:** ten of 14 are complete, as at 0.33.0, and all 14 designs have the same shape as before. The Dyson wall mount's square pocket now has its two named sizes (#406). HYDRO_1, HYDRO_4 and Nut3 were tried at more sizes in the same time; one of HYDRO_1's 26 breaks a feature, as before (#131).
- **Goldens:** all 114 that were run match, and all 838 of their sizes pass the flex test. slotted-disc has its named slot length back (#407). three-way-hub is still on hold for SolidCraft #39425.
- **The plugin's own tester** now agrees with SolidCraft on all 113 goldens compared, reducer-coupler included (#404).
- **The faces are read about 10% faster** on the largest of your STLs (#413).
- **Known:** the size test stops after about a minute, so on large designs not every size is tried.
- **Next:** the three open issues wait for SolidCraft: three-way-hub (#129, SolidCraft #39425), a hole on HYDRO_1 that a changed size loses (#131, SolidCraft #41120), and the last small gaps (#400, SolidCraft #42385).

### Release 0.33.0 (28 Dec)

- **Your STLs:** ten of 14 are complete, from nine. New is the 3-Way module: the three stops in its bayonet groove are read as lugs (#394, #395). 20mm is 0.4% off, from 3.0% (#396, #397). None got worse, and HYDRO_7's windows keep their shape at all 19 sizes tried, from 14 (#389).
- **Goldens:** all 114 that were run match, and all 840 of their sizes pass the flex test. three-way-hub is on hold for SolidCraft #39425: the mesh 0.75.0 exports of it brings out the fault that only strip meshes showed before (#399).
- **STLs from other CAD programs:** all 114 match from meshes of long thin triangles, and all 114 from coarse ones.
- **SolidCraft 0.75.0 is the default** (#399).
- **Milestone T6 is finished** (#9). What the four unfinished STLs still miss is in #400. Most of it is fillets that SolidCraft refuses (#42385).
- **Known:**
  - 3-Way's 5.5% below comes from the check's mesh of the model, which is 0.6 mm coarse on its large rounds. No corner of the STL is more than 0.043 mm off, all 10,707 test points are right, and SolidCraft confirmed every place in doubt.
  - slotted-disc's slot is 15.99 mm long, not 16, so one of its named sizes is lost. The mesh changed, not the plugin (#402).
  - The plugin's own tester is still wrong at reducer-coupler's shoulder (#385).
- **Next:** the tester (#385), the parts the plugin had never met (#235), and the pocket on the Dyson wall mount (#391).

### Release 0.32.0 (27 Dec)

- **Every golden matches, and every size of every golden can change:** 115 of 115 match, and all 852 sizes pass the flex test, from 105 of 115 parts. No sketch dimension has more than two decimal places, from 55.
- **Your STLs:** nine of 14 are complete, from five. New are Dyson V7 wall mount, perno stond, HYDRO_1 and Nut. The other five are usable designs with their gaps marked: 3-Way 0.8% off, from 69%; 18 DP 0.1%; Nut3 0.3%; second_box 1.1%; 20mm 3.0%. None needs the older routes any more.
- **STLs from other CAD programs:** 114 of 115 goldens match from meshes of long thin triangles and all 115 from coarse ones, from 113 and 108. three-way-hub waits for SolidCraft #39425.
- **Parts the plugin had never met:** 40 of 43 come back complete (#235).
- **An unfinished design says more** (#160): how many features are missing, which way and how far each place is off, and where. A complete design is no longer called unfinished (#209).
- **A design comes back in time** (#315): the reading ends before SolidCraft's 600 s are up and the best design so far is built (#349), once (#348) and with less work (#352, #365).
- **SolidCraft 0.73.0 is the default** (#382).
- **Known:**
  - The plugin's own tester sees material at reducer-coupler's shoulder that SolidCraft doesn't have, so its offline score is 1.7% off. The model itself matches within 0.01 mm. The error was hidden until #250 (#385).
  - The size test stops after about a minute, so on large designs not every size is tried.
- **Next:** what the five STLs still miss (#9), and reading and building as two jobs with 600 s each (#383).

### Release 0.31.0 (24 Dec)

- **Every golden matches, and every one as a designer tree:** 115 of 115. The new one, bracket-pair, holds two bodies in one file (tier G, #158). block-setback-corners no longer needs the routes (#161).
- **STLs from other CAD programs:** 113 of 115 goldens match from meshes of long thin triangles, from 98 of 114, and 108 of 115 from coarse ones (#162, #163, #164, #169, #182, #189).
- **Your STLs:** five of 14 are complete: Extruder Cable Holder MK3, HYDRO_4, HYDRO_5 (new, #175), HYDRO_6_1 and HYDRO_7. Five more are designer trees with something missing: 20mm, second_box, HYDRO_1, Nut and Nut3. Three keep the routes, and the 3-Way module's tree is not usable.
- **An unfinished design is kept, and says what is missing** (#160). A usable designer tree is kept even where the routes' solid is nearer the STL (#179). Each place that is off is a gap (#180, #187), says in words what is probably missing (#183), and is marked by a note in the model (#181, #190). The skill and the Assistant prompt say how to finish it (#178, merged with #181; #185).
- **A changed size breaks less:** 105 of 115 parts pass the flex test, from 96 of 114. Lugs, grooves, windows and keyways follow the wall they stand on (#165, #166, #167, #172, #174).
- **SolidCraft 0.70.0 is the default** (#177, #176).
- **Known:**
  - Two goldens that match are still called unfinished: three-way-hub with 14 gaps and net-cup with 2. Each gap is a single small spot where nothing is missing (#160 part 4h).
  - The 3-Way module takes 595 s in the full run and its volume is 72% off (#9 part 17).
  - 18 DP takes 508 s, from 327 s.
- **Next:** the 3-Way module and the other STLs that aren't complete (#9 parts 16 to 18), the last seven tier D parts in the flex test (#131), and finishing a design from its gaps (#160).

### Release 0.30.0 (23 Dec)

- **Every golden matches:** 114 of 114, from 105. All 12 hydroponic parts match, from five. One part, block-setback-corners, still matches only through the routes.
- **Your STLs:** eight of 14 keep a designer tree, from four.
  - Extruder Cable Holder MK3 is within tolerance. HYDRO_4 is 0.3% off and HYDRO_7 0.1%, and no face of either is a gap.
  - HYDRO_6_1 is new. All of the STL's surface is there, but 2.4% of the rebuilt body's surface is extra, up to 2.5 mm from the STL.
  - Four of the eight are not finished: 20mm (new, one tree for each of its two brackets) is 14% and 15% off, HYDRO_1 is 22% off by volume, Nut (new, a prism, a hole and a thread) 72%, and the 3-Way module is mostly gaps.
  - The other six keep the routes. HYDRO_5 is within tolerance that way; the rest are 3% to 32% off, some with thousands of sketch dimensions.
- **SolidCraft checks each feature as it is added** (#116). Where it builds one differently, or refuses it, the plugin goes back and builds the nearer tree (#107, #109).
- **Two designs that fit equally well:** the plugin asks which to build, in the app or in the reply's `choices` (#134, #137, #139, #140).
- **An STL of several bodies** gets a tree for each (#150, #156, #168).
- **New readings:** sloped spokes (#104), lugs inside a swept elbow's socket (#120), a spigot on a bend's end (#136), a round bar between two walls (#138), flats across a turned body (#133), and a knurled grip left out as a gap with the part under it built (#147).
- **STLs from other CAD programs:** a mesh with points only at a wall's ends is read much better (#148). From such meshes 98 of 114 goldens match (#149; not part of this run).
- **The flex test is stricter** (#146): a size that breaks a feature now counts as a failure, where SolidCraft's warning used to be missed. So 96 of 114 parts pass, from 110 on the old count.
- **GitHub builds and tests every pull request** (#124).
- **Next:** rounds, bends and lofts on other programs' meshes (#129), sizes that can change without breaking a feature (#131), and unfinished designs that are kept and say what is missing (#160).

### Release 0.29.0 (22 Dec)

- **SolidCraft 0.69.1 is the default** (#99). It fixes SolidCraft #34571, so second_box is 6.9% off, from 13.8%. The Dyson mount is further off, 3.1% from 1.9%.
- **The plugin chooses its tree by the beam search** (#75), within a budget of counted work (#73), so one STL always gives the same tree.
- **New readings:**
  - lofts between two unlike flat sections (#74); a bent tube or rod as one sweep (#76), its bends fitted between the legs (#78);
  - windows through a turned wall as one cut and a pattern (#92); a bayonet groove that keeps its lip (#93), its two slots on one depth (#94);
  - a hose barb on a hex flange (#95); O-ring grooves round a hollow branch (#97) and round a shank (#96).
- **More named sizes:** turned profiles with slopes and arcs, in the designer tree (#81) and the routes (#87); a tube's wall (#88); one diameter shared by revolves about one axis (#72).
- **The flex test tries sizes past the 12th** within a time allowance, and names any it leaves out (#85).
- **Large parts take less of the plugin's 30 s:** surfaces are fitted in a third less compute (#86), and the STL is read once (#89).
- **Goldens:** 105 of 114 match (96 of 112 at 0.28.0), and none was lost. G2 0.938, G5 79.2%, G9 80 long dimensions, from 90. All 12 tier D parts keep designer trees and five match, from one.
- **Your STLs:** each keeps the same kind of tree as at 0.28.0. HYDRO_7 is new to the board, with a designer tree 1.4% off.
- **Known:** two of the 12 sizes tried on second_box fail the flex test. funnel-spoked's four spokes are still a gap (#9 part 1).
- **Next:** those spokes, then each feature checked in SolidCraft as it is added (#7 part 3).

### Release 0.28.0 (19 Dec)

- **SolidCraft 0.67.1 is the default** (#49). Its #28744 fix takes the five shelled goldens off hold: none is held now.
- **New readings:**
  - a cross hole through one wall of a tube (#61); a turned shaft with flats is a revolve and one cut (#62);
  - a path the turned profile leaves out is a lug or slot over the spans its faces cover (#41); turned trees name their diameters and lengths (#65);
  - a spoke too steep for a taper is an extrude and a Draft (#42); a convex prism read from its walls, its corners turned off at the ends a revolve cut (#50);
  - threads read from the mesh by their helix, matched to ISO sizes, and built as thread features (#46).
- **New vocabulary in a Program:** lofts through planar sections (#58) and sweeps along lines and arcs (#59), with two loft goldens (tier F, #64). The plugin doesn't recognise lofts or sweeps from a mesh yet.
- **Offline only so far:** a beam search over trees (#45). The plugin still assembles greedily.
- **The measure:** the designer/routes choice now also counts area the rebuild adds beyond tolerance (#40). The routes' off shares on the board rose for that reason only: their solids are the same as on 0.67.1 before.
- **Goldens:** 96 of 112 match (93 of 110 at 0.17.6). G2 0.930, G5 72.9% (target met), G9 90 long dimensions, from 179. Tier D keeps 11 designer trees of 12, from 7.
- **Your STLs:** HYDRO_4 now keeps a designer tree at 0.5% off (routes 1.6%), and HYDRO_1 one at 22% (routes 67%). The rest keep the routes with the same solids.
- **Known:** end-cap-drain fails on 0.67: the routes' check sections the rebuilt body on a tilted plane that misses it, and SolidCraft refuses an empty section, which ends the run (the plugin's guard, #48). second_box is 13.8% off, from 7.3% on 0.59.0 (SolidCraft #34571).
- **Next:** lofts and sweeps recognised from the mesh (#9 parts 7c and 8b, in progress); the search used by the plugin (#7 part 2).

### Earlier (to 0.17.6)

- **T1, part 1 is done** (0.13.0, decision 221).
  - **Measured both ways.** The check also tests points standing off each side of the STL's surface, and through its volume, against the solid. The designer tree and the routes are compared on the largest of three shares: the STL's area off, the area whose points the solid gets wrong, and the volume the two don't share. An uncut slot or a missing spoke now counts.
  - **G2 is face-kind agreement.** SolidCraft's face names give the feature that made each face. The golden runner also counts questions (G8).
  - **Four SolidCraft workarounds are removed:** the shell made twice, the parked trials, the 0.05 mm cut push and unconstrained sketches. Five shelled goldens still match, but their flex test fails until a release carries #28744's fix, so they are on hold.
  - **One accommodation kept:** the check's stepped mesh refining (#25864). It only keeps a mesh under SolidCraft's documented triangle cap; without it the check failed parts that match.
  - **The user board** now lists every STL with the kept tree, both-ways numbers, gaps and questions.
- **What the honest measure shows:**
  - No golden changed its match.
  - The net cup's solid cup now scores 11.6% off, not 0%. The designer tree scores 20.4% both ways, so the cup is still kept.
  - On HYDRO_4 the designer tree was incomplete (its sloped spokes and a cone face were gaps, 2% short) in a way the old measure missed; HYDRO_1's is likewise further off. Both now keep the routes' trees, HYDRO_4's being its revolve with patterned lugs.
- **Your directions** (decisions 217–220): no SolidCraft workarounds; the tree need not be the golden's but must read as designed; trial and error (T1–T6); a question only when absolutely needed.
- **T1, part 2** (0.13.1, decision 222): no tier-D run ends on a refused command any more. The end cap's false counterbore is checked against the material first, a section of the rebuild is read only where the plane crosses it, and circular patterns are timeline trials. The sensor lid's refused pattern is a suspected SolidCraft bug, to be reproduced before posting.
- **T2 is done** (0.14.0, decision 223). The plugin can now test whether any point is inside a Program's solid, in its own geometry. Where it can't be exact (round blends, drafts, shell walls on the thickness) it says "unknown". On all 84 matching goldens it agrees with SolidCraft at 99.9% or better (100.000% of 309,500 points), with 7.9% of points left unknown.
- **T3, part 1** (0.15.0, decision 224): any tree can now be measured both ways offline, with no SolidCraft. The designer builds the best four starting bases and keeps the one nearest the STL. Offline, 89 of 108 goldens fit (88 before); rail-frame went from 51% to 4.8% off, ribbed-tray from 69% to 22%. In SolidCraft no match changed, and hinge-leaf now keeps a designer tree.
- **T3, part 2** (0.16.0–0.17.0, decision 225):
  - A clean-up drops features that make the tree worse; the end cap and the reducer now keep designer trees (3.6% and 4.2% off).
  - A turned profile now closes across a corner whose chamfer the flats or a port broke; the sensor lid keeps a designer tree (20.5% off, from no revolve at all).
  - Tier D keeps 6 designer trees, up from 3.
  - The golden, tester and user runs take `--jobs N`: all goldens in about 12.5 minutes with 14 jobs.
- **Sketches use numbers a person types** (0.17.1–0.17.4, decisions 226–230, issue #15): two decimal places in mm.
  - Outlines, levels and hole points are drawn on round numbers, in the designer tree and the routes. What is round is dimensioned first.
  - In the routes' trees, a dimension with no round choice keeps its long value. Rounding those too made three of your STLs fit worse, and you chose the fit.
  - Dimensions with more than 2 places: 179 of 1,305 on the goldens, and 3,688 of 7,934 on your STLs (46%). The new gate G9 counts them, and a golden run names each part that gets worse.
  - A pocket cut on a face is no longer left out (decision 227).
  - The cost: the Dyson mount is 2.6% off, from 1.7%, and 18 DP's designer tree, which isn't the one kept, is further off. Golden arch-rack's share of surface beyond tolerance went from 0.5% to 2.0%. The goldens take about a third longer to run than on 0.17.3.
- **Rings of holes are patterns** (0.17.5–0.17.6, decisions 231–232, issue #16).
  - Equal holes in several rings round one centre are one hole and one circular pattern for each ring, and the rings share one diameter. Before, every hole was a loose sketch point with two dimensions.
  - HYDRO_6_1's 54 loose points are now three holes with patterns of 14, 18 and 22. Its sketch dimensions went from 345 to 237. The strainer golden's went from 110 to 38.
  - Two new goldens (109–110, tier E) cover it. No other golden and no other STL of yours changed.
- **T3, part 3:** the axis finder gathers every axis and direction a part is built about (PR #14).
- **Next:** T3, part 4: branches and ports on their own axis (the tower, the hub, the elbow, HYDRO_1). It is in review (PR #18).

## Milestones

The order of part kinds is yours (decision 174): prismatic, turned, multi-axis, threads. From 9 Dec the work is the trial-and-error rework, in this order.

| Milestone | What | Status |
| --- | --- | --- |
| M0 | Design, decisions; old documents removed | Done 8 Dec |
| M1a | Prismatic core: sharp model, extrusion and hole recognition, tree assembly; `build` takes a Program; tree gates in the golden runner | Done 8 Dec |
| M1b | Shell, taper, partial-circle patterns, named key dimensions, symmetric bases | Done 8 Dec |
| Combined | Designer tree, else the 0.8.0 routes, the nearer solid kept (0.11.0) | Done 8 Dec |
| M2, part 1 | Revolved bases, partial revolves (lugs, slots) with patterns, rings merged by joins (0.12.0) | Done 9 Dec |
| Tier D | Twelve complex hydroponic goldens; SolidCraft 0.59.0; goldens on hold for SolidCraft bugs | Done 9 Dec |
| T1 | Measure both ways; face-kind agreement and the question count; the user board; no SolidCraft workarounds | Done 10 Dec (0.13.0–0.13.1) |
| T2 | The tester: point tests for every feature kind | Done 10 Dec (0.14.0) |
| T3 | Proposals: alternatives, the axis finder (branches, bends), region fits, the face model on other exporters' meshes | Done (0.32.0), but for one golden that waits for SolidCraft #39425 |
| T4 | Search, verification in SolidCraft, clean-up | Done (0.31.0) |
| T5 | Asking you, only when needed | Done (0.31.0): no golden asks a question |
| T6 | Vocabulary: the rest of M2, threads (old M4), lofts and sweeps (old M5) | Done (0.33.0). What second_box, 20mm, Nut3 and 18 DP still miss is in #400 |
| — | Retire the legacy routes, when the search wins on the user board | Your call |

## The gates

The goldens on SolidCraft 0.77.0, 30 Dec, plugin 0.36.0. Three parts are on hold and two (tier U) don't pass every gate yet; both kinds are left out, and none failed to run. G1 counts the routes' slabs, sections and trims, which the combined plugin uses where the designer tree falls short.

| Gate | Target | 0.36.0, all tiers (151 parts) | 0.35.0 (114 parts) |
| --- | --- | --- | --- |
| G1 no slab, section, trim or addition features | None | **All** | All |
| G2 face-kind agreement | 0.85 | **0.919**; 124 parts at 0.85 or more | 0.942; 99 parts |
| G3 at most 1.5× the original's features | Every part | **All** | All |
| G4 geometry | Every part | **All** | All |
| G5 named key dimensions | 70% | **89.6%** | 82.8% |
| G6 sketches fully defined | All | **All** | All |
| G7 flex test | All | **All** | All (842 sizes) |
| G8 questions | None | **0** | 0 |
| G9 sketch dimensions with more than 2 decimal places | None | **0** of 1199 | 0 of 890 |
| Shape match (0.05 mm, 0.1% volume), tier U included | one column | **153 of 153**; the three on hold match too | 114 of 114 |

G2 is lower because the 36 parts of tier H have a mean of 0.866: they hold more shapes that can be made in more than one way.

By tier:

| Tier | Parts | Run | Shape match | Designer tree (G1) | G2 face kinds | G4 | G5 | Features, original → rebuilt | G9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| A, small parts | 1–60 | 60 | 60 | 60 | 0.953 | 60 | 91.6% | 3.6 → 2.9 | 0 of 434 |
| B, blends | 61–80 | 20 | 20 | 20 | 0.981 | 20 | 95.1% | 3.5 → 3.2 | 0 of 75 |
| C, feature types | 81–96 | 16 | 16 | 16 | 0.936 | 16 | 89.7% | 4.2 → 3.3 | 0 of 81 |
| D, hydroponic system, complex parts | 97–108 | 12 | 12 | 12 | 0.758 | 12 | 76.5% | 9.7 → 10.2 | 0 of 261 |
| E, repeated features in several patterns | 109–110 | 2 | 2 | 2 | 0.998 | 2 | 100.0% | 8.0 → 7.5 | 0 of 6 |
| F, lofts and sweeps | 111–114 | 4 | 4 | 4 | 0.949 | 4 | 95.8% | 1.5 → 1.5 | 0 of 19 |
| G, several bodies in one file | 115–115 | 1 | 1 | 1 | 1.000 | 1 | 100.0% | 8.0 → 6.0 | 0 of 16 |
| H, parts it had never met | 116–156 | 36 | 36 | 36 | 0.866 | 36 | 86.1% | 4.7 → 4.1 | 0 of 307 |
| U, parts that don't pass every gate yet | golden/not_yet.json | 2 | 2 | 2 | 0.695 | 2 | 100.0% | 2.0 → 3.5 | 9 of 63 |

**As they arrive** (`golden/run.py --arrives`, new in this release). The same goldens after a change that an STL may meet on its way:

| The STL is | Parts run | Shape match | Pass every gate, plain → changed |
| --- | --- | --- | --- |
| moved by odd numbers | 152 | 152 | 150 → 143 |
| turned 30° about Z | 152 | 137 | 150 → 124 |
| rounded to 0.01 mm | 153 | 114 | 151 → 104 |
| one triangle missing | 153 | 153 | 151 → 151 |

Lost by name: in [REPORT.md](golden/reports/REPORT.md), "As they arrive", and by gate in #556. The plugin's own reading (`golden/copies.py`), over 155 parts, keeps the same design for 138 moved, 121 moved 4 m away, 137 turned, 126 tilted, 101 rounded to 0.01 mm and 80 with 0.01 mm of noise. All 24 STLs damaged on purpose (`golden/faults.py`) are mended or refused with a reason.

**Flex test failures:** none.

**On hold for SolidCraft fixes:** cable-chain-link (SolidCraft #43833), spring and offset-loft (both SolidCraft #43966). Each is rebuilt exactly, but one of its sizes can't be changed. three-way-hub is off hold: SolidCraft #39425 is fixed.

**Offline** (the plugin's own tester, no SolidCraft, `golden/offline_score.py`): 155 goldens scored, mean 0.05% of the surface off, and 150 fit both ways (under 0.1%). At 0.35.0 it was 0.06% and 111 of 114.

**The tester against SolidCraft** (`golden/tester_check.py`): all 559,739 points agree on 155 goldens.

## Your real-world STLs

Rebuilt by 0.36.0 on SolidCraft 0.77.0, 30 Dec. "Off" is measured both ways: the largest of the STL's area beyond tolerance, the area whose test points the solid gets wrong, the volume the two don't share, and (from #40) the area the rebuild adds beyond tolerance. "Long" counts the sketch dimensions with more than 2 decimal places.

- **Complete:** nothing is known to be missing.
- **Unfinished:** a usable designer tree, kept with its gaps marked in the model.
- **Routes:** no usable designer tree, so the older routes' solid is kept.
- **Not usable:** the designer tree isn't good enough to finish, and the routes did no better.

The routes were not run for any of them.

| STL | Result | Off | Features | Gaps | Long | Change since 0.35.0 |
| --- | --- | --- | --- | --- | --- | --- |
| Extruder Cable Holder MK3 | **complete**, within tolerance | 0% | 2 | 0 | 7 of 38 | same |
| HYDRO_4 | **complete**, within tolerance | 0.3% | 13 | 0 | 1 of 38 | same |
| HYDRO_5 | **complete**, within tolerance | 0.1% | 8 | 0 | 0 of 9 | same |
| HYDRO_6_1 | **complete**, within tolerance | 0.3% | 15 | 0 | 0 of 30 | same |
| HYDRO_7 | **complete**, within tolerance | 0.1% | 8 | 0 | 0 of 22 | same |
| Dyson V7 wall mount | **complete**, within tolerance | 0.1% | 13 | 0 | 0 of 36 | same |
| perno stond | **complete**, within tolerance | 0% | 5 | 0 | 0 of 13 | same |
| HYDRO_1 | **complete** | 0.4% | 16 | 0 | 0 of 33 | same |
| Nut | **complete** | 0.4% | 4 | 0 | 0 of 14 | same |
| 3-Way Planting Module | **complete** | 5.5% by the check's coarse mesh, 0% by its test points | 50 | 0 | 2 of 99 | 49 → 50 features |
| 18 DP | unfinished | 0.1% | 36 | 4 | 0 of 144 | 28 → 36 features |
| Nut3 | unfinished | 0.3% | 20 | 16 | 3 of 85 | 20 → 16 gaps |
| 20mm, two brackets | unfinished, a tree for each | 0.4% | 67 | 12 | 0 of 263 | 74 → 67 features, 11 → 12 gaps |
| second_box | unfinished | 0.9% | 58 | 27 | 8 of 112 | 1.1% → 0.9% off, 48 → 58 features, 25 → 27 gaps |

## Upstream SolidCraft issues

- **SolidCraft's bugs are not worked around** (decision 217). Each one found is posted (search first, generic wording), and the goldens it fails go on hold.
- The states of the open ones named below were rechecked on 30 Dec. The comments to post and six new feature requests are in the separate issues doc.

| Issue | What | State | Effect on the plugin |
| --- | --- | --- | --- |
| #22139 | Coplanar joins fail `certified_vertex_gaps` | **Partly fixed** in 0.57.0 (PR #26521); still open | The loose-sketch retry is gone (0.13.0); no golden needed it |
| #24815 | `timeline.add`/`suppress` of a failing feature ended the run | Fixed (in 0.54.0) | Trials through `timeline.add`: the documented way, kept |
| #26188 | Auto Constrain rounds dimensions to 6 decimals | Fixed (PR #26191) | Snapped sketches keep full precision |
| #26189 | A finished run doesn't report its fuel | Fixed (PR #26305) | `tools/rebuild.py` prints the fuel used |
| #26186 | `component.links` refused from a read entry | Fixed (PR #26212) | Not this plugin (the section-library plugin) |
| #25866 | Reply over 1 MiB ends the run | **Partly:** the error names the command and its size; still ends the run | The plugin keeps replies under the limit |
| #25682 | Any command SolidCraft refuses ends the run | **Fixed** (PR #25755), in 0.69.1 | Not used yet: trials still go through `timeline.add` |
| #22706 | `model.mesh` 16,384-triangle cap | Open | `rebuild-mesh` limited to small meshes |
| #25864 | `model.mesh` triangle count jumps ~3× | Open | The stepped refining is kept: it only stays under the documented cap (decision 221) |
| #2963 | Cut leaves a zero-thickness sheet | Open | The 0.05 mm push is gone (0.13.0); no golden needed it |
| #26185 | A panic's message and earlier log lines are lost | **Fixed** (PR #26195), in 0.69.1 | Not used yet: a crash keeps the log lines before it |
| #26187 | `files.read-file` has no offset/length | Claimed, no fix yet | STLs over 1 MiB need the folder field |
| #24816 / PR #25116 | File field with Browse… | PR open (a `file` control) | Needed so `rebuild` can pick an STL from a dialog |
| #28744 | A shell added with `timeline.add` keeps its face pick as a fixed point | **Fixed**, released in 0.67.0 | The five shelled goldens are off hold (0.28.0) |
| #34571 | Fit Curves to Section leaves a filleted solid's corner arcs ~0.000125 mm short of its lines (0.60–0.67.1) | **Fixed** in 0.69.1 | second_box is 6.9% off, from 13.8% |
| #37630 | A corner's setback doesn't follow its corner when a size moves it | **Fixed** in 0.73.0 | block-setback-corners passes the flex test |
| #38864 | A chamfer on a tube's inner rim is lost when side bores meet | **Fixed** in 0.73.0 | tower-segment-ports and three-way-hub pass the flex test |
| #37905 | A chamfer that just touches patterned lugs is refused | **Fixed** by 0.73.0 | None left |
| #38428 | A second closed cavity that shares an edge with the first is refused | **Fixed** by 0.73.0 | None left |
| #39425 | A revolved rod's end rim is refused when its sketch plane is a few 1e-9 rad off | **Fixed** (closed 28 Dec) | None left: three-way-hub is off hold |
| #41120 | A hole on a pattern copy's face is lost when a size change splits that face | Open | One size of HYDRO_1 |
| #41283 | A groove that ends 0.000011 to 0.00002 mm past a rod's seam is refused | Closed 27 Dec | None: directions lose the STL's rounding (#375) |
| #42385 | The three edges at a recess's corner are refused when the radius equals the recess's depth | Open | The corners of second_box's windows stay gaps |
| #42629 | One of two holes from sketch points is silently not made when the sketch's plane leans by a millionth | Open | None on the goldens or your STLs; found on an STL with rounded points (#433, #434) |
| #43666 | A folder picked for one run lets a plugin read a file, but not insert it as a mesh | Open | A small STL has to be opened first, or its folder approved at install |
| #43692 | Auto Constrain leaves out a tangent, and a corner drifts 0.0002 mm on a change | Open | None on the goldens |
| #43833 | Auto Constrain leaves out the tangent where a line meets an arc on the sketch's origin | Open | cable-chain-link is on hold |
| #43966 | Auto Constrain adds a second size to a circle held by a distance along the X axis | Open | spring and offset-loft are on hold |
