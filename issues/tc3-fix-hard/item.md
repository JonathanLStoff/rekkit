---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: no zombie leaders or reinforcements on Hard, and two small ones

# thaumrust_3: no zombie leaders or reinforcements on Hard, and two small ones

From the recheck (tc3-recheck, findings F1 and F2) and the log of the last run. The original's zombies have no leaders and call no help (1.4.7 has neither).
1. must fix: `hooks/src/glue/entities/mobs/zombies.rs:283-293` (`finalize`) lets the engine's modern zombie finish run on angry zombies and giants. On Hard up to 5% become leaders with 2 to 5 times the health (EntityBrainyZombie#aT is always 25,
   EntityGiantBrainyZombie#aT always 60), each has a chance to call a copy of itself when hit (horizon-client/src/mobs/undead.rs:36, game/mobs/zombie_reinforcements.rs:32, read only: the attribute minecraft:spawn_reinforcements), and the follow
   range of 24 changes at random. Keep what the original has: its gear by chance and door breaking. Health is full at 25 / 60, follow range 24, no reinforcements, for every way of spawning (natural, spawner, egg, /summon, flux event).
   If the engine gives no way to keep the gear and leave out the rest, undo the rest right after (base and modifiers), before the mob's first tick, and name the gap in follow_ups.
2. minor: `HITS` in zombies.rs:80 and mobs/firebat.rs:151 keep the entry of a mob hit and gone before its next tick, over server stops too. Clear them in entity_leave_level and server_stopped like `golems::left` and `wisp::gone`.
3. minor: `[glue::worldgen::tower] no wizard tower stands at [x, y, z]: it stays as it is` is a WARN whenever someone places the feature `wizard_tower_site` by hand. Nothing is wrong then: make it a debug line.

Acceptance
- [ ] Unit tests for 1 (a leader's modifiers and the reinforcement chance are gone, gear stays) and 2.
- [ ] make agent-gate MOD=thaumrust_3 passes. No content files read outside tests (include_str! of content/ breaks the packed bundle).

owns: mods/thaumrust_3/hooks, mods/thaumrust_3/src, mods/thaumrust_3/tests

## Comments

### 2026-12-29T20:02:37Z · @hook-engineer

[hook-engineer] done: Angry zombies and giants are plain on Hard: no leaders, no reinforcements, follow range 24, health 25/60, gear kept. Hit notes are cleared on leave and server stop; the wizard tower line is debug.
Files: mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/firebat.rs, mods/thaumrust_3/hooks/src/glue/worldgen/tower.rs, mods/thaumrust_3/hooks/src/lib.rs
STATUS: done
HOOKS: entity_join_level -> zombies::joined -> make_plain removes the leader, follow range and knockback modifiers of the engine's zombie finish, sets the base of minecraft:spawn_reinforcements to 0 and cuts health to the maximum. By the engine's code, natural, spawner, egg and /summon spawns are finished before they join, so this is before the first tick; flux event zombies skip the finish. It also runs on load, so leaders in old saves become plain; a hurt one is not healed. entity_leave_level -> zombies::gone, firebat::gone; server_stopped -> zombies::stopped, firebat::stopped.
GAPS: see follow_ups.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass. Unit tests for 1 use a fake zombie (attributes and health only); nothing was played in the game on Hard. The knockback bonus was not named in the ticket; it was removed as part of the same modern finish.
Left in place: a would-be leader keeps the door breaking the engine forces on for it, and the engine's 5% left-handed roll.

## Resolution

### 2026-12-29T20:02:37Z · @conductor

Angry zombies and giants are plain on Hard: no leaders, no reinforcements, follow range 24, health 25/60, gear kept. Hit notes are cleared on leave and server stop; the wizard tower line is debug.
