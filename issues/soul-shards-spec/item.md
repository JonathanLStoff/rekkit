---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards
labels:
- step:1
- mod:oxidized_shards
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: spec part entities

## Description

## Comments

### 2026-12-28T15:03:02Z · @spec-writer

[spec-writer] done: oxidized_shards entities part: 3 registered, 5 outlined, 6 tickets; cage mark and hook replacements settled
Files: planning/mods/oxidized_shards.parts/entities.md, planning/mods/oxidized_shards.parts/entities.features.json, planning/mods/oxidized_shards.tickets/entities.json
STATUS: done
SPEC: planning/mods/oxidized_shards.parts/entities.md (6 headings)
REGISTERED / OUTLINED: entities 3 registered (SoulShards#init), 5 outlined: the 3, plus the special forms spawned_wither_skeleton and spawned_zombie_villager. Files listed 3, written up 3. Plus 1 feature, cage_mark.
TICKETS: 6 tickets, 490k tokens (entities-tests-a, -tests-b, -types, -loot, -tags, -cage-mobs). fleet-tickets CHECK=1: no problem in this part; the 20 left are blocks, items and features of parts not written yet.
KEYS NEEDED FROM OTHER PARTS (names not known yet): entities-cage-mobs needs the ticket that creates the crate and hooks/src/lib.rs; the cage's spawning ticket and the soul collection ticket must be after entities-cage-mobs.
MARK: AttachmentType<bool> oxidized_shards:mobcage with a codec, set on the handle level_spawn_mob returns, read with has() in living_death. Saved with the mob. Read from Horizon's docs and declarations, not run.
HOOKS: dropFewItems -> loot table; initCreature -> the template's finalization, plus finalize_spawn (group Zombie, baby false) for the zombies; special flag -> two more entity types; constructors and registerModEntity -> entity type files.
CORRECTIONS TO THE MAP: 3.4's numbers hold. Added: Looting adds up to 1 rod a level; a normal cage skeleton is never a wither skeleton in the Nether; the zombies are never babies nor villagers by chance. 2.6 'same mob' is by class: for blaze, skeleton and zombie only cage-made ones count, special and normal together. Section 6 says 3 entities: the port has 5.
HORIZON FINDINGS: (1) hook-find has no host call that asks a mob's own spawn rules (Mob.checkSpawnRules, getCanSpawnHere of tiers 1 to 4); mob_spawn_position_check is a hook that Horizon calls, not one a mod can ask. The block_entities part has to settle it. (2) An entity type file cannot set tracking (original 160 blocks, every 5 ticks). (3) A conversion copies the mark, unlike the original; accepted in the spec.
TOOLING: (1) in this worktree horizon/ is an empty folder: hook-find and hook-show work, but the docs that tickets name (horizon/docs/...) are only in the main checkout, same commit 241c96ae; agents in the worktree need the submodule. (2) spec-show SECTION="8" also matches 2.8, and "9" matches 2.9. (3) both spec-writers of this round share one bead id, so they share one progress file and maybe one inbox file.
CORE: none. OPEN: 1 (the keys above).

## Resolution

### 2026-12-28T15:03:03Z · @conductor

oxidized_shards entities part: 3 registered, 5 outlined, 6 tickets; cage mark and hook replacements settled
