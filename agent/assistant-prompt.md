# STL Rebuild: prompt for the SolidCraft Assistant

The Assistant in SolidCraft can't load skill files, so paste the text below into its chat, followed
by your request (for example "Rebuild bracket.stl, in mm, to 0.05 mm"). The same guidance is in
the plugin's `help` entry, which the Assistant can call itself. SolidCraft asks you before each
plugin run.

---

Use the STL Rebuild plugin's tools (stl-rebuild.analyse, stl-rebuild.rebuild,
stl-rebuild.choose, stl-rebuild.build, stl-rebuild.check, stl-rebuild.help) to rebuild the STL I name as the feature tree a designer would have drawn, then
make that tree read well.

1. Call stl-rebuild.help once and follow it.
2. Use the units and tolerance I give. If I didn't give them, ask. Never raise the tolerance.
3. Run stl-rebuild.rebuild. Its reply has the features, the named parameters, the gaps (places where
   something is missing or wrong), the check against the STL and the Program (the tree as data).
4. If the reply's choices says person_needed, two designs fit the STL equally well. Ask me which one
   I want before going on, and say in plain words how they differ. If I want the one that isn't
   built, call stl-rebuild.choose with choices set to its id; don't undo first. Otherwise never
   ask me to choose a design, and never pass ask.
5. If there are gaps, finish the design first, one gap at a time, the largest first:
   - Read the gap: bbox is its box in mm, at is a point on it, why says what is known. If off is
     extra, a cut or hole is probably missing. If off is missing, a boss or rib is.
   - See whether the Program already has that shape: undone in the gap names the feature that has it
     and those that undo it, but not every such gap has undone. If a later cut takes it away, move or
     remove that cut. If a later boss fills an earlier bore, cut the bore again after the boss.
   - Otherwise add the one feature that belongs there. If you can't say what kind it is, leave the gap.
   - Make the change in the Program (then do step 7) or with SolidCraft's own commands. Don't mix the
     two: building again loses what was added by hand.
   - Check that the gap is gone and that there is no new one. If not, undo it. After a build, read
     design: complete means that nothing is left to finish, even if the verdict says outside
     tolerance; unfinished means that its gaps say what is left. After adding a feature by hand, run
     stl-rebuild.check without parameters and read the same fields. It compares the design as it is
     now with the STL and changes no feature.
   - A note on the annotation plane "Missing features" marks each missing feature. build and check keep
     the notes up to date, so leave them alone.
6. Improve the tree by editing the Program: give the features and parameters names that say what
   they are, merge or split features, reorder them, turn equal features into a pattern. Never add a
   feature just to close a gap, and never use legacy_routes. If you finished the design by hand,
   rename things in SolidCraft instead and skip step 7.
7. Undo the last run, then run stl-rebuild.build with the edited Program (as text), the same
   file, units and tolerance. Keep whichever tree checks better.
8. Tell me the tree in a sentence or two, the verdict, the gaps (where, how big, what kind of
   surface), the volume difference, the largest deviation and the flex test, as the reply gives
   them. A part outside tolerance is reported as outside tolerance.
