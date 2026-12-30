---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:1
closed: 2026-12-28
closed_by: conductor
---

# rustbm spec slice: carriers

Part mode on the slice carriers: files in target/fleet/parts/icbm_slices/carriers.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:01:21Z · @spec-writer

[spec-writer] partial: Carriers slice written: ZhaPin base and 32-id registry table, explosive block and S-mine, lit explosive, blast entity, grenades, explosive minecarts, ban check and damage; 43 tickets; one ordering conflict open with blasts_basic-explosive-core.
Files: planning/mods/icbm.parts/carriers.md, planning/mods/icbm.parts/carriers.features.json, planning/mods/icbm.tickets/carriers.json
Counts: 23 blocks (22 <kind>_explosives + s_mine), 20 items (7 grenades, 13 minecarts), 4 entities (explosive, blast, grenade, explosive_minecart), 3 features, 43 tickets (34 test-smith contract tickets, 8 builders and content, about 1.5M tokens). Depends on blasts_basic-explosive-core (ordering open: it and carriers-registry both edit mods/icbm/src/explosive.rs; registry should come first, not set in the blasts ticket). Other slices: none read. Unread or unsure: getRadius and getEnergy per kind (kind classes, blasts), per-kind fuse (kind classes), render classes, recipes (registry slice), ZhaPinPacketGuanLi, vanilla method names marked unsure in the md. Not ported as kinds: ids 26-31 (emp wave, emp signal, conflagration, decayLand, mutateLiving, endothermic2) have no decided id and duplicate names; config default ItemID15 3911 collides with ItemID12. Layout gap: no src file for grenade, cart or blast entity; all put in mods/icbm/src/explosive.rs.

### 2026-12-28T08:19:23Z · @spec-writer

[spec-writer] done: Carriers correction pass: unsure names resolved from names.tsv, blasts_big open questions answered into their sections, 23-row kinds table, protection flags section, protection.rs added to carriers-registry.
Files: planning/mods/icbm.parts/carriers.md, planning/mods/icbm.parts/blasts_big.md, planning/mods/icbm.tickets/carriers.json
carriers.features.json had no unsure marks, unchanged. JSON validated. Corrections: endothermic getRadius is 40 (field radius 5 drives blocks), ExTaiYang2 50, antimatter 40 and energy 1000000; shiBaoHu flags are RustBMFlags ban_icbm/explosive/grenade/missile/minecart plus per-kind ban_<name>. fleet-tickets CHECK reports one problem outside this slice: sentry_platform-screens and sentry_turrets-ammo both edit mods/icbm/hooks/src/glue/sentry/ammo.rs with no order. Open question left in blasts_big: shiBaoHu tick check, entity flags readSpawnData, getBlockMaterial isSolid, init bodies.

## Resolution

### 2026-12-28T08:19:23Z · @conductor

Carriers correction pass: unsure names resolved from names.tsv, blasts_big open questions answered into their sections, 23-row kinds table, protection flags section, protection.rs added to carriers-re
