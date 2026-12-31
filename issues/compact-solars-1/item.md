---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: compact-solars
labels:
- mod:compact_solars
- step:1
- story
closed: 2026-12-30
closed_by: conductor
---

# compact_solrust: 1 Spec

## Description

## Comments

### 2026-12-30T14:47:53Z · @spec-writer

[spec-writer] done: Outline, features, six contracts (87 scenarios) and 8 tickets for Compact SolRust, merged from 4.0.3.29 (1.4.7) and 2.3.2.10 (1.2.5).
Files: planning/mods/compact_solars.md, planning/mods/compact_solars.features.json, planning/mods/compact_solars.tickets/solar.json, planning/mods/compact_solars.contract/high_voltage_solar_array.json, planning/mods/compact_solars.contract/hv_solar_hat.json, planning/mods/compact_solars.contract/low_voltage_solar_array.json, planning/mods/compact_solars.contract/lv_solar_hat.json, planning/mods/compact_solars.contract/medium_voltage_solar_array.json, planning/mods/compact_solars.contract/mv_solar_hat.json
REGISTRY: 3 blocks, 3 items (solar hats, 1.4.7 only), 6 recipes, 1 GUI shared by the three arrays, 1 setting. TICKETS: 8, 740k tokens. CORE: rekkit_hooks::eu (EuTile, give, EU_ITEM), eu_machine::wrench, rekkit_core::side; nothing missing, no engine request. DECISIONS: sun, sky and weather checked every tick instead of once in 65 (policy 14); works under glass by day; dry biome = the biomes without rain today; charge slot takes one electric item of the array's tier or below; shift-click reaches the slot; sneaking click never opens the screen (as the original); one shared packet a tick over six sides by one eu::give call a side; scaleFactor kept as general.scale_factor, default 1; hats keep their nausea. LICENCE: GPL v3 by the upstream readme (github.com/cpw/compactsolars), the archives hold no licence file. CHECKS: fleet-tickets CHECK=1 clean; contract-check only reports the six entries as not in the port yet. NOT DONE: no scenario was played (no port yet); contract_b is left to the independent test-smith; mining without a pickaxe is in the outline without a scenario.

## Resolution

### 2026-12-30T14:47:53Z · @conductor

Outline, features, six contracts (87 scenarios) and 8 tickets for Compact SolRust, merged from 4.0.3.29 (1.4.7) and 2.3.2.10 (1.2.5).
