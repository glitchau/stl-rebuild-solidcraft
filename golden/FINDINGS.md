# STL Rebuild: golden set report

2026-12-01, STL Rebuild 0.8.0 on SolidCraft 0.52.0. Commits `ee0a299` to `3d43307` (local only).

## Summary

- **60 golden parts**, each drawn in SolidCraft with named design dimensions. Each was exported as an STL at standard quality, rebuilt by the plugin at 0.05 mm, and compared with the original solid by a separate tool.
- **49 of 60 rebuild to match** the original: within 0.05 mm everywhere and within 0.1% on volume. **10 differ** and **1 is refused** (the drafted boss).
- The **plugin's own verdict agreed** with the independent comparison on all 59 parts that built. It never reported a pass that wasn't one, or the other way round.
- **The matches are close.** The median largest deviation is 0.009 mm and the worst is 0.023 mm, against a 0.05 mm tolerance. Volumes are equal to rounding.
- **They're fast**: a median of 2.2 s per part, 19 s at most.
- **Your STLs:** second_box went from +7.1% volume and 14.5 mm off to −0.4% and 3.0 mm. perno stond went from −49% to +3.3%. The Dyson mount got worse on volume (+2.9% → +4.9%). Nothing that built before fails now. 20mm is still refused by SolidCraft's kernel (#22139).
- **Two SolidCraft issues filed and one comment posted**, after searching the existing issues (see [SolidCraft issues](#solidcraft-issues)).

Progress over the session:

| Round | Golden parts | Match |
|---|---|---|
| First ten parts, before any fixes | 10 | 6 |
| Golden fixes (arcs, holes across, directions, cavities) | 10 | 8 |
| Intersecting features (outline trims) | 10 | 9 |
| Parts like second_box added | 14 | 12 |
| 36 more parts added (first run) | 50 | 37 |
| Turned arcs, countersinks, cylinder axes, sides after a revolve | 50 | 40 |
| 10 fillet and chamfer parts added | 60 | 46 |
| Circle-edge chamfers, rounded upright cylinders | 60 | **49** |

## How it was measured

- `golden/parts.py` and `golden/batch2.py` to `batch5.py` define the 60 parts as SolidCraft command scripts. Each has the design dimensions a good rebuild should give back and the features it was made from.
- `golden/check_parts.py` builds each part and checks it makes one closed body. Volumes were checked by hand on a sample, for example the T-slot block at 79,961 mm³ and the lattice plate at 16,384 mm³.
- `golden/run.py` takes each part through these steps:
  1. builds it and exports an STL at standard quality, as a user would;
  2. rebuilds that STL through the plugin's file route at a 0.05 mm tolerance;
  3. exports both bodies finely (0.01 mm chord);
  4. measures the deviation both ways with `crates/stlr-core/examples/compare.rs`, which is separate from the plugin's own check;
  5. compares volume, area, face types, feature kinds and recovered dimensions.
- **Results are kept per part**, so parts can be rerun on their own: `--failing` reruns the ones that don't match, and `--batch N --index K` runs a portion. Each run installs its own copy of the plugin, so the plugin can be rebuilt while a run is going.
- **"Match"** means within 0.05 mm everywhere and the volume within 0.1%.

## Results by route

The route is how the plugin chose to build each part.

| Route the plugin took | Parts | Match | Not yet |
|---|---|---|---|
| Extrusions along one direction, with rounds and chamfers on the caps | 36 | 33 | chamfered-cube, round-top-plate, rounded-slot |
| Made from several sides | 12 | 7 | enclosure-lid, arch-rack, filleted-cube, cable-clip, cross-drilled |
| Turned (a revolve) | 10 | 8 | keyed-pulley, keyed-shaft |
| One exact extrude per slab (the fallback) | 1 | 1 | |
| Refused | 1 | 0 | drafted-boss |

Every part, with its numbers, is in [REPORT.md](REPORT.md).

**Feature recognition:**
- **Face types:** 46 of the 59 rebuilt parts have the same number of planar, cylindrical, conical and other faces as the original.
- **Design dimensions:** 122 of the 321 named dimensions come back as parameters. This counts only named parameters. Outline sizes, such as a plate's length and width, sit in the sketches as dimensions rather than as named parameters, so they show as not found.
- **Features that are now recognised:** countersunk holes (also used for chamfered hole edges), holes in patterns, chamfers and rounds on straight and full-circle cap edges, a two-distance chamfer, pockets with fillets, and islands in pockets.

## What was fixed

Each fix was driven by a golden part, and added only after all 48 plugin tests passed. The decision numbers refer to [DECISIONS.md](../DECISIONS.md).

| Fix | Parts fixed | Decision |
|---|---|---|
| Turned profiles' arcs were drawn the long way round (the sketch mapping mirrored them) | stepped-shaft | 77 |
| A hole lying across the build direction was taken for a rounded edge | l-bracket | 78, 103 |
| Candidate directions are named by the facet normal with the most area, and close ties are broken by overall fit | l-bracket | 79 |
| Joined extrudes take only the solid regions of their sketch, matched to the drawn curves | enclosure-lid (cavity), pocket-island | 80, 87 |
| Small parts made from several sides try each main side | clamp-block | 81 |
| Outline trims: an edge chamfered or rounded along another side is cut back | clamp-block | 84 |
| Side additions: material another side shows is added back | arch-rack (−4.4% → −1.4%), wedge | 90 |
| Trims and additions are tried in a copy first, so a kernel refusal can't end the run | perno stond, 18 DP, second_box | 89 |
| The check's nearest-point tree splits long thin facets | arch-rack (ran out of fuel) | 91 |
| The check refines its mesh in safe steps (a refused `model.mesh` ends the run) | perno stond | 92 |
| Turned sections are halved through arcs too | domed-knob, round-end-pin | 96 |
| Countersinks: a 45° cone of facets at a hole's mouth | countersunk-strip, chamfered-holes | 97 |
| Cylinder axes are offered as directions | cross-drilled (now read from all three sides) | 98 |
| After a revolve, holes, pockets, trims and additions from the other sides | keyed-pulley (1.18 → 0.47 mm) | 99, 104 |
| Chamfers and rounds on full-circle cap edges, measured from the cylinder | hex-bolt-blank, round-puck | 100, 103 |
| Trim sketches draw each edge once and never name an ambiguous region | second_box (stopped failing) | 101 |
| An upright cylinder joined smoothly to its rounds is a wall with rounds, not a hole | filleted-boss, round-puck | 103 |

Two attempted fixes were reverted (decision 103). Measuring arc edges from their circle broke a plugin test. A looser on-face band misread rounded-slot's rounds as an oversized chamfer, and SolidCraft's refusal of that chamfer ended the run.

## The 11 that don't match yet

| Part | Off by | Why | What would fix it |
|---|---|---|---|
| keyed-shaft | 3.0 mm, +3.7% | The turned route is chosen (91% of the surface turns). The keyway's side, Z, is tried after the revolve, but no trim or pocket is found for it. | Prefer the extrusion along the axis when it explains 100% (it does here), or read the keyway as a pocket from Z. |
| cross-drilled | 3.8 mm, +4.8% | Its sides are found now, and one cross hole is made. The other crosses the first and isn't read. | Read holes that intersect other holes from their own side. |
| arch-rack | 3.0 mm, −1.5% | The rails end inside the posts, where round meets round. | Additions that reach into a slab past a curved post. |
| cable-clip | 1.8 mm, +2.1% | The ring's gap and the tab's screw hole cross each other's sides. | As for cross-drilled. |
| filleted-cube | 1.2 mm | Corners where three rounds meet (spherical blends) | Blend corners: round all the edges of an outline in one feature. |
| enclosure-lid | 1.0 mm | The shell's rounded inside top edge adds material that a cut can't make. | Additions for rounds, or recognising shells. |
| keyed-pulley | 1.0 mm | The keyway is trimmed from one side but is still 1 mm short at its end. | As for keyed-shaft. |
| round-top-plate | 0.84 mm | The round's corner pieces, where it runs over the plate's rounded corners, aren't measured. | Measure rounds on arc edges (tried; it broke a test and was reverted). |
| rounded-slot | 0.63 mm | The slot's top-edge rounds aren't measured: the rebuilt slot is 1.3 µm off the STL's. | A looser on-face band (tried; it misread the rounds as a chamfer and was reverted). |
| chamfered-cube | 0.58 mm | Three-way chamfer corners: the vertical chamfers come from the outline, the top and bottom ones from cap chamfers, and the corners differ. | As for filleted-cube. |
| drafted-boss | refused | A drafted (tapered) round boss: the cone is neither wall nor cap. | Read tapered walls as extrude-with-draft for round outlines too. Tapered flat walls already work. |

Rounds and chamfers have a particular risk. SolidCraft gives a plugin no safe way to try a fillet or chamfer: a refused one ends the whole run (#24815), and unlike trims and additions, a fillet can't be parked away from the part and tried in a copy. So measuring them has to be right first time, and the two reverted attempts stay reverted.

## Your STLs

| Part | Before this session | Now |
|---|---|---|
| Cable holder | within tolerance | within tolerance |
| HYDRO_5 | within tolerance | within tolerance |
| perno stond | −49% volume; 9.4 mm and 2.6 mm | +3.3%; 1.9 mm and 2.8 mm (side additions and trims) |
| Dyson V7 mount | +2.9%; 9.6 mm and 4.6 mm | +4.9%; 9.6 mm and 6.2 mm (worse on volume) |
| 18 DP | +5.9%; 3.5 mm from the STL to the rebuild, 8.2 mm back | +3.5%; 3.5 mm and 8.3 mm |
| second_box | +7.1% (−4.6% mid-session); 14.5 mm and 1.5 mm | −0.4%; 3.0 mm and 9.3 mm. It needed unconstrained sketches (the kernel refused the constrained build) |
| 20mm | refused by the kernel | refused by the kernel (#22139) |

The two distances are the largest gap from the STL to the rebuild, then from the rebuild back to the STL. Since decision 91, the check samples the middle of large faces, so the second distance is more honest than before and can read worse for the same rebuild. second_box now takes 321 s (it was 237 s), because of the stricter check and the trims tried in a copy. That's still within your 10-minute limit.

## SolidCraft issues

Searched first, as asked; nothing from your STLs went into them.

- **[tangency-labs/solidcraft#24815](https://github.com/tangency-labs/solidcraft/issues/24815) (new):** in a plugin, `timeline.add` and `timeline.suppress` end the whole run when the feature fails, though from a script they return its `error`. It's reproduced with a probe plugin (`crates/probe-plugin`, `tools/probe`) on public scripts from #24777 and #21312. This is what makes rounds and chamfers risky, and it's why trims and additions are tried in a copy.
- **[tangency-labs/solidcraft#24816](https://github.com/tangency-labs/solidcraft/issues/24816) (new):** a file field with Browse… for command plugins (what you asked for at the start).
- **[Comment on #22706](https://github.com/tangency-labs/solidcraft/issues/22706#issuecomment-7298484484):** the `model.mesh` 16,384-triangle cap, with our two cases: the Rebuild open STL button, and the check's own mesh.
- **Corrected** (2026-12-01): the units in my earlier comment on #22139, now 0.016–0.02 µm, with a note. The posts above were also reworded so they no longer name this plugin.

## Next steps, by expected gain

1. **Intersecting holes and openings from several sides** (cross-drilled, cable-clip, keyed parts): 4 parts, and probably part of what's left on second_box and 18 DP.
2. **Prefer the extrusion over a partly turned reading when it explains 100%**: keyed-shaft, and parts like it.
3. **Corner blends where three rounds or chamfers meet**: the two cube parts, and common on real parts.
4. **Measuring rounds on arc edges, safely**: round-top-plate and rounded-slot. This needs a measurement that can't misread a round as a chamfer, since a wrong one ends the run until #24815 is fixed.
5. **Drafted round walls.**
