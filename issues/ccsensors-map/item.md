---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: acceptably-dirty-gold
related: ['@ccsensors-1-spec']
labels:
- mod:ccsensors
- role:spec-writer
- step:1
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Spec map: overview, systems, registry, recipes, features.json

## Description

spec-writer, map mode: planning/mods/ccsensors.md (Overview, Systems list, registry, recipes, hazards, hooks) and planning/mods/ccsensors.features.json with every block, item and subsystem (no attributes yet), from the class outline and the registry classes only. The archive assets/tekkit/client/mods/ccSensors-client-MC125-B017pr1.zip is not decompiled yet: decompile it into assets/decompiled/ first (make help shows the target).

## Comments

### 2026-12-29T22:38:42Z · @spec-writer

[spec-writer] done: Map of ccSensors Build 017pr1: 2 blocks, 30 items, 0 entities, 23 recipes (21 shaped, 2 furnace), 3 live screens, 14 systems (13 features beyond the blocks). Main finding: mods/computercraft has no way for another mod's block to be a peripheral, which blocks the controller.
Files: planning/mods/ccsensors.md, planning/mods/ccsensors.features.json
Decompiled: assets/decompiled/ccSensors-client-MC125-B017pr1 (52 classes). No ccSensors server archive in assets/tekkit/mods. Lua, API and help files are loose in assets/tekkit/client/mods/ccSensors. fleet-parts gives 4 parts: block_entities (13 files), items (4), blocks (1), other (34: modules, network, api, mod class); it does not list the loose Lua files, so give those to `other`. contract-check: 64 problems, all missing content or missing attributes, as expected. fleet-tickets CHECK=1 fails only because no tickets exist yet. make fleet-inbox not run: it is left to the orchestrator. Open questions Q1-Q8 in section 11; person needed for Q3 (channel count), Q4 (range and target per sensor), Q7 (sensor smelts into 4 iron it never cost).

## Resolution

### 2026-12-29T22:38:42Z · @conductor

Map of ccSensors Build 017pr1: 2 blocks, 30 items, 0 entities, 23 recipes (21 shaped, 2 furnace), 3 live screens, 14 systems (13 features beyond the blocks). Main finding: mods/computercraft has no wa
