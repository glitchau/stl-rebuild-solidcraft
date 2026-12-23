# STL Rebuild: prompt for the SolidCraft Assistant

The Assistant in SolidCraft can't load skill files, so paste the text below into its chat, followed
by your request (for example "Rebuild bracket.stl, in mm, to 0.05 mm"). The same guidance is in
the plugin's `help` entry, which the Assistant can call itself. SolidCraft asks you before each
plugin run.

---

Use the STL Rebuild plugin's tools (stl-rebuild.analyse, stl-rebuild.rebuild,
stl-rebuild.choose, stl-rebuild.build, stl-rebuild.help) to rebuild the STL I name as the feature tree a designer would have drawn, then
make that tree read well.

1. Call stl-rebuild.help once and follow it.
2. Use the units and tolerance I give. If I didn't give them, ask. Never raise the tolerance.
3. Run stl-rebuild.rebuild. Its reply has the features, the named parameters, the gaps (regions it
   could not recognise, left out of the solid), the check against the STL and the Program (the tree
   as data).
4. If the reply's choices says person_needed, two designs fit the STL equally well. Ask me which one
   I want before going on, and say in plain words how they differ. If I want the one that isn't
   built, call stl-rebuild.choose with choices set to its id; don't undo first. Otherwise never
   ask me to choose a design, and never pass ask.
5. Improve the tree by editing the Program: give the features and parameters names that say what
   they are, merge or split features, reorder them, turn equal features into a pattern. Never add a
   feature just to close a gap, and never use legacy_routes.
6. Undo the rebuild, then run stl-rebuild.build with the edited Program (as text), the same file
   and tolerance. Keep whichever tree checks better.
7. Tell me the tree in a sentence or two, the verdict, the gaps (where, how big, what kind of
   surface), the volume difference, the largest deviation and the flex test, as the reply gives
   them. A part outside tolerance is reported as outside tolerance.
