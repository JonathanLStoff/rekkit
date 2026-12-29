---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:core-event-hooks
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-soul-2']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Event hooks: route the core events once

hooks/src/glue/mod.rs: the event dispatch for blood_magic. Core rules: onPlayerRespawnEvent (respawnWithDebuff gives Soul Fray for 6000 ticks at amplifier 0). Other events are forwarded once to their lane: onAnvilUpdateEvent (cancel when an input is bound armour, the armour lane's test), onTelepose (the teleposer blacklist), onLivingSpawnEvent (ward and veil boxes, ritual lane), onEntityDeath (demon spawn, demons lane). Custom-potion handlers are out of scope. Each handler checks the blood_magic namespace before it acts. Done: each event is routed once and the dispatch builds.

Size: ~120k tokens.
Covers: event_hooks
Read first: spec Event hooks (AlchemicalWizardryEventHooks, custom-potion logic left out)
Files: mods/blood_magic/hooks/src/glue/mod.rs

## Comments

### 2026-12-28T19:36:40Z · @hook-engineer

[hook-engineer] partial: Soul network wired in lib.rs (server_stopped, level_tick_post server-side, item_tooltip) and the respawn rule (Soul Fray) routed; anvil, telepose, living spawn and entity death lanes not added (no stubs).
Files: mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/hooks/src/glue/mod.rs
HOOKS: server_stopped -> glue::network::stopped; level_tick_post (HostSide::Server) -> glue::network::tick(host, event.level); item_tooltip -> glue::network::tooltip; player_respawned -> glue::player_respawned: host.effect_key("blood_magic:soul_fray"), host.player(event.player), host.living(player.entity()), living.add_effect(host, ActiveEffect::new(key, 6000, 0, false, true, true)), gated by RESPAWN_WITH_DEBUFF. config.rs has no respawn_with_debuff key yet, so RESPAWN_WITH_DEBUFF = true (original default) is a named constant. network module made pub(crate) so lib.rs can reach it. Clippy (rekkit-blood-magic-hooks) builds with no errors; rustfmt --check clean. Make check-mods/agent-gate not run (no game/test runs per brief; check-mods not executed in this session). Pending lanes, exact hooks to add: anvil -> anvil_update(&self, host: HostSide, event: &mut AnvilUpdateEvent<'_>) -> Flow (cancel when either input is BoundArmour); teleposer blacklist -> telepose hook (name not found by grep in horizon-mod-api/src; look up in horizon-mod-vocab/src/hooks); living spawn -> check_spawn-style hook (not found by name; look up in horizon-mod-vocab/src/hooks for the CheckSpawn/living spawn hook); entity death -> living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow (demon spawn / demons lanes).

## Resolution

### 2026-12-28T19:38:05Z · @conductor

Soul network and respawn rule wired. Anvil goes with armour (anvil_update), entity death with demons (living_death), telepose is the mod's own event (teleposer lane), living spawn with the ward rituals (hook name to look up in horizon-mod-vocab/src/hooks). Not run in game.
