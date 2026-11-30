# M5 agent trial (2026-12-01, plugin 0.6.0, SolidCraft 0.52.0)

Claude Code followed `agent/skills/stl-rebuild/SKILL.md` over the CLI harness: analyse, rebuild,
names chosen from the features and dimensions, then `build` with the named recipe
(`recipes.json`, run by `run_trial.py`).

## Analyse

28 STLs (the generated corpus and the user's 7) take 10 s together. Every part gets candidates,
with the plugin's own choice first, except tapered-square, which this version can't rebuild; it
gets the reason.

## Names

| Part | Route | Names applied | Check against the unnamed run |
|---|---|---|---|
| flange | extrusions | 5 features, 4 parameters (one with a comment) | identical, flex 4/4 |
| bracket | sides | body, 5 features, 5 parameters | identical, flex 5/5 |
| rounded-plate | extrusions + rounds | 6 features, 6 parameters | identical, flex 6/6 |
| Extruder Cable Holder MK3 | extrusions | body, 2 features, 2 parameters | identical, flex 2/2 |
| HYDRO_5 | turned | 6 features, 3 parameters | identical, flex 3/3 |

"Identical" means the same verdict, mode, volumes and deviations to the last digit. The flex test
runs under the new names.

## Choices

| Part | Recipe | Result |
|---|---|---|
| block-pocket | extrusions along Y (not the plugin's Z) | within tolerance, 3 extrudes instead of 2 |
| bracket | sides with Y as the main side | within tolerance |
| spool | extrusions along Y (not the plugin's revolve) | **outside tolerance**, 0.88 / 1.26 mm: reported as such |

A recipe asking for a direction no candidate offers, a route the part doesn't fit, an unknown key
or a tolerance is refused before anything is built (plugin tests `build-*-refused`,
`build-unknown-key`).

## Seen along the way

- On parts made from several sides, the second side's hole diameter is named
  `hole_1_diameter_2` (each side numbers its holes from 1). The agent renames it; the plugin's
  default name could be clearer.
- Choosing the main side is only useful on parts made from several sides; the other candidates
  are mostly there to show what the plugin considered.
