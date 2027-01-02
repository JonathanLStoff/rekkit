---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-30
closed_by: conductor
---

# thaumrust_3: ThaumRust 3: the brain in a jar does not turn to players, and other client code that asks for a player the server's way

# thaumrust_3: ThaumRust 3: the brain in a jar does not turn to players, and other client code that asks for a player the server's way

The brain in a jar never turns to look at a player, because it looks for players with a call that answers None on a client.

`LivingRef::player(host)` answers None on a client. tc3-trade-click found this for the Wand of Equal Trade and fixed it in mods/thaumrust_3/hooks/src/glue/items/world_wands.rs (held_trade_wand now takes the EntityRef).

1. mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, `sees` (about line 150 to 175) runs on the client and uses `host.living(entity)?.player(host)?`. Make it find players there: the local player and other players, spectators left out as now if the client can tell (the local player at least). The brain turns to a player within 6 blocks, or to an orb first when it is not full.
2. Look through every other place in mods/thaumrust_3/hooks/src that runs on a client (functions given a ClientHost or a HostSide, drawing, client ticks, HUD layers) for calls that answer None or false on a client: `LivingRef::player`, and the like. `grep -rn "\.player(" ` is enough to start; ServerHost callers are fine. Fix what is wrong. List in the report each one you checked.
3. Put the choice of who is looked at in a small function that a unit test can call, with a test.
4. Add one scenario to planning/mods/thaumrust_3.contract/brain_in_a_jar.json: a brain in a jar photographed from one spot; then the player stands on another side (or the photo is of the brain's face from two sides) and the brain's face is again turned to them. If a photo check cannot tell it apart safely, say so in the report instead of adding a weak one. The brain bobs, so compare a region with a margin.

You cannot run the native build in your session (it needs an approval): do not try it. The conductor builds and plays. No comments in code.

Acceptance:
- [ ] make check-mods MOD=thaumrust_3 and make agent-gate MOD=thaumrust_3 pass, hooks clippy -D warnings clean, hooks tests pass
- [ ] contract-check passes

## Comments

### 2026-12-30T08:45:40Z · @hook-engineer

[hook-engineer] done: The brain in a jar now finds players on the client and turns to them; the audit also found and fixed hurt golems never showing cracks. No photo scenario added: it could not be made safe unplayed. Not yet built or played.
Files: mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/render.rs
STATUS: done, except ticket item 4: no scenario was added (reason below). Not built or played.
HOOKS:
- JarEntity::block_entity_client_tick -> sees -> looked_at (brain_jar.rs): an orb first when not full, else the nearest player whose eyes are within 6 blocks. Players are told by entity kind minecraft:player, not LivingRef::player. The local player is left out when spectating; the engine documents that entities_in leaves spectators out by itself. Unit test: it_looks_at_an_orb_first_then_at_the_nearest_player_that_is_no_spectator.
- golem render.rs, a second bug found by the audit: the cracks of a hurt golem were never drawn, because Told::modify asked host.living(golem).health on the client, and living() is None there for all but the local player (read in horizon native_living_refs.rs). The server's golem tick now puts the crack step in the synced golem_look attachment (field cracks, None when whole) and the client draws from it. a_look_is_sent_whole covers it.
AUDIT (grep of all of hooks/src for .player(, .living(, is_creative, is_spectator, entities_in; files with none of these were not read):
- LivingRef::player: brain_jar sees was the only client caller. Server only: arcane_levitator 88, arcane_pressure_plate 113, golems/guard 101 and 170, projectiles 637 and 642, attack_wands 423, tools 193, 727 and 833, wisp 237, owner_rules 32.
- host.living on a client: golems/render (wrong, fixed). Right, being the local player: goggles_hud 41, wand_hud 28, brain_jar passes, warded_jar passes, warding client_progress 358, tools drift, world_wands held_trade_wand (its draw_picked, break_speed and harvests callers).
- host.player(uuid) is documented for both sides. Client callers, all for the player who clicks: brain_jar passes, warded_jar passes, magic_mirror clicked 158, casting_wand use_on 339 and 523, tools use_on 55 and 490, world_wands use_on 89.
- is_creative on a client: wand_hud 34 and world_wands 437, the local player. entities_in on a client: brain_jar, and wisp_look 66, which filters by kind. wand_draw hand and worn client_tick use reads that work on a client.
SCENARIO NOT ADDED: a photo cannot tell it apart safely without a trial in the game. An unfixed brain does not stand still, it spins slowly (0.01 rad a tick) and so passes through the right angle; the bob (0.06 block, 88 ticks a period) moves the texture inside translucent brine; a photo from another side has another background. Any pixel limit would have been a guess, since I cannot play it. The sigh (only at a player, 30 ticks after loading at the earliest) would be exact proof, but the harness has no sound check.
TO TRY BY HAND: in survival within 6 blocks of the jar, walk round it: the face follows and it sighs. Hurt a golem: cracks show and fade as it heals.
GAPS: none in horizon.
CHECK: make check-mods pass, make agent-gate pass, contract-check pass, hooks clippy -D warnings clean, hooks tests pass (684 in the main suite).

### 2026-12-30T09:22:34Z · @conductor

Built and played on 241c96ae1f61-15e080101954. Two photo scenarios added (golems.json: a hurt golem shows cracks, a healed one none; brain_in_a_jar.json: its brain keeps looking at a player who stands still): both fail on the build before the fix and pass after it. All 331 golem and brain scenarios pass.

## Resolution

### 2026-12-30T08:45:40Z · @conductor

The brain in a jar now finds players on the client and turns to them; the audit also found and fixed hurt golems never showing cracks. No photo scenario added: it could not be made safe unplayed. Not
