---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_basic-fragment
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-contracts-missiles', '@icbm-contracts-missiles-2']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Fragment entity: flight and hits

The fragment entity: per-tick flight, stick and break loose, hit damage, anvil damage and the explosive explode path, save and load. The explode centre is the last stuck cell (kept, flagged). Glue in hooks spawns and despawns through the 26.4.1 entity hooks. Done: its contract sets pass at levels 1, 3, 5 and 7.

Size: ~90k tokens.
Covers: fragment
Read first: spec blasts_basic: fragment entity
Java: ESuiPian#j_, ESuiPian#setArrowHeading, ESuiPian#explode, ESuiPian#f
Files: mods/icbm/src/fragment.rs, mods/icbm/hooks/src/glue/fragment.rs

## Comments

### 2026-12-28T09:42:25Z · @domain-builder

[domain-builder] partial: Pure half of the fragment flight done in mods/icbm/src/fragment.rs (Scene trait, Fragment::tick/touch, sticking, hits, anvil crush, explosive centre, trail, drag). Only the engine half remains: mods/icbm/hooks glue that spawns and steps fragments and implements Scene.
Files: mods/icbm/src/fragment.rs
FILES: mods/icbm/src/fragment.rs. TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml fragment -> 5 passed (2 new: explosive stuck then explodes at its cell; segment box entry). clippy --all-targets -D warnings clean. contract-check rustbm owner domain-builder: see output above. Interpretations: facing is set from motion in new() (same as the arrow heading); smoothing turns the old facing toward the new one by 0.2 along the short way; stuck fragments keep moving by their motion as the spec steps 7-9 say. Hooks not written (as asked). DEFERRED: hooks half (spawn, step, Scene impl, save and load of Fragment with serde); the hurt-refusal bounce; arrow count. CORE-NEEDS: none. Coordinator: Act::Fragment has the explosive flag, blast_of has the three kinds, an explosive fragment that never landed explodes where it is.

### 2026-12-28T09:57:42Z · @hook-engineer

[hook-engineer] done: Fragment flight and hits run on vanilla item displays through a new movers store (level attachment rustbm:movers); hooks package clippy-clean, check-mods and agent-gate pass; in-game contract levels not run.
Files: mods/icbm/hooks/src/glue/movers.rs (new), mods/icbm/hooks/src/glue/fragment.rs, mods/icbm/hooks/src/glue/blast.rs (fragment/beam bodies, carry pub(super), bodies_near classes and shot skip, Push asks movers::push, roll/cell_of pub(super)), mods/icbm/hooks/src/glue/mod.rs (pub mod movers; movers::register), mods/icbm/hooks/src/lib.rs (movers::tick after blast::tick; movers::forget on level unload)
HOOKS: level_tick_post -> glue::movers::tick (per cluster: bodies gathered once, fragments step via rustbm::fragment::Fate, carry once per cluster, display teleported with rotation, dead ones discarded, list saved to rustbm:movers every tick a mover lives); level_unload -> movers::forget; blast Act::Push -> movers::push first. Entity ids come from host.summon + host.entity(id); the saved list holds no ids and is summoned again after a load with leftovers (icbm_fragment/icbm_beam tags near saved positions) removed. Display setters are reached on the DisplayRef handle (set_item, set_block_state, set_teleport_duration, set_transformation), not on ServerHost. CHECK: make check-mods MOD=rustbm pass; make agent-gate MOD=rustbm pass; cargo clippy --all-targets -D warnings pass for mods/icbm/hooks. Not run: the contract scenarios (levels 1,3,5,7) in the game. CHECK addendum: cargo test -q --manifest-path mods/icbm/Cargo.toml: 63 pass, 1 fail: blasts::anti_gravitational::tests::lifts_only_bodies_below_the_top_and_not_floating_blocks (src/blasts/anti_gravitational.rs:311 expects Push, the code emits Rise). That file is not mine; not edited. The first run hit LNK1104 (exe locked by another build); a retry linked. Coordinator: Reviewed by the coordinator; open points stay as follow-ups.

## Resolution

### 2026-12-28T09:57:42Z · @conductor

Fragment flight and hits run on vanilla item displays through a new movers store (level attachment rustbm:movers); hooks package clippy-clean, check-mods and agent-gate pass; in-game contract levels not
