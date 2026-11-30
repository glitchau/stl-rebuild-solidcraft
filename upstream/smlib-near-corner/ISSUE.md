# Join of two touching plates fails when one corner is ~20 µm off

**Version:** SolidCraft 0.52.0 (portable, Windows x64), `solidcraft-cli run`.
Not yet checked on the latest main.

## Steps

```
solidcraft-cli run fails.json --quiet
```

`fails.json` (8 commands, synthetic geometry):

1. Sketch a 70 × 35 mm rectangle on XY.
2. Extrude it 0.3 mm as a new body.
3. Sketch the same rectangle on a plane at Z = −0.6, with the corner at the origin moved to (0.00002, 0.00002) mm (20 µm in x and in y).
4. Extrude it 0.6 mm as a join.

The two plates touch at Z = 0.

## Expected

One body: the join works, as it does when the corner is moved 10 µm or 30 µm instead (`works.json` uses 30 µm).

## Actual

```
error: step 8 (solid.extrude): SMLib boolean: operation: solidcore: SmApiBoolean:
boolean::topology_intersector::p1::certified_vertex_gaps: imprinting on a face failed: a merged
vertex needs tolerance 0.0000499999999990915 to cover its certified gaps, which reaches a vertex
it does not bound; no tolerance fits (a vertex it would reach lies within its own tolerance of it)
```

## Corner offset sweep

| Offset of the one corner (x, y) | Result |
|---|---|
| 5 µm or 10 µm, diagonal | works |
| 16 µm or 20 µm, diagonal | **fails** |
| 30, 50 or 100 µm, diagonal | works |
| any of these along x only or y only | works |

Randomly moving all four corners by up to 20 µm or 100 µm fails in about a third of cases.
Some of those cases fail differently, with `boolean::merge::p4::arena_pair::split: the edge was
not split at the parameter`.

## Where it came from

Rebuilding meshes as stacked extrudes: neighbouring slabs have outlines that agree only to a few
µm, so faces touch with nearly matching corners. Two real parts fail this way, each with a
different stated tolerance, e.g. "needs tolerance 0.0000285 … a tolerance below 0.0000095
fits". The case above is synthetic and carries none of that data.
