---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
---

# rustbm: a flying missile cannot be clicked, so the defuser never spends its 2000 J on one

## Description

## Comments

### 2026-12-28T20:21:13Z · @hook-engineer

[hook-engineer] done: Each missile display gets a minecraft:interaction body (tag icbm_missile_body, 1.0 by 1.0) summoned with it, teleported with it, and discarded on every display discard path; the defuser's existing charge already applies to the body click.
Files: mods/icbm/hooks/src/glue/movers.rs, mods/icbm/hooks/src/glue/missile.rs
HOOKS: 1.21-era ServerHost summon(dimension, "minecraft:interaction", pos, nbt{Tags, width, height}) -> entity teleport_to(host, pos, None) -> entity discard(host). Body id kept on Mover.body (serde skip); respawned in summon() so ensure() after load re-creates it; clear_leftovers removes stale bodies through is_shot (BODY_TAG added). body_entity checks the id is non-zero and the entity carries icbm_missile_body before acting. Discard paths: missile::remove, missile::emp, advance gone (Fate::Gone, explosions), advance landed; summon failure leaves no body. handheld.rs unchanged: defuse() already charges 2000 J and cancels for any entity, and planning/mods/icbm.md says missiles are not defused (only charged), so no missile branch was added. Hit size 1.0 from planning/mods/icbm.md hitbox line (setSize(1.0,1.0)), not from the port (none exists). GAPS: not built or run in game; width/height NBT on summon assumed to apply to interaction; body is centred at the display position, not its middle.

### 2026-12-28T20:38:24Z · @hook-engineer

[hook-engineer] partial: Body moving from minecraft:interaction to the mod's own type rustbm:missile_body: summon_body now uses it, but register() is not written, so the body does not spawn until it is.
Files: mods/icbm/hooks/src/glue/movers.rs, mods/icbm/hooks/src/glue/missile.rs
Left to do in movers.rs: (1) register(): r.declare_general_entity(BODY_PATH, GeneralEntityCategory::Misc, BODY_SIZE as f64 (change BODY_SIZE to f64), BODY_SIZE, GeneralSavePolicy::NoSave, true, 5, 1, 1, &[]) then r.set_general_entity_pickable(BODY_PATH, true); log errors. (2) BODY_SIZE is still f32 and unused by summon_body. (3) re-run bash scripts/qa/lint_hooks.sh rustbm. Findings: the SDK declaration has no pickable, gravity, AI or renderer field; pickable is set by set_general_entity_pickable (horizon-mod-vocab/src/parts/entity_types.rs:192); push_reaction is PushPull with no setter; collidable off by default. Click path: horizon-client/src/game/entities/pick_entity.rs:335 (general hit needs is_pickable); melee.rs:215-237 and native_player_attack.rs:186-193 call native_left_click_entity_event; use_item_hand.rs:57-74 is the right-click entity_interact. General targets are attackable (attack_checks.rs:74-94, _ => true), so a plain click without a cancelling Part may attack it; no immunity setter exists. Fallback armor_stand not used: the general path exists.

### 2026-12-28T21:04:06Z · @subagent

[subagent] partial: Root cause not proven by code reading; summon_body now logs the spawn refusal and the add_tag refusal instead of dropping them. Lint passes; no game run.
Files: mods/icbm/hooks/src/glue/movers.rs
{"HOOKS": "level_spawn_entity(General, rustbm:missile_body) -> summon_body (movers.rs ~563) -> entity_add_tag(icbm_missile_body); called from movers::summon for every MoverData::Missile (waiting and flying alike, missile.rs wait_on_pad/spawn).", "GAPS": ["horizon: entity_add_tag may return false for a GeneralSavePolicy::NoSave general entity (set_entity_tags in horizon/crates/horizon-client/src/game/administration/commands/data.rs ~1419 has no general-entity branch that was confirmed); if so the body is spawned untagged and the tag query finds 0. Needs a game run to confirm the log line 'rustbm:missile_body: icbm_missile_body not added'.", "horizon: level_spawn_general (horizon/crates/horizon-client/src/game/modding/native_level_spawning.rs ~79-100) returns None silently for an unloaded chunk, out-of-bounds pos, unknown kind or exhausted ids; the caller cannot tell which. The hook now logs it but the reason is not reported."], "CHECK": "make check-mods MOD=rustbm not run (lint only, per brief): bash scripts/qa/lint_hooks.sh rustbm pass"}

## Resolution

### 2026-12-28T20:21:13Z · @conductor

Each missile display gets a minecraft:interaction body (tag icbm_missile_body, 1.0 by 1.0) summoned with it, teleported with it, and discarded on every display discard path; the defuser's existing cha

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
