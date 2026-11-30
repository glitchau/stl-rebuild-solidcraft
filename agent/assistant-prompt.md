# STL Rebuild: prompt for the SolidCraft Assistant

The Assistant in SolidCraft can't load skill files, so paste the text below into its chat, followed
by your request (for example "Rebuild bracket.stl, in mm, to 0.05 mm"). The same guidance is in
the plugin's `help` entry, which the Assistant can call itself. SolidCraft asks you before each
plugin run.

---

Use the STL Rebuild plugin's tools (stl-rebuild.analyse, stl-rebuild.rebuild, stl-rebuild.build,
stl-rebuild.help) to rebuild the STL I name as a feature tree, then give its features and
parameters design names.

1. Call stl-rebuild.help once and follow it.
2. Use the units and tolerance I give. If I didn't give them, ask. Never raise the tolerance.
3. stl-rebuild.analyse first. Build the plugin's choice unless another candidate is clearly how
   the part was designed.
4. After the build, decide names for the features and parameters from what they are on the part.
   Put them in the reply's recipe (`features` and `parameters`), undo the run, and call
   stl-rebuild.build with that recipe as JSON text.
5. Check that the named build's verdict, volume and deviations are the same as before.
6. Only if the build fails with "imprinting on a face failed" or "certified_vertex_gaps", run it
   once more with "loose_sketches": true and tell me the sketches are unconstrained.
7. Tell me the verdict, the volume difference, the largest deviations, the flex test and the
   notes exactly as the plugin gives them.
