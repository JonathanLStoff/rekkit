---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: balkons-weaponmod-3-2
labels:
- key:entities-dummy
- mod:balkons_weaponmod
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@balkons-weaponmod-cannon', '@balkons-weaponmod-contracts-5', '@balkons-weaponmod-contracts-6']
closed: 2026-12-29
closed_by: conductor
---

# balkons_weaponmod: Training dummy

The dummy on dummy.rs of the domain crate, with cannon.rs's hit sources: rock, sound, wear only without an attacker, slow or scatter our projectiles, taken down by right-click, falls, clears snow; durability saved; `place_dummy` for the items pass. Done: the dummy's scenarios pass.

Size: ~110k tokens.
Covers: training_dummy
Read first: spec Training dummy entity, Entities on Horizon
Java: WM_EntityDummy#a, WM_EntityDummy#c
Files: mods/balkons_weaponmod/hooks/src/entities/dummy.rs

## Comments

### 2026-12-30T03:39:32Z · @hook-engineer

[hook-engineer] done: Training dummy wired on the domain crate's Dummy: own tick (straight fall, double-counted fall damage, void removal, snow clearing, fire and lava at its corner cells, pushing creatures), hits by player melee, own projectiles, explosions and lightning, saved durability, taken down by right-click, 0 to 7 leather when broken. Never run in the game.
Files: mods/balkons_weaponmod/hooks/src/entities/dummy.rs, mods/balkons_weaponmod/hooks/src/entities/cannon.rs, mods/balkons_weaponmod/hooks/src/entities/projectile.rs, mods/balkons_weaponmod/hooks/src/lib.rs
API: dummy::place_dummy(host, level, foot, yaw) for the items pass; dummy::struck(host, entity, amount, attacker) -> true when it broke; new dummy::shot(host, entity, amount, &mut vel) for this mod's projectiles (a dispenser's shot has no shooter, so struck would have worn the dummy); dummy::Look (is cannon::Look: yaw, hit_at, rock_side, damage; powered always false) via Look::of(&values) for the renderer. cannon.rs: travel takes &mut Fall, show takes powered and the rock, helpers pub, drop_item and in_void split out, the dummy registered for the look. projectile.rs: hurt passes the shot's motion. lib.rs: entity_interact forwards. The ticket text said attackers other than a player wear the dummy: the Java (both versions), the spec and the domain crate say no attacker of any kind does; followed those. Cannot reach the dummy (known engine gaps): mob melee, vanilla projectiles, /damage, any other damage dealt to the entity. Explosions always count as without an attacker. Afterburn once it has left a fire is not modelled. contract-check 51 (unchanged, items missing); clippy, check-mods, agent-gate pass.

## Resolution

### 2026-12-30T03:39:32Z · @conductor

Training dummy wired on the domain crate's Dummy: own tick (straight fall, double-counted fall damage, void removal, snow clearing, fire and lava at its corner cells, pushing creatures), hits by playe
