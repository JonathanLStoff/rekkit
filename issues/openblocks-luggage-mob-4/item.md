---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:luggage-hooks
- mod:openblocks
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@openblocks-luggage-item', '@openblocks-luggage-item-2', '@openblocks-luggage-item-3', '@openblocks-luggage-mob', '@openblocks-luggage-item-4']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: luggage mob and drop: native hooks (damage, persistence, lightning, click, drop, step)

Each hook checks the openblocks namespace first. damage.rs: living_incoming_damage cancels every damage to the luggage mob; persistence required is set when it joins (mob_set_persistence_required). lightning.rs: entity_struck_by_lightning sets the special form (once per strike) and cancels the bolt's hit. interact.rs: entity_interact (both sides) returns unhandled for a name tag, else the plain or sneak click as the mob's code does. drop.rs: a luggage item with a tag gets the invulnerable flag (entity_set_invulnerable); the expiry extension cannot be written (item_expire listens only): file the gap as a horizon follow-up, do not fake it. footstep.rs: entity_footstep on the client plays openblocks:luggage.walk at 0.3 volume, pitch 0.7 to 1.2, in place of the vanilla step. Gaps, file as horizon follow-ups: item expiry cancel or extend; item join hook; a host call to set a tameable's owner. Done: make contract-check clean for luggage_drop_protection and luggage_special_form; their L3 scenarios pass where the engine allows; the three gaps are in the follow-ups.

Size: ~110k tokens.
Covers: luggage_mob, luggage_drop, luggage_special_form, luggage_sneak_pickup
Read first: spec luggage_mob: shape, speed, owner, luggage_mob: special form, Drop handler (`LuggageDropHandler`, only when the item exists), luggage_mob: plain click (screen) and sneak click (pick up)
Java: LuggageDropHandler:12-33, EntityLuggage#func_70085_c
Files: mods/openblocks/hooks/src/luggage/damage.rs, mods/openblocks/hooks/src/luggage/drop.rs, mods/openblocks/hooks/src/luggage/lightning.rs, mods/openblocks/hooks/src/luggage/interact.rs, mods/openblocks/hooks/src/luggage/footstep.rs

## Comments

### 2026-12-30T16:57:46Z · @hook-engineer

[hook-engineer] done: Hooks: harmless, lightning, clicks, drop protection, steps.
Files: mods/openblocks/hooks/src/luggage/damage.rs, mods/openblocks/hooks/src/luggage/lightning.rs, mods/openblocks/hooks/src/luggage/interact.rs, mods/openblocks/hooks/src/luggage/drop.rs, mods/openblocks/hooks/src/luggage/footstep.rs, mods/openblocks/hooks/src/luggage/mod.rs, mods/openblocks/hooks/src/lib.rs
Unit tests: cargo test luggage 22 passed (domain), hooks 4 passed; clippy has nothing for these files; check-mods OK. Runs lug9-lug13 are on one build (no failures except the middle click, fixed after it); lug14 is on the last build. Passed: both drop scenarios (lug9), lightning (lug12), lightning while the 27-slot screen is open loses nothing (lug6, lug13). The three gaps the ticket expected are none: expiry is stopped with Age -32768, entity_join_level sees the item, the owner goes in with summon. Damage is refused in entity_invulnerability_check, not living_incoming_damage. NOT PROVEN: sounds, the runs have no audio: the steps play on the server by walked distance.

## Resolution

### 2026-12-30T16:57:46Z · @conductor

Hooks: harmless, lightning, clicks, drop protection, steps.
