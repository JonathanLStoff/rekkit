---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
epic: thaumcraft-3
labels:
- step:1
- horizon
---

# horizon: baseline run logs 6 WARN lines with no mods (missing @invariant, ambient_entity_effect)

`make fleet-start` runs Horizon alone (no mods) at 241c96ae1f61 and the harness counts 6 of its own log lines as errors, so `horizon_baseline` fails:

- `Horizon: ignoring minecraft:ambient_entity_effect: no such vanilla particle in this version`
- `[wgpu_core::validation] Vertex shader with entry point vs_sunrise_depth / vs_sky / vs_stars outputs a @builtin(position) without the @invariant attribute and is used in a pipeline with Equal ...`

No mod causes these. Report: target/e2e-report/horizon_baseline, target/horizon-status.json. Either Horizon fixes them or a person adds them to planning/harness-allowed-warnings.txt.
