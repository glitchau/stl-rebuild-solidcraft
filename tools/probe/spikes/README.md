# Safe-trial spike (WP0.2, decision 117)

Each file is a command list for `python -I tools/probe/run_probe.py <file>`, which replays it inside a real plugin run. Rerun them on every new SolidCraft release: they say whether fillets and chamfers can still be tried safely.

Results on SolidCraft 0.53.0:

| File | What it shows |
|---|---|
| `sized-fillet-tangent-chain.json` | A fillet added at 0.01 mm, then tried at 1 mm and 40 mm in copies (`inspect.parameter_variants`). The 40 mm copy reports `ok: false` with the kernel's error (including the largest radius that fits), and **the run carries on**. |
| `sized-fillet-reduce.json` | The same with `fit: "reduce"`: 40 mm comes back as a warning (reduced to 1.99 mm), and the radius actually used can be read with `timeline.inspect`. |
| `sized-fillet-tiny-face.json` | `fit: "reduce"` lets even the 0.01 mm first size build next to a 5 µm face (it is reduced to 0.005 mm). |
| `tiny-fillet-without-reduce-ends-run.json` | Without `fit: "reduce"`, that 0.01 mm fillet is refused, and **the run ends**. |
| `sized-chamfer-tiny-face.json` | A 0.001 mm chamfer next to the 5 µm face builds; 2 mm is then tried in a copy. Chamfers have no `fit` option and didn't need it here. |
| `config-preview-ends-run.json` | A feature added suppressed builds, and a configuration row with it switched on can be made, but `config.preview` of a failing row **ends the run**. Not a safe trial. |
| `oversized-fillet-rolls.json` | 0.53.0 builds a 40 mm fillet on a 2 mm plate's edge (it rolls rather than failing), so oversized radii aren't a reliable way to make a failure. |

The safe trial for a fillet or chamfer:
1. Add it with its size in a parameter set to 0.01 mm (0.001 mm for chamfers), with `fit: "reduce"` for fillets.
2. Try the real size with `inspect.parameter_variants`, up to 12 at a time.
3. If a copy reports `failed`, delete the feature and its parameter: deleting is safe.
4. Otherwise set the parameter, and read `timeline.inspect`'s `warning`. A radius reduced by more than the tolerance is treated as a failure, and the feature goes too.

## SolidCraft 0.54.0 (2026-12-02, decision 119)

All of the above behave the same on 0.54.0. Two new spikes show what tangency-labs/solidcraft#24815's fix (#24906) changed:

| File | What it shows |
|---|---|
| `timeline-add-failing-fillet-deleted.json` | A fillet that fails, added with `timeline.add` (suppressed then switched on, or added switched on), **comes back with its `error`** and the run carries on. Once it is deleted, later features build and the run commits. |
| `timeline-add-failing-fillet-kept.json` | Left in the timeline, the failing feature makes the run refuse **when it commits** ("feature `F` fails"). |

So on 0.54.0 `features::add_feature_checked` is a real safe trial for any feature kind, as long as it goes through `timeline.add`. A feature command such as `solid.fillet` that SolidCraft refuses outright (`tiny-fillet-without-reduce-ends-run.json`) still ends the run, as does `config.preview` of a failing row.

`checkpoint-after-20-box-commands.json` and `checkpoint-after-20-timeline-adds.json` (0.54.0): a checkpoint taken before 20 feature commands, or 20 `timeline.add`s, can still be restored. SolidCraft keeps the last 16 checkpoints, but only those `edit.checkpoint` makes; restoring one uses it up (decision 123). The probe plugin's manifest now grants `edit.checkpoint` and `edit.restore_checkpoint`.
