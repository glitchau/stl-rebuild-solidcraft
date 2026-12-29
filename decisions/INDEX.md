# Decisions by subject

Made by `python -I tools/decision_index.py --write` at each release: don't edit it. Without `--write` it prints the list with the
newest decisions too, and with words only those whose title has them. Each decision stands once, under the subject its title names first.

## The plan, and the older routes

- [169](../DECISIONS.md): The slice-based design is retired. The plugin's job is now the feature tree a person would have drawn, recognised from the STL's faces.
- [170](../DECISIONS.md): Gaps are reported, never filled.
- [171](../DECISIONS.md): The plugin proposes, an AI refines.
- [173](../DECISIONS.md): The legacy routes stay as an opt-in, off by default.
- [182](../DECISIONS.md): The retired design's measurements stay as the baseline; its narrative goes.
- [183](../DECISIONS.md): The unfinished coordinate lattice is stashed, not committed.
- [184](../DECISIONS.md): Milestones M0 to M5
- [193](../DECISIONS.md): Tests of the old routes are kept, marked legacy.
- [208](../DECISIONS.md): Both pipelines run, and the better solid is kept (the user's direction).
- [213](../DECISIONS.md): Known, for later:
- [219](../DECISIONS.md): The tree is found by trial and error, as analysis by synthesis.
- [224](../DECISIONS.md): T3, part 1: the designer's trees are measured offline both ways, and the best few starting bases are built and the nearest kept (plugin 0.15.0).
- [228](../DECISIONS.md): The routes' sketches are typed too (issue #15; plugin 0.17.3).
- [9-p4c.2](9-p4c.2.md): The turned routes' profile names its sizes as the designer tree's revolve does.
- [13-p2.1](13-p2.1.md): The choice between the designer tree and the routes counts the rebuild's own area beyond tolerance.
- [128-p2.1](128-p2.1.md): An STL of several separate bodies gets a designer tree for each of the 10 largest, in one design, and the routes don't run.
- [160-p1.1](160-p1.1.md): A usable designer tree is kept with its gaps, however near the routes would come.
- [160-p1.3](160-p1.3.md): A solid of the older routes says what it is, and where it is off.
- [423-p6.1](423-p6.1.md): A design of the older routes also says that the reading was cut short.
- [445-p4.1](445-p4.1.md): The bar slows down through the reading, and never goes back.
- [518-p1.1](518-p1.1.md): The STL goes into the design before it is read, not after.

## SolidCraft: versions, limits and faults

- [191](../DECISIONS.md): SolidCraft 0.58.1
- [207](../DECISIONS.md): The plugin asks for SolidCraft's most fuel, 1e13, and the designer face model may use 5 billion residuals.
- [214](../DECISIONS.md): SolidCraft 0.59.0
- [217](../DECISIONS.md): SolidCraft's bugs are fixed in SolidCraft, never worked around in the plugin. A golden that a SolidCraft bug fails is on hold until a release fixes it.
- [48-p1.1](48-p1.1.md): SolidCraft 0.67.0 is the default CLI, and the five shelled goldens come off hold.
- [48-p1.2](48-p1.2.md): SolidCraft 0.67.1 is the default CLI.
- [98-p1.1](98-p1.1.md): SolidCraft 0.69.1 is the default CLI.
- [155-p1.1](155-p1.1.md): SolidCraft 0.70.0 is the version the tools use.
- [208-p1.1](208-p1.1.md): SolidCraft 0.71.0 is the version the tools use.
- [362-p1.1](362-p1.1.md): SolidCraft 0.73.0 is the version the tools use.
- [383-p2.1](383-p2.1.md): A kept reading holds each body's chosen tree and what it was chosen from, not the next-nearest trees.
- [393-p1.1](393-p1.1.md): SolidCraft 0.75.0 is the version the tools use.
- [521-p1.1](521-p1.1.md): A ball end follows its pin's diameter, and a side beside an arc says how it meets it.
- [521-p2.1](521-p2.1.md): The build, the runners and GitHub's build use SolidCraft 0.76.0, and the plugin asks for it.
- [557-p1.1](557-p1.1.md): The build, the runners and GitHub's build use SolidCraft 0.77.0, and the plugin asks for it.

## Threads, knurls and helices

- [174](../DECISIONS.md): All four kinds of part, in this order: prismatic, turned, multi-axis, threaded.
- [177](../DECISIONS.md): The feature vocabulary includes draft and tapered extrudes, shell, loft and sweep, and threads
- [178](../DECISIONS.md): Threads are modelled.
- [7-p3a.1](7-p3a.1.md): When SolidCraft refuses a feature, the tree is chosen again without the candidates it was built from.
- [9-p5.1](9-p5.1.md): Threads are read from the mesh by their helix and matched to ISO metric sizes (no output change; the trees don't use them yet).
- [9-p5b.1](9-p5b.1.md): A thread is a feature on the plain shaft or hole it is cut into.
- [9-p5e.1](9-p5e.1.md): A thread names its cylinder's size: a diameter that is a thread's own is no parameter.
- [9-p12.1](9-p12.1.md): A knurl is left out: the part is plain there, at the diameter its teeth stand on, and the knurl is a gap.
- [9-p20.1](9-p20.1.md): A thread whose grooves are wider than its size's is cut as it was read.
- [9-p20.10](9-p20.10.md): A knurl is one gap, and it says what it is.
- [9-p20.13](9-p20.13.md): A knurl whose grooves can be read is cut, as one feature at the end of the tree.
- [131-p4d.1](131-p4d.1.md): two on a body's feet are as far apart as the feet
- [160-p4l.1](160-p4l.1.md): A knurl's gap has a place on the model, so it gets its note.
- [235-p4.1](235-p4.1.md): A thread runs on to the face it is cut down to.
- [422-p1.1](422-p1.1.md): A thread names its series, and its grooves side by side are counted.
- [422-p2.1](422-p2.1.md): Inch and pipe threads are read as their standard sizes.
- [422-p3.2](422-p3.2.md): Tapered pipe threads are read with their taper taken out.
- [422-p3.3](422-p3.3.md): A tapered thread's length is the size's own, or a round one.
- [422-p5.1](422-p5.1.md): Trapezoidal threads are read by their flanks of 15 degrees.
- [422-p6.1](422-p6.1.md): A thread printed loose is its size with a clearance.
- [422-p8.1](422-p8.1.md): A thread that stops short of a bolt's head is cut from the bolt's tip.
- [422-p8.2](422-p8.2.md): A threaded shaft keeps its chamfered end.
- [440-p2.1](440-p2.1.md): What is wound round an axis into a round part is one Coil cut, made last.
- [440-p2.2](440-p2.2.md): Points are not settled where that loses a helix.
- [440-p3.1](440-p3.1.md): A part that is one wound wire is one Coil.

## Lofts and sweeps

- [6-p8.1](6-p8.1.md): A path the turned profile leaves out is a lug or a slot over each span its faces cover.
- [9-p7a.1](9-p7a.1.md): #9, part 7a: a loft is a Program feature through planar sections, and the tester rules its walls between them.
- [9-p7a.2](9-p7a.2.md): #9, part 7a: the builder makes a loft outright, as it makes a revolve.
- [9-p7b.1](9-p7b.1.md): #9, part 7b: two loft goldens make a tier of their own, F (111–112).
- [9-p7c.1](9-p7c.1.md): A loft is proposed for a ring of side faces between two flat section loops, when no extrude, tapered extrude or revolve makes the ring.
- [9-p8a.1](9-p8a.1.md): A sweep is a profile carried along a smooth path of lines and arcs in one plane, kept square to the path.
- [9-p8b1.1](9-p8b1.1.md): #9, part 8b: two sweep goldens join tier F (113–114).
- [9-p8b2.1](9-p8b2.1.md): #9, part 8b: a round section carried along straight legs and bends is read as one sweep.
- [9-p8c.1](9-p8c.1.md): A swept tube with a thin wall names its wall, and its bore follows from it.
- [9-p17.14](9-p17.14.md): A radius that one tube-to-tube round has is tried on every other broken round of the part.
- [129-p8b.1](129-p8b.1.md): A sweep can start from two legs whose lines meet, where the face model reads no bend whole.
- [129-p8c.1](129-p8c.1.md): A cylinder across a loft counts as a hole or a round only where it turns 30° or more.
- [235-p2.1](235-p2.1.md): A loft with a straight collar is read as the two.
- [235-p14.1](235-p14.1.md): A swept rod that stands on a flat face joins it, as an arm.
- [420-p1.1](420-p1.1.md): The tools run the plugin on SolidCraft's fast code, from a cache of their own.
- [439-p1.1](439-p1.1.md): A round-bottomed groove is one cut along its path.
- [439-p3.1](439-p3.1.md): A rod bent in several planes is one Sweep along one path.
- [439-p3.2](439-p3.2.md): A bend ends where the leg or the bend after it touches it.
- [439-p6.1](439-p6.1.md): A swept rod's legs and bends have named sizes.
- [440-p4.1](440-p4.1.md): Twisted teeth are their outline with a twist.
- [441-p2.1](441-p2.1.md): A loft names the height of each section, and how far its far end is to the side.
- [441-p3.1](441-p3.1.md): A hollow loft is the loft and a Shell.
- [441-p4.1](441-p4.1.md): A loft through more than two sections is found from its wall.

## Letters and free curves

- [9-p16c.1](9-p16c.1.md): Lettering is cut along the floor's own edge, in the fewest lines and arcs that stay on it.
- [9-p16c.2](9-p16c.2.md): All the letters on a flat are one cut, the tree's last, and the search doesn't weigh them.
- [9-p17.12](9-p17.12.md): The check never measures a spline face from the wall beside it.
- [9-p22.10](9-p22.10.md): Two arcs that nearly touch meet halfway between their circles, and each is drawn through its own ends.
- [9-p22.12](9-p22.12.md): The top of an island in a letter is explained by the cut that leaves it standing.
- [9-p22.14](9-p22.14.md): Lettering is one group: an outline that keeps its shape, placed by two dimensions.
- [435-p4.1](435-p4.1.md): An outline that follows an ellipse is drawn as one, with its length and width as sizes.
- [435-p5.1](435-p5.1.md): More than four arcs that run smoothly on into each other are one free curve, drawn as a spline.

## Shells and hollows

- [197](../DECISIONS.md): A shell is read from walls that pair up at one thickness, and wins when it explains as much.
- [203](../DECISIONS.md): A shell's inside never touches its outside.
- [206](../DECISIONS.md): A shell is tried on the timeline, then made with `solid.shell`.
- [234](../DECISIONS.md): T3, part 4b: a shelled tube with branches is also read the way the original was made: a solid revolve, the branches, then a shell open at every end (plugin 0.19.0).
- [7-p3d.1](7-p3d.1.md): The tester places a shell's inner corners and slanted openings as SolidCraft builds them.
- [9-p2e.1](9-p2e.1.md): A solid branch's square grooves are cut after the shell, each as a revolve about the branch's axis.
- [9-p17.3](9-p17.3.md): A hollow base claims every face it makes, and equal holes are weighed as the one feature they become.
- [9-p20.6](9-p20.6.md): The hollow under a tower's roof is one hip, its corners left as gaps.
- [9-p20.8](9-p20.8.md): Ribs up a hollow's corners make its section a cross.
- [9-p21.17](9-p21.17.md): A hollow round on an outer edge hides nothing from the offline tester, nor an outer round on a hollow edge.
- [9-p21.21](9-p21.21.md): A round SolidCraft refuses as a whole is made in the sets a designer would pick, not edge by edge.
- [128-p1.1](128-p1.1.md): The replies say how many separate bodies an STL holds, and a closed surface facing inwards inside another is that body's hollow.
- [160-p4j.1](160-p4j.1.md): A proposed shell keeps only its own bore from being cut again.
- [235-p20.1](235-p20.1.md): Feet on a body's underside don't keep it from being a shell.
- [425-p2.1](425-p2.1.md): A closed hollow is a Shell with no opening.
- [582-p1.1](582-p1.1.md): What stands on a part with a closed hollow may be larger than a foot.

## Fillets, chamfers and other blends

- [176](../DECISIONS.md): Edge rounds and chamfers are features; sketches stay sharp.
- [188](../DECISIONS.md): Blends of one kind and size are one feature,
- [205](../DECISIONS.md): Blends that make whole tangent chains are picked one edge a chain, the chain followed.
- [210](../DECISIONS.md): A revolve explains only the faces on its sharp profile, and keeps drawn any corner whose round or chamfer is a face of the shape.
- [9-p1.1](9-p1.1.md): A narrow flat between two slopes is no chamfer where the part is built square to it.
- [9-p1.5](9-p1.5.md): A slope or round a revolve's profile already draws is not made again as a chamfer or fillet.
- [9-p1.6](9-p1.6.md): A turned base's rim is chamfered or rounded before later cuts split it.
- [9-p3d.2](9-p3d.2.md): A flat's cut goes a quarter of the body's radius past it, and the body's rim is chamfered before the flats.
- [9-p5f.3](9-p5f.3.md): A boss's rim is chamfered or rounded straight after the boss, when later cuts split it.
- [9-p13.1](9-p13.1.md): A setback corner belongs to its fillet: the tree's fillet is set back at the corner's vertex, by one named distance.
- [9-p15.2](9-p15.2.md): A blend of the base's own edges comes before the pieces built onto it.
- [9-p16d.1](9-p16d.1.md): A step rounded over its whole height is filled by a boss with the round in its outline.
- [9-p16e.1](9-p16e.1.md): A flat between round tops is a boss from the rounds' middle up to their crests.
- [9-p16f.1](9-p16f.1.md): A body that a blend hides from the tester is judged on the tree without its blends.
- [9-p16k.1](9-p16k.1.md): A fillet or chamfer that is refused is tried on the edges that meet, before edge by edge.
- [9-p17.6](9-p17.6.md): A round along the curve where two walls cross is found by its rolling ball.
- [9-p17.13](9-p17.13.md): A chamfer that runs on round a pocket's corners is a chamfer, however little of the wall it leaves.
- [9-p17.16](9-p17.16.md): A rim's chamfer that has its own feature is not turned into the cavity too.
- [9-p17.19](9-p17.19.md): A chamfer nearly as wide as its edge is long is a chamfer when it cuts the whole edge.
- [9-p17.24](9-p17.24.md): A rim's chamfer that lugs stand flush with is made before them, and once.
- [9-p19.13](9-p19.13.md): A block is also proposed where a wider body explains its top, and fillets a hair apart in size are one.
- [9-p20.3](9-p20.3.md): A tapered block's edges are chamfered before channels are cut down its sides.
- [9-p20.9](9-p20.9.md): A room's corners are rounded before the doorways beside them.
- [9-p20.11](9-p20.11.md): A corner rounded by a rolling ball is not set back, however sharp it is.
- [9-p20.12](9-p20.12.md): A roof whose tip is rounded off is drawn up to its point, and its height follows from its sizes.
- [9-p21.4](9-p21.4.md): A thin plate that runs into its neighbours by rounds is one web.
- [9-p21.8](9-p21.8.md): A chamfer that looks too wide stays a chamfer when the same rim has one like it.
- [9-p21.9](9-p21.9.md): A round as deep as its step is a fillet.
- [9-p21.11](9-p21.11.md): Whether an edge runs along a round is judged by the round's radius.
- [9-p21.12](9-p21.12.md): Rounds that make an S are made in two fillets.
- [9-p21.14](9-p21.14.md): A blend on an edge the body doesn't have hides nothing from the offline tester.
- [9-p21.22](9-p21.22.md): Where two picked edges meet, the third edge of the corner is rounded too if the STL is off it by a round.
- [9-p21.23](9-p21.23.md): A round that a fillet can make is not filled by a boss as well.
- [9-p22.3](9-p22.3.md): A small face between three blends is the corner they leave.
- [9-p22.7](9-p22.7.md): A round in the corner of a wall is made before the wall's top is rounded, and the top's cuts stop where it starts.
- [9-p22.13](9-p22.13.md): The edges of a slope up to a post are rounded by turned cuts.
- [9-p23.1](9-p23.1.md): A face that a rolling ball makes is part of the fillet it goes on from, whatever surface it was read as.
- [9-p23.2](9-p23.2.md): An outline's places are rounded from one of its sides, where rounding each by itself makes them contradict each other.
- [129-p8.1](129-p8.1.md): An edge along a round is judged by its length, not by how many points it has.
- [129-p8.2](129-p8.2.md): A cone between two flat faces is a chamfer only where its width stays the same.
- [129-p18.1](129-p18.1.md): Every curved piece in a setback corner's box is its patch, whatever the mesh makes of it.
- [131-p4l.2](131-p4l.2.md): The cut that rounds a plate's end goes with the plate's thickness.
- [235-p8.1](235-p8.1.md): A round rim that slits cut in pieces is chamfered before the slits.
- [235-p8.2](235-p8.2.md): A plate's corners are rounded before a boss goes on it.
- [235-p8.3](235-p8.3.md): A body that lies wholly in the others is left out.
- [235-p19.1](235-p19.1.md): A round between two flat sides that would meet more than four radii from its axis is a round end.
- [428-p1.1](428-p1.1.md): The reply says what each round and chamfer cost.
- [428-p2.1](428-p2.1.md): A large round is made set by set first, and a set SolidCraft refuses goes on in halves.
- [429-p1.1](429-p1.1.md): A round is made before the next feature that cuts it or stands on it, and otherwise as late as it can share a feature.
- [431-p2.1](431-p2.1.md): A region of SolidCraft's comparison counts where it is further off than the tolerance and the depth of the STL's facet there.
- [435-p6.2](435-p6.2.md): The pieces of a curved profile are the shape's own, not rounds, and the features are read again with them.
- [436-p1.1](436-p1.1.md): The rounded corners of a drafted box are pieces of cones along the pull, found from its walls.
- [436-p2.1](436-p2.1.md): A rounded rectangle has a length, a width and one corner radius.
- [436-p7.1](436-p7.1.md): A rounded STL's drafted faces go back to typed angles and places.
- [436-p7.2](436-p7.2.md): A point where a flat face runs smoothly into a round is on the one whose side of their shared line it lies on.
- [436-p8.1](436-p8.1.md): A limit that designers draw at gets a margin.
- [439-p4.1](439-p4.1.md): A section that isn't a round is read off a leg next to a bend, and carried along.
- [439-p4.2](439-p4.2.md): A plain bar bent in one plane stays an outline with fillets.
- [442-p7.2](442-p7.2.md): Rings that belong together share one count.
- [446-p4.1](446-p4.1.md): The goldens are also judged as they arrive: moved, turned, rounded or without a triangle, by the same gates.

## Holes

- [194](../DECISIONS.md): Holes: coaxial pieces are one hole; a wide cone at the mouth is a countersink.
- [231](../DECISIONS.md): Equal holes are split into rings before they are left as points (issue #16; plugin 0.17.5).
- [7-p3c.1](7-p3c.1.md): After a refusal the plugin goes back and builds the tree read another way, once a run.
- [9-p3a.1](9-p3a.1.md): A cross hole through one wall of a tube is drilled from outside and stops in the bore.
- [9-p14.2](9-p14.2.md): A bore closed by a dome ends flat where its straight wall ends, and the dome stays a gap.
- [9-p17.2](9-p17.2.md): A turned tube or cup with tube branches is a solid base, its branches, one cavity and the bores.
- [9-p17.7](9-p17.7.md): A bore that widens through a cone is one cut turned about its axis.
- [9-p19.6](9-p19.6.md): A small through hole is read from its rims when its wall is scraps.
- [9-p22.5](9-p22.5.md): A hole that goes on from a wider one's drill point is a hole of its own.
- [9-p22.6](9-p22.6.md): A blind hole whose start is in the air is drilled all the same.
- [160-p4i.1](160-p4i.1.md): A turned bore that a later join fills is cut again after the join.
- [235-p5.1](235-p5.1.md): A turned piece that stands on a face leaves its counterbore to the hole.
- [235-p13.1](235-p13.1.md): A counterbore starts at the top of its wall, not at the mean level of its rim.
- [235-p17.1](235-p17.1.md): A counterbore's wall goes round its hole.
- [235-p33.2](235-p33.2.md): A plain hole open at both ends starts from its flat end.
- [424-p7.2](424-p7.2.md): The triangles ahead of a drill are found by a grid across its direction.
- [436-p4.1](436-p4.1.md): A drafted post is a boss and a hole, not a revolve.
- [438-p2.1](438-p2.1.md): A cone below the floor of a pocket that isn't round is the point of a drill.
- [442-p3.1](442-p3.1.md): The circle that a ring of holes goes round has its diameter as a size, and it places the first hole.
- [442-p8.1](442-p8.1.md): How far apart the two holes of a pair are is a size, and it places both from the middle between them.

## Patterns and mirrors

- [189](../DECISIONS.md): A pattern needs three copies; two alike are one feature.
- [198](../DECISIONS.md): A pattern round part of a circle spans from the first copy to the last.
- [201](../DECISIONS.md): A symmetric part whose halves one sketch draws is not a half and a mirror.
- [232](../DECISIONS.md): Rings of one size share their sizes (issue #16; plugin 0.17.6).
- [235](../DECISIONS.md): T3, part 4c: equal branches evenly round an axis are one branch and a circular pattern (plugin 0.20.0).
- [238](../DECISIONS.md): T3, part 4f: equal revolved branches round an axis are one branch and a circular pattern (plugin 0.23.0).
- [242](../DECISIONS.md): T3, part 7b: equal cuts round an axis are one cut and a circular pattern (plugin 0.27.0).
- [244](../DECISIONS.md): The face model does less repeated work; its output is unchanged (issue #11, part 1).
- [7-p4d.1](7-p4d.1.md): Equal features one behind another along their own direction are one and a row of it.
- [9-p1.3](9-p1.3.md): A spoke whose straight end shows inside a round hub is its section run along its length.
- [9-p3c.1](9-p3c.1.md): A window through a turned wall is a cut along its walls' own direction, and a ring of them is one cut and a pattern.
- [9-p17.1](9-p17.1.md): What turns about an earlier feature's axis, but for a hair, turns about exactly that axis.
- [9-p17.11](9-p17.11.md): Two uneven rows of facets between two sharp edges are two faces, not a torus.
- [9-p19.1](9-p19.1.md): A box whose ends don't show its outline is read from the ring of its outer walls.
- [9-p21.18](9-p21.18.md): A small round flat with one ring of facets out to a wall is a tapered pin or dimple.
- [255-p3.1](255-p3.1.md): A star is held by its two circles and its equal sides, not by its corners.
- [255-p6.2](255-p6.2.md): Two slanted lines that mirror each other about an axis are equal.
- [437-p1.1](437-p1.1.md): Alike features in rows are one pattern, also in staggered rows and with places left out.
- [437-p3.1](437-p3.1.md): Staggered rows with one step both ways have one spacing.
- [442-p7.1](442-p7.1.md): How many copies a ring has is a size, and the size test gives it one more.
- [442-p9.1](442-p9.1.md): How many copies a row or a grid has is a size too, where one more has its place on the part.
- [443-p3.1](443-p3.1.md): An outline whose shape repeats eight times or more round its middle is a plain disc and one tooth, or one gap between teeth, in a circular pattern.
- [443-p5.1](443-p5.1.md): A part whose two largest leaning walls mirror each other about a world axis keeps the world's axes.
- [541-p3.2](541-p3.2.md): A row of two-profile sketches is one sketch and a pattern.
- [556-p4.1](556-p4.1.md): Copies in an STL that is off may differ by what it is off.

## Turned parts and grooves

- [204](../DECISIONS.md): Known: the face model on a shallow cone differs between the native build and the plugin's WASM.
- [209](../DECISIONS.md): Partial revolves: lugs, slots and windows read from their sides.
- [225](../DECISIONS.md): T3, part 2: a clean-up drops features that make the tree worse, turned profiles close across broken corners, and the runs go in parallel (plugin 0.16.0–0.17.0).
- [236](../DECISIONS.md): T3, part 4d: a branch that turns about its own axis is also proposed as a revolve, closed where it stands on the part (plugin 0.21.0).
- [237](../DECISIONS.md): A revolve's sketch holds the lines drawn on its axis there (T3, part 4e; plugin 0.22.0).
- [239](../DECISIONS.md): T3, part 5: a bend is proposed as its ring revolved part of a turn (plugin 0.24.0).
- [6-p9b.1](6-p9b.1.md): Faces joined in a chain of pairs stay one face only when one surface goes through them all; part 9b splits into the hex's sides (9b-i) and its cone (9b-ii).
- [6-p9b2.1](6-p9b2.1.md): Curved pieces of about one area are fitted together, and each becomes one face on the surface they share; the cone fit's axis point is left as it is.
- [9-p1.4](9-p1.4.md): A join's end on a turned wall follows that wall's sizes.
- [9-p2c.1](9-p2c.1.md): A turned piece standing on a flat face joins as a revolve, about any axis.
- [9-p2d.1](9-p2d.1.md): A round floor with a post standing on it is a ring groove: a round pocket with the post as its island.
- [9-p2f.1](9-p2f.1.md): A round branch starts from the axis of the turned base it stands on.
- [9-p2g.1](9-p2g.1.md): A turned face the base and its lugs make together is explained.
- [9-p3b.1](9-p3b.1.md): A turned base is weighed against its largest section, as a prism base against its footprint.
- [9-p3d.1](9-p3d.1.md): A flat across a turned body is a cut of what the body had beyond it.
- [9-p4a.1](9-p4a.1.md): A square turned profile names its diameters, dimensioned from the axis, and its lengths along the axis.
- [9-p4b.1](9-p4b.1.md): A diameter one revolve named is shared by every later revolve about the same axis.
- [9-p4c.1](9-p4c.1.md): A turned profile with slopes or arcs names its diameters, its round slopes and its arcs, and leaves what follows to auto-constrain.
- [9-p4d.1](9-p4d.1.md): A turned profile's lines on one level across the axis are held in line with each other, and a held point keeps nine decimals.
- [9-p5d.1](9-p5d.1.md): A prism's corners turned off at its ends are a revolve cut.
- [9-p8d.1](9-p8d.1.md): Lugs and slots are read about an axis even where no profile about it closes.
- [9-p8e.1](9-p8e.1.md): A spigot on a bend's end is a turned piece that carries on from the bend.
- [9-p8e.2](9-p8e.2.md): A cone that runs down to the face its piece stands on ends there.
- [9-p15.1](9-p15.1.md): A lug whose sharp outline doesn't close is traced as the mesh has it.
- [9-p16b.1](9-p16b.1.md): A wall's round top that rises to a post is the wall's own section, turned part of a turn.
- [9-p16h.1](9-p16h.1.md): A piece turned part of a turn has its axis typed to two decimal places, as the prisms beside it have.
- [9-p16h.2](9-p16h.2.md): A turned join or cut that SolidCraft refuses is left out, and the run goes on.
- [9-p17.4](9-p17.4.md): The largest four axes are looked at for turned bodies, not three.
- [9-p17.5](9-p17.5.md): A groove or slot over part of a turn is also read from its floor.
- [9-p17.8](9-p17.8.md): A boss on a round wall with a slanted underside starts where the slant leaves the wall, and a turned slot cuts it below.
- [9-p17.10](9-p17.10.md): Cuts that share a groove's floor share its faces out, and meet each other.
- [9-p17.20](9-p17.20.md): A groove's floor that is one strip of the mesh wide is still a floor.
- [9-p17.21](9-p17.21.md): A ramp between two floors of a groove is a cut of its own.
- [9-p17.22](9-p17.22.md): A groove's cut goes on out of the body.
- [9-p17.26](9-p17.26.md): A cut over part of a turn points the way a person would type it.
- [9-p17.27](9-p17.27.md): A stop in a groove all round the body is a lug.
- [9-p21.1](9-p21.1.md): A groove closed at both ends is one cut that makes both ends.
- [9-p21.15](9-p21.15.md): A groove's end that slopes from its floor up to its mouth is a Draft of that end.
- [9-p21.25](9-p21.25.md): A pin that hangs over a groove is the whole pin, not its piece in the groove's corner.
- [9-p22.15](9-p22.15.md): A turned cut along a slope runs on until its whole corner is out over the post's top.
- [121-p1.1](121-p1.1.md): Separate pieces that hold a cylinder or a cone are never joined as a torus or a sphere.
- [129-p6.1](129-p6.1.md): A turned profile weighs its faces exactly, however long their triangles.
- [129-p10.1](129-p10.1.md): A lug beside the turned profile is offered when any face of the profile beside it is partial, not only when all are.
- [129-p11.1](129-p11.1.md): A groove that runs out through its lug's end is drawn past that end.
- [129-p15.2](129-p15.2.md): A false torus on part of a turn is taken apart too.
- [129-p19.1](129-p19.1.md): A round branch drawn from its outer end is turned round to start from the axis of its base.
- [129-p19.2](129-p19.2.md): A redrawn tree is judged by the area and volume it gets wrong, not by their shares.
- [131-p2.1](131-p2.1.md): A lug, slot or shallow groove is measured from the wall it stands on, not by a diameter of its own.
- [131-p2b.1](131-p2b.1.md): A cut drawn round a turned wall is sized from that wall, and the wall keeps its parameter.
- [131-p4.1](131-p4.1.md): A turned base's inside is measured from its outside, where a size of its own could take it through the wall.
- [131-p4e.1](131-p4e.1.md): Each side of a lug or slot that lies on a wall is drawn from that wall, a snap's hook included.
- [131-p4e.2](131-p4e.2.md): A turned base's second outline is named too, by its gap to the wall round it.
- [131-p4f.1](131-p4f.1.md): A turned base stands on its end: the profile is held there, not by a corner further up.
- [131-p4i.1](131-p4i.1.md): A cone's wall has one angle on both its sides.
- [131-p4k.1](131-p4k.1.md): A lug on a round wall is no rib.
- [131-p4l.1](131-p4l.1.md): What stands level with a corner of a turned base stays level with it.
- [155-p3.1](155-p3.1.md): A ball in a turned profile runs to the pole its own points are nearer.
- [160-p4i.2](160-p4i.2.md): A cut that would take nothing from a turned base or its lugs is not proposed.
- [235-p12.1](235-p12.1.md): A turned body cut off at a slant is turned on to the slant's farthest point, and cut.
- [235-p13.2](235-p13.2.md): The floor of a slit through a round collar is no boss.
- [235-p16.1](235-p16.1.md): A groove that other cuts split is read from its own walls, all their pieces together.
- [235-p22.1](235-p22.1.md): A turned body whose profile has no line level with the sketch's origin is held where later features stand on it.
- [235-p24.1](235-p24.1.md): The tip of a lug that comes to a point is measured from the wall the lug stands on.
- [255-p1.2](255-p1.2.md): A relation that others fix already is taken out again.
- [433-p5.1](433-p5.1.md): A turned part off the origin is sketched from its own axis.
- [435-p6.1](435-p6.1.md): A turned part whose profile follows a curve is read from a cut through its axis.
- [435-p6.3](435-p6.3.md): A turned part's profile needs faces of the part on each of its straight pieces.
- [436-p3.1](436-p3.1.md): Two cones about one axis that lean alike are the two sides of a wall.
- [442-p6.1](442-p6.1.md): A slot or lug whose two sides are as far to either side of the axis has its whole width as one size.
- [443-p5.4](443-p5.4.md): A ball's room is placed by its middle.

## Drafted and stepped parts

- [200](../DECISIONS.md): Drafted walls are a tapered extrude, not a Draft feature.
- [6-p8b.1](6-p8b.1.md): A spoke whose sides lean too far for a taper is an extrude and a Draft.
- [7-p2a.1](7-p2a.1.md): T4, part 2a: the tester keeps its answers after the steps that trees share, and the search's scores come sooner with no change in results (offline only).
- [9-p14.1](9-p14.1.md): A tapered block with channels down its sides is read from its walls.
- [9-p14.3](9-p14.3.md): A tree starts from the part's main body.
- [9-p17.9](9-p17.9.md): A step at a cavity's open end is its floor when a hub or spokes stand under it.
- [9-p19.4](9-p19.4.md): A U notch that is wider on one side of its wall is one tapered cut.
- [9-p19.10](9-p19.10.md): A body that adds nothing makes way for what it hides.
- [9-p20.4](9-p20.4.md): A tower is its storeys, one above the other, with the room inside and its doorways.
- [9-p21.20](9-p21.20.md): A slot that shares its end's round with a recess is a slot, not a step past that end.
- [9-p22.9](9-p22.9.md): A post that a wall climbs to is drawn from its side, with the slope in its outline.
- [129-p15.1](129-p15.1.md): A cut that meets none of the tree's material is not taken, in a tree with a drafted or tapered boss too.
- [129-p20.1](129-p20.1.md): A fit keeps the residuals of a step it takes.
- [131-p4c.1](131-p4c.1.md): a slope keeps its place along the axis
- [131-p4h.1](131-p4h.1.md): A 45° shoulder is measured by its step across the axis, not by its height.
- [131-p4j.1](131-p4j.1.md): A spigot's step is a size before the part's lengths are.
- [235-p6.1](235-p6.1.md): A step's cut goes past what stands beside it.
- [235-p23.1](235-p23.1.md): A rib at a slant to the sketch's axes has the direction of its sides held as well.
- [255-p1.1](255-p1.1.md): A slanted line's relations are given before a sketch's dimensions, where auto-constrain alone leaves a long one.
- [255-p5.2](255-p5.2.md): A straight side read in two pieces is drawn as one line.
- [255-p7.1](255-p7.1.md): A slanted side between two arcs about the axis runs through the axis.
- [391-p1.1](391-p1.1.md): Four lines a hair off a rectangle are a rectangle.
- [436-p4.2](436-p4.2.md): Two tapers are the same when their far ends are.
- [436-p5.1](436-p5.1.md): A stack of steps goes on from its largest straight piece, each drawn where it meets the one before.
- [442-p4.1](442-p4.1.md): An outline with slanted sides has named sizes where they fix every corner exactly once.
- [443-p5.3](443-p5.3.md): A tapered arm keeps its two widths.
- [445-p6.1](445-p6.1.md): The reading says which step it is at, also where it can't end early.

## Questions to a person

- [220](../DECISIONS.md): When the plugin can't choose between designs, it asks the person, and only then.
- [8-p1.2](8-p1.2.md): What counts as a near-tie.
- [8-p2.1](8-p2.1.md): A run's choice is one id, and the plugin's own design is always option 1.
- [8-p3.1](8-p3.1.md): The question's form opens only for a run that says it came from a form.

## Goldens and measuring

- [181](../DECISIONS.md): Success is measured by the tree, not only the shape.
- [192](../DECISIONS.md): How the gates are measured in M1a.
- [215](../DECISIONS.md): Golden tier D: twelve hydroponic-system parts like the user's HYDRO parts, added beside tiers A–C rather than replacing them.
- [216](../DECISIONS.md): Known, found by tier D, to fix next:
- [218](../DECISIONS.md): The rebuilt tree need not be the golden's own: it must resemble how a person would design the part.
- [222](../DECISIONS.md): T1, part 2: no tier-D run ends on a refused command any more (plugin 0.13.1).
- [223](../DECISIONS.md): T2 done: the plugin tests a Program's solid at any point in its own geometry, three-valued, and agrees with SolidCraft on every matching golden (plugin 0.14.0).
- [230](../DECISIONS.md): Long dimensions are a gate, G9 (issue #15).
- [7-p4c.1](7-p4c.1.md): The offline score is of the tree the plugin builds, on a fresh build.
- [128-p3.1](128-p3.1.md): A golden of several bodies matches when each of its bodies does.
- [433-p6.1](433-p6.1.md): Every release runs the goldens as they arrive, and a part newly lost is a regression.
- [445-p1.1](445-p1.1.md): The oldest SolidCraft the plugin takes is the one its goldens ran on.
- [446-p1.1](446-p1.1.md): Everyday parts the plugin had never met are goldens now (tier H), and one that doesn't pass every gate yet is in tier U.
- [446-p6.1](446-p6.1.md): Each kind of shape the plugin learned after tier H was started has a golden of its own, 135 to 156, and two of them wait for SolidCraft.

## Time and the search

- [179](../DECISIONS.md): The work continues autonomously.
- [185](../DECISIONS.md): The face model stays as accurate as it was; the designer pipeline gives it a larger budget instead.
- [243](../DECISIONS.md): The final check's volume share uses 8,000 points, and a closed mesh's point budget bounds its columns (issue #10; plugin 0.27.1).
- [7-p1.1](7-p1.1.md): A beam search chooses trees by how well they fit (offline only; the plugin doesn't use it yet).
- [7-p2b.1](7-p2b.1.md): T4, part 2b: the search stops on a budget of counted work, not time, and the tester draws each sketch's polygons once (offline only).
- [7-p2c.1](7-p2c.1.md): T4, part 2c: every entry chooses its tree by the beam search, from the part `assemble` reads, within 400 million units of tester work.
- [7-p4b.1](7-p4b.1.md): The search starts from four trees with branches, not two.
- [9-p3e.1](9-p3e.1.md): When the search's work is spent, its nearest tree still takes the features that bring it nearer.
- [9-p16g.1](9-p16g.1.md): Each body of an STL gets the whole search budget, not a share of one.
- [9-p20.7](9-p20.7.md): The search doesn't take out a boss that another one stands on.
- [77-p2.1](77-p2.1.md): The face model's fits do the same arithmetic with less work round it, rather than fewer fits.
- [77-p2.2](77-p2.2.md): A run reads the designer tree from the STL once, and builds it again from what it read.
- [315-p2.1](315-p2.1.md): The reading ends in time: after 240 s of the plugin's own work the face model ends, after 360 s no more trees are looked for, and after 420 s the nearest one is built as it is.
- [315-p3.1](315-p3.1.md): What the tester worked out for one tree is kept for the next one, and counts as work again.
- [383-p1.1](383-p1.1.md): `rebuild` stays one job. A new job `read` only reads, with the whole 600 s for it, and `build` builds what it kept. A person gets from one to the other by a form that is already filled in; an agent makes two calls.
- [383-p4.1](383-p4.1.md): A job that only reads may look for trees until 510 s, and adds to the nearest one until 570 s.
- [383-p5.1](383-p5.1.md): After a rebuild that ran out of time and left the design unfinished, the form of Read STL only opens, filled in; its run opens Build with what it found; and that run takes the unfinished design out first.
- [423-p1.1](423-p1.1.md): The plugin asks SolidCraft for 512 MiB of memory.
- [423-p5.1](423-p5.1.md): The reading ends when its data takes three quarters of the memory, and the plugin builds what it has read.
- [424-p1.1](424-p1.1.md): The search and `assemble`, its fallback, share the test points, the greedy covers and the greedy tree.
- [445-p3.1](445-p3.1.md): The form gives one range for the time, not one by the file's size.

## Entries, forms and replies

- [7-p3e.1](7-p3e.1.md): A join that ends as a body of its own is taken out of the tree, with a note.
- [160-p2b.1](160-p2b.1.md): A note in the design says what is missing in the same words as the reply, once for each missing feature.
- [160-p3.1](160-p3.1.md): What is missing is marked in the design by SolidCraft notes, held on one annotation plane, "Missing features".
- [160-p4.1](160-p4.1.md): A gap is filled when SolidCraft no longer finds a difference there, not when it leaves the reply's list.
- [160-p4b.1](160-p4b.1.md): `build` lists what the design it built still lacks, and uses the STL's mesh body again.
- [160-p4e.1](160-p4e.1.md): `build` says what came of its Program, by the same rule as `rebuild`.
- [160-p4f.1](160-p4f.1.md): A gap says when the design has the shape already, and which later feature undoes it.
- [160-p4h.2](160-p4h.2.md): `rebuild` lists a gap only where the model is off, and keeps it whole.
- [160-p4m.1](160-p4m.1.md): The notes count missing features, not the pieces they are in.
- [160-p4n.1](160-p4n.1.md): Missing features that are alike say so, and share a note where there are too many.
- [160-p4r.1](160-p4r.1.md): A gap's note points at a place that is off, not at the middle of its faces.
- [383-p3.1](383-p3.1.md): `build` takes a reading in place of a Program, and goes on from it exactly as `rebuild` would.
- [427-p1.1](427-p1.1.md): The reply says when a file's sizes look like another unit's.
- [427-p3.1](427-p3.1.md): Where an STL looks to be in another unit, the app's form asks which, and builds it again.
- [431-p1.1](431-p1.1.md): The check's reply also has SolidCraft's own comparison, `check.compare`, and nothing is judged by it yet.
- [444-p2.1](444-p2.1.md): After a `check` the notes in the design follow: a closed gap's goes, an open one's stays, a new gap gets one.
- [445-p2.1](445-p2.1.md): The plugin's entries stand in one ribbon group, each with an icon of its own.
- [518-p7.1](518-p7.1.md): The form of Rebuild STL file fills itself in from the STL that is open in the design.
- [532-p1.1](532-p1.1.md): `rebuild` gives `ask` no default in the manifest, and its form ticks the box itself.

## The check, gaps and the tester

- [190](../DECISIONS.md): An unsized round is taken out of the sharp model and reported as a gap.
- [196](../DECISIONS.md): Profiles are checked before they become features; a refused cut is reported as extra material.
- [233](../DECISIONS.md): T3, part 4: a prism on another axis than the base's is a branch, joined to the part, and trees with branches are tested beside those without (plugin 0.18.0).
- [7-p3d.2](7-p3d.2.md): The finished body is checked against the tester's answers, and a difference names the feature built differently.
- [9-p17.28](9-p17.28.md): Small proposals are tested at points of their own.
- [9-p18.2](9-p18.2.md): A tree the offline tester can't see is not ranked.
- [9-p21.2](9-p21.2.md): A clean-up of what is left over makes no gap of faces another feature still explains.
- [9-p21.19](9-p21.19.md): The offline tester doesn't test what can't change its answer.
- [9-p22.4](9-p22.4.md): The tester reads a corner's angle on a circle that stays in the walls.
- [83-p1.1](83-p1.1.md): The flex test tries every parameter, but starts no further batch once its rebuilds have taken a minute, and names what it left out.
- [129-p13.1](129-p13.1.md): The check keeps a cut facet's new corners on the facet's own face.
- [131-p1.1](131-p1.1.md): A changed size that breaks a feature fails the flex test, though SolidCraft builds it.
- [131-p1.2](131-p1.2.md): The flex test reads the design's own warnings from its features, not from a tiny change.
- [160-p1.2](160-p1.2.md): Everywhere the model and the STL part is a gap, also where every face has a feature.
- [160-p2.1](160-p2.1.md): A gap says what is probably missing, and says so when the plugin can't tell.
- [160-p4h.1](160-p4h.1.md): At a sharp edge of the STL, the check asks SolidCraft about points clear of both its walls.
- [160-p4n.2](160-p4n.2.md): A cut that found nothing to cut names no gap but its own.
- [160-p4p.1](160-p4p.1.md): A gap the plugin can't name says which way the model is off there, and by how much.
- [160-p4q.1](160-p4q.1.md): The check allows each facet of the STL its own sag, not the largest one of the part.
- [160-p4s.1](160-p4s.1.md): Where the model's mesh is too coarse to tell, the check asks SolidCraft.
- [160-p4t.1](160-p4t.1.md): The check allows for the error of the model's mesh at the place itself, not for that of the whole mesh.
- [315-p1.1](315-p1.1.md): A design is built once in a run: the one that waits is kept behind a checkpoint.
- [385-p1.1](385-p1.1.md): The tester looks for an edge on its arc, not on the chord.
- [421-p1.1](421-p1.1.md): A complete design is returned at once, also where only the check's own mesh made it look off.
- [423-p4.1](423-p4.1.md): The check holds one copy of each mesh, and of SolidCraft's answers only the word it needs.
- [444-p1.1](444-p1.1.md): `check` compares the design with the STL's mesh that the rebuild left in it, and finds both by what the last run kept.
- [444-p3.1](444-p3.1.md): `check` tries the sizes only when asked, those added by hand first.
- [447-p5.1](447-p5.1.md): A pull request that adds a source file adds its line to DESIGN.md's code map, and a check says so.

## Sketches, sizes and names

- [175](../DECISIONS.md): Key sizes are named; the rest is auto-constrained.
- [186](../DECISIONS.md): What the sharp model takes out, and how cuts are sketched.
- [195](../DECISIONS.md): Names and dimensions.
- [199](../DECISIONS.md): A base centred on the origin is drawn symmetric about the sketch's axes.
- [202](../DECISIONS.md): A profile that is not a rectangle or a circle has its sizes named where the sketch still rebuilds when they change.
- [226](../DECISIONS.md): A sketch is drawn with the numbers a person types: two decimal places in mm (issue #15; plugin 0.17.1).
- [227](../DECISIONS.md): A cut's regions are found in the sketch's own frame (issue #15; plugin 0.17.2).
- [229](../DECISIONS.md): Dimensions that follow from others are round too, where the sketch takes it (issue #15; plugin 0.17.4).
- [245](../DECISIONS.md): A sketch whose level was only typed off its face still picks the face (issue #13, part 1).
- [7-p3b.1](7-p3b.1.md): A region that a face's edge cuts off is not the whole cut: the sketch goes on the plane instead.
- [9-p17.18](9-p17.18.md): The size-change test keeps to its minute from its first call on.
- [9-p19.7](9-p19.7.md): A channel's cut is sketched on the world plane's own axes.
- [9-p19.9](9-p19.9.md): A wall the mesh tilts by a hair is sketched square.
- [54-p2.1](54-p2.1.md): From issue #54 on, each decision is a file of its own, named by the part that makes it, not numbered.
- [121-p1.3](121-p1.3.md): Where a seed's neighbourhood gives no plane or cylinder, the facets of the seed's own size are tried alone.
- [131-p3.1](131-p3.1.md): a sketch plane beside a wall follows the wall
- [131-p3b.1](131-p3b.1.md): a tilted sketch plane can be moved by a size
- [131-p4b.1](131-p4b.1.md): a sketch that its face's outline would cut in pieces goes on the plane
- [131-p4g.1](131-p4g.1.md): A snap's hook is held at its heights as well, so that no arc's centre is held from the axis.
- [131-p4m.1](131-p4m.1.md): A flat wall's direction is the angle a person would type.
- [160-p4c.1](160-p4c.1.md): A second design can be built in the same place: every pick names its body.
- [160-p4c.2](160-p4c.2.md): A dimension that is an expression gets the new names of its parameters.
- [235-p7.1](235-p7.1.md): A sketch on the end of a body has that end as its plane too.
- [255-p1.3](255-p1.3.md): A round size is given as measured first, and its typed number after that.
- [255-p1.4](255-p1.4.md): A relation never makes a size of the design follow from others.
- [255-p2.1](255-p2.1.md): A regular polygon in a sketch is made one, and sized across its flats.
- [402-p1.1](402-p1.1.md): A ring is drawn from the copy that lies along a sketch axis.
- [424-p2.1](424-p2.1.md): A patch that has given 100 faces and none of some size is one freeform surface.
- [430-p1.1](430-p1.1.md): Sizes are tried alone while that is quick, and past that in groups, so that none is left out.
- [435-p1.2](435-p1.2.md): A drawn outline is one group in its sketch, with no sizes of its own.
- [438-p3.1](438-p3.1.md): A regular polygon has one named size: across its flats, or its side when it has an odd number.
- [442-p3.2](442-p3.2.md): A boss's outline has named sizes as the base's does.
- [442-p5.1](442-p5.1.md): An outline with arcs has named sizes where relations and sizes together hold all of it, each saying something new.
- [443-p5.2](443-p5.2.md): An edge that runs along one of the origin's axes is said to be level with the origin.
- [541-p3.3](541-p3.3.md): A lip is as far in from the plate's edge as it was, and its hooks go with it.
- [541-p4.1](541-p4.1.md): The corners of what stands on a leaning foot are in the sketch, as the foot's are.

## Faces and the mesh

- [180](../DECISIONS.md): Recognition works on the sharp model, and the tree is assembled as a cover of the faces with the fewest features.
- [221](../DECISIONS.md): T1, part 1: results are measured both ways, G2 is face-kind agreement, and four SolidCraft workarounds are gone (plugin 0.13.0).
- [240](../DECISIONS.md): T3, part 6: a rib flush with the face it stands on is a rib, and a short arc goes the short way (plugin 0.25.0).
- [241](../DECISIONS.md): T3, part 7: a region fit — two plane faces facing each other across empty space are a slot cut between them (plugin 0.26.0).
- [250](../DECISIONS.md): #11, part 2: a refit through two faces is tried only when the smaller lies near the bigger one's surface (no output change).
- [6-p9.1](6-p9.1.md): A face narrower than the tolerance never breaks a loop.
- [6-p9c.1](6-p9c.1.md): Two faces meet across the sliver between them.
- [8-p1.1](8-p1.1.md): Of equal outlines, the base is the one drawn on the ground plane.
- [9-p1.2](9-p1.2.md): A flat face several features make together is explained.
- [9-p8b3.1](9-p8b3.1.md): #9, part 8b-3: a bend the face model left in pieces is found from the two legs it joins.
- [9-p16b.2](9-p16b.2.md): A surface fits no closer than its radii can tell.
- [9-p16i.1](9-p16i.1.md): A cut that brings the tree nearer is taken though its faces are explained already.
- [9-p17.15](9-p17.15.md): A round's edge runs along it when its points do so as closely as the face model knows them.
- [9-p19.5](9-p19.5.md): A channel that a face across from its floor closes stops at that face.
- [9-p19.12](9-p19.12.md): A round whose points only come near its circle is one round when it touches both flat faces beside it.
- [9-p20.2](9-p20.2.md): One triangle is a flat face when it is twenty times as wide as those round it.
- [9-p20.5](9-p20.5.md): An extrude read from a flat face has that face on its end.
- [9-p21.10](9-p21.10.md): An outline closed by a straight bridge must hold the face it was read from.
- [9-p21.13](9-p21.13.md): A round face is fitted about the axes of the faces beside it as well.
- [9-p22.11](9-p22.11.md): What is left of a smooth patch is one face when one surface goes through all of it.
- [48-p3.1](48-p3.1.md): A section of the rebuild on a tilted plane is asked for only where the body's own mesh says the plane crosses it.
- [121-p1.2](121-p1.2.md): A surface under which an edge of the mesh is a long chord is refused, wherever a surface is fitted.
- [129-p8e.1](129-p8e.1.md): A cylinder is the one that many of its points lie on exactly.
- [129-p12.1](129-p12.1.md): The bend between two faces is measured at the middle of each mesh edge and at its ends, and the lesser counts.
- [129-p14.1](129-p14.1.md): How deep a facet lies inside its surface is measured at its edges' middles too, not only at its own middle.
- [129-p16.1](129-p16.1.md): An arc's wide last strip belongs to the arc, up to twice the width of its other strips and no deeper than the mesh's own chords.
- [129-p17.1](129-p17.1.md): A round face that ends at a flat doesn't refuse it, though a coarse mesh takes some of its points a little past it. A lone triangle whose corners lie on a round face beside it is that face's.
- [160-p4o.1](160-p4o.1.md): A place without a shape says which way it is off, and a feature known by no face gives no place.
- [235-p3.1](235-p3.1.md): A slot across a ridge, down to the face the ridge stands on, is read from its two sides.
- [235-p15.1](235-p15.1.md): A curved patch that one surface goes through is one face.
- [255-p4.1](255-p4.1.md): A cut that shares a wall with another gets its relations too, where they move no point.
- [315-p4.1](315-p4.1.md): Whether a point is inside the STL is read from cells, not from every triangle, and gives the same answer.
- [424-p7.1](424-p7.1.md): A proposal is weighed by the faces it touches, and the covers are grown once per reading.
- [425-p1.1](425-p1.1.md): A pocket between two flat faces has the outline its walls give it.
- [432-p1.1](432-p1.1.md): Small faults of an STL's mesh are mended before it is read, and a real opening is still refused.
- [433-p2.1](433-p2.1.md): A part that lies askew is read in a frame of its own, and its design is placed where the STL is.
- [434-p2.1](434-p2.1.md): An STL whose points are off their faces is settled before it is read: its points go back onto the faces they came from.
- [518-p2.1](518-p2.1.md): An STL of more than 16,384 triangles that is open in the design is used as the reference.

## Bosses, cuts and blocks

- [172](../DECISIONS.md): Fewest features wins; on a tie, cut from the block.
- [187](../DECISIONS.md): A tie in feature count goes to the tree that draws less, then to cutting from the block.
- [211](../DECISIONS.md): A base of separate rings stays several bodies until a join merges them.
- [212](../DECISIONS.md): A rib or spoke spanning between walls of the part joins it, even standing on nothing.
- [7-p3c.2](7-p3c.2.md): A cut that removes nothing is refused.
- [7-p4a.1](7-p4a.1.md): Equal ribs are one ring whichever end each was drawn from.
- [9-p2a.1](9-p2a.1.md): A cut down to a floor leaves out what lies under a lip.
- [9-p2b.1](9-p2b.1.md): A cut that goes back from an earlier cut's floor starts at that cut's depth.
- [9-p2f.2](9-p2f.2.md): Two cuts that share a wall stay where the Program puts them.
- [9-p3d.3](9-p3d.3.md): An extrude goes down as far as any piece of its wall does.
- [9-p5c.1](9-p5c.1.md): A convex prism is read from its walls when its caps don't show it.
- [9-p5f.1](9-p5f.1.md): A boss whose top is notched from its sides is read whole from its foot, and its notches are cuts.
- [9-p5f.2](9-p5f.2.md): A prism read from its walls explains its two ends.
- [9-p10.1](9-p10.1.md): Posts as thick as the wall they stand on.
- [9-p11.1](9-p11.1.md): A round bar between two walls is one extruded circle, joined to them.
- [9-p16.1](9-p16.1.md): A join that stands on an edge alone is carried on into the part.
- [9-p16i.2](9-p16i.2.md): Both corners beside a round top are cut free.
- [9-p17.17](9-p17.17.md): A branch on a solid base starts wholly inside it.
- [9-p17.23](9-p17.23.md): A cut that ends where a larger one begins runs on into it.
- [9-p17.25](9-p17.25.md): A cut drawn on out of the body is measured from the wall it breaks through.
- [9-p18.1](9-p18.1.md): A plate's outline runs along the outermost line of an end that is a full round.
- [9-p19.2](9-p19.2.md): A cavity as wide as its round bottom is one cut along its length.
- [9-p19.3](9-p19.3.md): A block whose top's outline is broken is read from its large flat walls.
- [9-p19.8](9-p19.8.md): A round takes the flat strip at its end, and touches a wall it ends a strip short of.
- [9-p19.11](9-p19.11.md): A round room with a rough wall is one round pocket, with its slots as cuts.
- [9-p19.14](9-p19.14.md): A cut drawn past the edge of a boss's top starts at the boss's height.
- [9-p21.3](9-p21.3.md): A solid that rises from one end of the base, past its other end, is a branch.
- [9-p21.5](9-p21.5.md): A cut that only takes away what the other cuts took already is left out.
- [9-p21.6](9-p21.6.md): A pocket whose floor is cut through is read from its mouth.
- [9-p21.7](9-p21.7.md): An obround slot is read from its two sides and its round ends.
- [9-p21.16](9-p21.16.md): A pocket's corner round that goes on past its floor is drawn in the pocket's outline.
- [9-p21.24](9-p21.24.md): A flat beside a slot's end is found from the round's own edges.
- [9-p22.1](9-p22.1.md): Two pieces of one round wall are one arc of the outline.
- [9-p22.2](9-p22.2.md): A wall that ends in a full round is as high as the round's crest.
- [9-p22.16](9-p22.16.md): An edge over a full round that two cuts make is picked on each half.
- [129-p8d.1](129-p8d.1.md): A torus that is mostly a wall is taken apart, and the wall gets its facets back. *(overturned, or a rule of it)*
- [130-p1.1](130-p1.1.md): A window's cut starts a little outside its wall.
- [160-p4i.3](160-p4i.3.md): A boss with no material of the STL anywhere in it is not proposed.
- [235-p1.1](235-p1.1.md): An arm that stops at a hub's round side is drawn into the hub, and pieces that run into each other along one axis join.
- [235-p7.2](235-p7.2.md): The corner cuts of a full round go well past the plate.
- [235-p10.1](235-p10.1.md): A rib on the side of an extruded round body is drawn from that body's wall.
- [235-p11.1](235-p11.1.md): A rib against a round post goes on into the post, to the middle of its material.
- [235-p13.3](235-p13.3.md): Whether a cut meets the tree is looked at over the cut's own outline.
- [235-p18.1](235-p18.1.md): An arm is drawn into its head only as far as the head is there between the arm's sides.
- [235-p21.1](235-p21.1.md): A round bar between a round wall and a ring is drawn from inside the one to inside the other, and the ring joins after it.
- [235-p32.1](235-p32.1.md): A cut has a wider form where what stands beside it goes on far past it.
- [235-p33.1](235-p33.1.md): Two outlines of one cut that cross are drawn as one.
- [255-p5.1](255-p5.1.md): The STL's noise comes off every corner of an outline.
- [255-p6.1](255-p6.1.md): A wall is held by its thickness where its place isn't round.
- [426-p1.1](426-p1.1.md): A boss with a round at its foot starts where a person would draw it from.
- [435-p1.1](435-p1.1.md): An outline that follows a curve is drawn along the edge of its flat, not traced from its walls.
- [435-p3.1](435-p3.1.md): What stands on a pocket's floor is joined after the pocket, so a cut into it does something.
- [437-p4.1](437-p4.1.md): An outline is drawn along a flat's edge only when it could be a new one.
- [438-p1.1](438-p1.1.md): A pocket's outline is read from its mouth, even when its floor is in pieces.
- [541-p1.1](541-p1.1.md): A bent sheet is one outline with its arcs, pushed along its bends.
- [541-p3.1](541-p3.1.md): A lip round a lid is one ring, and what stands on it is a boss of its own.
- [541-p4.2](541-p4.2.md): A room in a thin wall is sized by that wall.
- [556-p1.1](556-p1.1.md): A corner cut starts at the very level of the end it is cut from.

## The repository and how work flows

- [420-p2.1](420-p2.1.md): The README and the guide say that the first session after an install or an update is slower.
- [447-p4.1](447-p4.1.md): The index of decisions is made by a script, and only a release writes it.
