---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: compact-solars
labels:
- mod:compact_solars
- step:2
- story
blocked_by: ['@compact-solars-1']
closed: 2026-12-30
---

# compact_solrust: 2 Scaffold

## Description

## Comments

### 2026-12-30T14:51:14Z · @scaffolder

[scaffolder] done: Skeleton of compact_solrust: rules crate, empty mod_api hooks crate, content for the three arrays and three hats; compiles and passes clippy and check-mods; only the 21 missing-texture contract problems are left.
Files: mods/compact_solars/.gitignore, mods/compact_solars/Cargo.lock, mods/compact_solars/Cargo.toml, mods/compact_solars/LICENSE.txt, mods/compact_solars/README.md, mods/compact_solars/asset-map.json, mods/compact_solars/content/assets/compact_solars/blockstates/high_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/blockstates/low_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/blockstates/medium_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/equipment/hv_solar_hat.json, mods/compact_solars/content/assets/compact_solars/equipment/lv_solar_hat.json, mods/compact_solars/content/assets/compact_solars/equipment/mv_solar_hat.json, mods/compact_solars/content/assets/compact_solars/items/high_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/items/hv_solar_hat.json, mods/compact_solars/content/assets/compact_solars/items/low_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/items/lv_solar_hat.json, mods/compact_solars/content/assets/compact_solars/items/medium_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/items/mv_solar_hat.json, mods/compact_solars/content/assets/compact_solars/lang/en_us.json, mods/compact_solars/content/assets/compact_solars/models/block/high_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/models/block/low_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/models/block/medium_voltage_solar_array.json, mods/compact_solars/content/assets/compact_solars/models/item/hv_solar_hat.json, mods/compact_solars/content/assets/compact_solars/models/item/lv_solar_hat.json, mods/compact_solars/content/assets/compact_solars/models/item/mv_solar_hat.json, mods/compact_solars/content/data/compact_solars/horizon/block/high_voltage_solar_array.json, mods/compact_solars/content/data/compact_solars/horizon/block/low_voltage_solar_array.json, mods/compact_solars/content/data/compact_solars/horizon/block/medium_voltage_solar_array.json, mods/compact_solars/content/data/compact_solars/horizon/creative_tab/compact_solars.json, mods/compact_solars/content/data/compact_solars/horizon/item/hv_solar_hat.json, mods/compact_solars/content/data/compact_solars/horizon/item/lv_solar_hat.json, mods/compact_solars/content/data/compact_solars/horizon/item/mv_solar_hat.json, mods/compact_solars/content/data/compact_solars/loot_table/blocks/high_voltage_solar_array.json, mods/compact_solars/content/data/compact_solars/loot_table/blocks/low_voltage_solar_array.json, mods/compact_solars/content/data/compact_solars/loot_table/blocks/medium_voltage_solar_array.json, mods/compact_solars/content/data/minecraft/tags/block/mineable/pickaxe.json, mods/compact_solars/content/horizon-mod.toml, mods/compact_solars/hooks/Cargo.lock, mods/compact_solars/hooks/Cargo.toml, mods/compact_solars/hooks/src/lib.rs, mods/compact_solars/horizon-registry.toml, mods/compact_solars/src/lib.rs
STATUS: done
CHECK: hooks_cargo check 0; hooks_cargo clippy --all-targets -D warnings 0; cargo fmt --check (both crates) 0; check-mods 0; contract-check 2 (21 problems, all 'has no texture file', all for asset-smith).
NOT RUN: cargo test (named in the brief; the lead said no test suite, and the mod has no tests or tests/ folder), native_build, any game.
DECISIONS: licence GPL-3.0-only with LICENSE.txt and link; arrays use the iron_block template with stone sounds, requires_tool and push_reaction IMMOVEABLE (pistons do not move machines); hats are non-armour equippables like IC2's helmets, with enchantable 1; the worn textures are named compact_solrust:{lv,mv,hv}_solar_hat, one equipment asset each.
inrustrialcraft_2: like charging_rustbench, nothing in the manifest names the dependency; that mod checks ctx.mods().ids() in register and guards recipes with neoforge:mod_loaded.
LEFT FOR THE CODE STEP: block entity, container, menu and screen (none is declared, so no stock grid opens), wrench, EU capability, scale_factor, hats. src/lib.rs has array(id) and hat(id) -> Option<Voltage>, which refuse other namespaces.
LEFT FOR CONTENT AND ART: six recipes; block faces, item sprites, screen, and the worn textures textures/entity/equipment/humanoid/{lv,mv,hv}_solar_hat.png (64x32), whose absence contract-check does not report.
No shared-crate or engine request.

### 2026-12-30T14:52:26Z · @conductor

New tickets

## Resolution

### 2026-12-30T14:51:14Z · @conductor

Skeleton of compact_solrust: rules crate, empty mod_api hooks crate, content for the three arrays and three hats; compiles and passes clippy and check-mods; only the 21 missing-texture contract problem

## Reopen Notes — 2026-12-30

_Add rationale for reopening here._
