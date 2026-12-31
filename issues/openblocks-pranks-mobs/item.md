---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-prank-mobs
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luck-rolls', '@openblocks-enchantment-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Pranks on mobs: squid, mount, creepers

src/enchant/pranks/mobs.rs (pure): squid, false when the player rides a living entity; a squid at the player's x, feet y, z, named one of six names (uniform), and the player made to ride it. mount: creatures (mobs and animals, not creepers or squids) within 40 blocks each side, one at random; the player rides it; false when none. creepers: 15 creepers at x +-10 and z +-10 from the player, 5 to 10 blocks above the feet, with NBT powered 1b and ExplosionRadius 0b; always true. hooks/src/enchant/pranks/mobs.rs: the squid spawn (level_spawn_entity) and the ride (entity_start_riding or entity_mount), the mount (entity_mount), the creepers with summon and the NBT (no engine gap).  The prank's pure part is in its src file, its engine calls in its hooks file; the key, cost, weight, luck range, safe and silent flags are in src/enchant/choice.rs (enchant-luck-rolls): do not change them. The module lines of the enchant group's files are declared by the scaffold, not listed here. Done: cargo test passes for mobs.rs (the name table, the creature filter, the 15 offsets); hook tests for the ride and the creeper NBT pass; the level-3 scenarios of squid, mount and creepers pass.

Size: ~110k tokens.
Covers: flim_flam_squid, flim_flam_mount, flim_flam_creepers
Read first: spec Prank: squid (SquidFilmFlam), Prank: mount (MountFlimFlam), Prank: creepers (DummyCreepersFlimFlam)
Java: SquidFilmFlam, MountFlimFlam, DummyCreepersFlimFlam
Files: mods/openblocks/src/enchant/pranks/mobs.rs, mods/openblocks/hooks/src/enchant/pranks/mobs.rs

## Comments

### 2026-12-31T02:00:34Z · @domain-builder

[domain-builder] partial: Code of squid, mount, creepers is written and built; its scenarios are being played, none seen to pass yet.
Files: mods/openblocks/src/enchant/pranks/mobs.rs, mods/openblocks/hooks/src/enchant/pranks/mobs.rs, planning/mods/openblocks.contract/zz_pranks.json, mods/openblocks/hooks/src/lib.rs
STATUS: partial. TEST: cargo test (domain, enchant: 74 passed), hooks-cargo test (34 passed, 1 ignored). Build native-050b304-a4a3d933fc6f holds the source. Run pr1 (undrawn trial scenarios) was still going when this was written: no result is claimed. DEFERRED: game proof. CORE-NEEDS: none.

### 2026-12-31T02:08:25Z · @domain-builder

[domain-builder] done: squid, mount and creepers work and are proven in the game
Files: mods/openblocks/src/enchant/pranks/mobs.rs, mods/openblocks/hooks/src/enchant/pranks/mobs.rs, planning/mods/openblocks.contract/zz_pranks.json, mods/openblocks/hooks/src/lib.rs
STATUS: done. TEST: cargo test domain 823 passed; hooks-cargo test 34 passed, 1 ignored; clippy names nothing in the pranks; game build native-050b304-8c9e089c8b35. Trial scenarios are in zz_pranks.json. PLAYED: squid pr5 (sits, named, second refused, player not pushed), pr1 (drowns), pr3 (player dies), pr8 (pictures standing and walking); mount pr3, pr1, pr2 (seen, off with sneak); creepers pr3 (15, charged, radius 0, health 20 without resistance, floor whole); by bad luck pr4. The engine seats nobody on a player, so the squid is moved to the player's head each tick and set_passengers is sent to all who see it. NOT PROVEN: what a second player sees of the squid. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-31T02:08:25Z · @conductor

squid, mount and creepers work and are proven in the game
