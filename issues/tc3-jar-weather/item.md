---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-java-config']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: jars wobble when hit, the Weather event ends in rain, cluster experience

# thaumrust_3: jars wobble when hit; the major Weather event ends in rain; unused jar code

1. **Jars.** `BlockJar#addBlockHitEffects:90-124`: a player who hits a warded jar or a brain in a jar while it stands still makes it wobble (a right-click wobbles and rings the brain jar only, which is done). Port it for both; `src/warded_jar.rs` has `Wobbles`, now unused: use it or remove it.
2. **Major Weather/Power flux event.** `hooks/src/glue/flux_events.rs:360-374` starts a thunderstorm of 3600 to 15599 ticks. `AuraManager:624-631` sets rain for 12000 to 23999 ticks, the thunder timer to 1 and thundering to true; vanilla 1.4.7 counts that timer down to 0 on the next tick and turns thunder off again. So: plain rain of 12000 to 23999 ticks, with the thunder message and what else the Java does there.
3. **Clusters in a plain furnace.** 1.4.7's furnace gives the whole stack's size in experience when an ingredient's value is 1 or more (SlotFurnace: one per item taken out), so a cluster's 2 ingots give 2. `src/recipes/bonus.rs:176` (tin, silver, lead) says 1: make it 2.0, keep the infernal furnace's amount as it is.

Acceptance: unit tests for the rain's length and flags and for the experience; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue, mods/thaumrust_3/src/warded_jar.rs, mods/thaumrust_3/src/recipes/bonus.rs

## Comments

### 2026-12-28T21:32:03Z · @hook-engineer

[hook-engineer] done: Hitting a warded jar or brain jar that stands still makes it wobble; the major Weather/Power event is plain rain of 12000 to 23999 ticks with the thunder message; cluster experience was already 2.0 and now has a test.
Files: mods/thaumrust_3/src/warded_jar.rs, mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/hooks/src/glue/flux_events.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_essentia.rs
STATUS: done
HOOKS: BlockPart::add_hit_effects (client, on the two jar blocks) -> BlockJar#addBlockHitEffects: wobble if still, and no mining crumbs, since the original returns true. BlockEntityPart::block_entity_client_tick on the warded jar -> its tilt decays by a degree a tick; block_entity_submit draws it. start_rain -> always 12000 + 0..11999 ticks, thunder false, for both events.
GAPS: one, see follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked passes in the mod and its hooks.
Not tested: the wobble was not seen in a running game; the wiring of add_hit_effects to the jars has no test, only the Wobbles logic has. The brain jar's stands-still check in the hook has no unit test (src/brain_jar.rs is not in this ticket's paths).
Experience: src/recipes/bonus.rs and the metals' recipe files already said 2.0 when this ticket began, so only an assertion was added. The infernal furnace is untouched: points() gives one point an item at a worth of 1 or more, so still 2 for a cluster.
Rain: set_weather gives the thunder timer the rain's length, as for the moderate event and /weather rain; the original's thunder timer was drawn anew.

## Resolution

### 2026-12-28T21:32:03Z · @conductor

Hitting a warded jar or brain jar that stands still makes it wobble; the major Weather/Power event is plain rain of 12000 to 23999 ticks with the thunder message; cluster experience was already 2.0 an
