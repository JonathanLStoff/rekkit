---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod
labels:
- mod:balkons_weaponmod
- role:spec-writer
- step:1
- ticket
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Spec part: entities

## Description

spec-writer, part mode. Part list: target/fleet/parts/balkons_weaponmod/entities.txt (assets/decompiled/WeaponMod, 11 files, 1,489 lines). Writes planning/mods/balkons_weaponmod.tickets/entities.json and its sections of the spec.

## Comments

### 2026-12-29T22:41:17Z · @spec-writer

[spec-writer] done: Entities part written: 12 entities registered, 12 outlined with attributes; 17 tickets (2440k tokens).
Files: planning/mods/balkons_weaponmod.parts/entities.md, planning/mods/balkons_weaponmod.parts/entities.features.json, planning/mods/balkons_weaponmod.tickets/entities.json
REGISTRY: entities registered 12, outlined 12. TICKETS: 17, 2440k tokens: entities-tests-shots-a, entities-tests-shots-b, entities-tests-thrown-a, entities-tests-thrown-b, entities-tests-placed-a, entities-tests-placed-b, entities-rules, entities-base, entities-textures, entities-shots, entities-thrown, entities-flail, entities-dynamite, entities-cannon, entities-cannon-ride, entities-dummy, entities-models. Depends on no key in other parts; needs the crate scaffolded first. CHECK=1: 0 problems in this part's lines; its 59 are items and features of the items and other passes. HIDDEN BY THAT CHECK: the items javelin, crossbow_bolt, dynamite, cannon, cannon_ball, training_dummy and the features cannon, dynamite, training_dummy share an id with an entity, so it counts them as covered; the items pass must still write tickets for them, and share their contract files with entities-tests-*. The cannon and dummy entity, models, renderers and WM_Explosion/WM_PhysHelper (listed in other.txt) are written up here. Not read: the caller side of every shot (gun spread, blowgun and javelin draw, held dynamite's fuse, who uses knockBack): items pass. The decompiled folder of the server jar exists now, though the spec still says it does not (Overview, Q3). HOOKS: general entities, entity parts with state, synced attachments, register_entity_renderers, attack_entity, entity_interact, projectile_impact, explosion_detonate, player_input, level_explode; signatures read, nothing run. CORE: util::XorShift64. OPEN: Q-E1 vanilla spear and crossbow beside Balkon's; Q-E2 hidden seat for the cannon's rider; Q-E3 lightning always breaks the cannon instead of powering it, kept; Q-E4 a player's hit never wears the dummy down, kept. Paths use mods/balkons_weaponmod; planning/mod-names.json gives the new id ferris_weaponry, so the rename has to cover the tickets.

## Resolution

### 2026-12-29T22:41:17Z · @conductor

Entities part written: 12 entities registered, 12 outlined with attributes; 17 tickets (2440k tokens).
