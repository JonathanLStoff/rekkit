---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:blocks-wiring
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Hooks crate: module stubs and the hooks lib.rs hands on

The hooks crate's frame as in 'Crate layout': lib.rs declares the ten modules, calls each one's register(r), and hands the eight game-wide hooks (living_death, anvil_update, finalize_spawn, block_animate_tick, register_special_model_renderer, register_configs, config_loading, config_reloading) to a function of the same name in the module named there. Create the ten module files as stubs (a doc comment, an empty register, the empty hook function where one is listed), so the tickets that own them never edit lib.rs. Signatures: make hook-show NAME=<hook>, and mods/inrustrialcraft_2/hooks/src/lib.rs for the shape. A stub must change nothing: no cancel, no result. Every ticket that edits a file in hooks/src comes after this one. Done: the hooks crate builds without warnings and make check-mods MOD=oxidized_shards is clean.

Size: ~70k tokens.
Read first: spec Crate layout
Files: mods/oxidized_shards/hooks/src/lib.rs

## Comments

### 2026-12-28T16:45:21Z · @hook-engineer

[hook-engineer] done: The hooks crate's frame is in place: ten stub modules, their register calls and the eight game-wide hooks handed on; it builds without warnings.
Files: mods/oxidized_shards/hooks/src/lib.rs, mods/oxidized_shards/hooks/src/cage.rs, mods/oxidized_shards/hooks/src/cage_look.rs, mods/oxidized_shards/hooks/src/collection.rs, mods/oxidized_shards/hooks/src/crystal.rs, mods/oxidized_shards/hooks/src/forge.rs, mods/oxidized_shards/hooks/src/forge_glyphs.rs, mods/oxidized_shards/hooks/src/forge_screen.rs, mods/oxidized_shards/hooks/src/settings.rs, mods/oxidized_shards/hooks/src/shard.rs, mods/oxidized_shards/hooks/src/spawned_mobs.rs
STATUS: done
HOOKS (all stubs: no cancel, no result): living_death -> collection; anvil_update -> shard; finalize_spawn -> spawned_mobs (its host is the read-only &dyn Host); block_animate_tick -> forge_glyphs; register_special_model_renderer -> crystal; register_configs, config_loading, config_reloading -> settings (host is HostSide). Hooks::register calls register(r) of all ten modules.
GAPS: none in horizon
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo MOD=oxidized_shards CMD="clippy --all-targets -- -D warnings" pass; fmt --check pass. Not run in the game.
For the next tickets: the stubs have no namespace check yet; each module's ticket adds it with its behaviour. Compile with make hooks-cargo: check-mods and agent-gate both passed here while the crate did not compile.

## Resolution

### 2026-12-28T16:45:22Z · @conductor

The hooks crate's frame is in place: ten stub modules, their register calls and the eight game-wide hooks handed on; it builds without warnings.
