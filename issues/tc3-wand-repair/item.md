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
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: damaged wands can be combined to repair them; region lists in items and mirrors

# thaumrust_3: damaged wands can be combined to repair them; region lists in items and mirrors

1. **Repair.** ItemWandBasic sets `canRepair = false` and `isRepairable()` false (check which items that covers, with `make java-find DIR=assets/decompiled/Thaumcraft TEXT=isRepairable` and `TEXT=canRepair`). Ours of fire, frost, lightning, excavation and equal trade have `minecraft:max_damage`, so Horizon's own "repair two damaged tools" crafting recipe and the grindstone join two of them. Find the engine's own way to forbid it (a tag, a component, a recipe or grindstone event); if there is none for one of the two, say so as a `horizon:` follow-up. The scribing tools too, if the Java says so.
2. **Regions.** `glue/items/tools.rs` and `glue/items/world_wands.rs` have ticks that `lib.rs` calls in `level_tick_post` once per region: do their lists lose entries whose chunk another region holds? Use the queue of `glue/blocks/held.rs`, as `tc3-queues` did (its report: `target/fleet/inbox/done/tc3-queues-*.json`).
3. **Mirrors.** `magic_mirror::Worlds` reads and writes the partner through the ticking host (`is_loaded`, `load_chunk`). When the level is split, is a far partner out of reach, so that items do not pass and a broken mirror's partner stays linked? If so queue the transport and the unlinking until a part that holds the partner ticks; nothing may be lost or doubled.
4. **Tests** that hold the sounds of the equal trade and excavation wands (`world_wands.rs`) against ItemWandTrade and ItemWandExcavation.

Acceptance: a unit or glue test for each; contract scenarios for 1 (crafting grid, grindstone) in the report as follow-ups; `cargo test --locked` in both crates, `make check-mods MOD=thaumrust_3` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/items, mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/src/items, mods/thaumrust_3/content/data

## Comments

### 2026-12-29T00:19:52Z · @hook-engineer

[hook-engineer] partial: All four parts are written and tested (hooks 607 tests, core tests, check-mods pass), but make agent-gate FAILS on one clippy lint in glue/entities/golems/lid.rs:233, a file outside this ticket that another agent was changing. Mirrors across regions were not tried in a game.
Files: mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/held.rs, mods/thaumrust_3/hooks/src/glue/blocks/removed.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands.rs
STATUS: partial
LEFT: only make agent-gate. Its one error is clippy::cloned_ref_to_slice_refs at glue/entities/golems/lid.rs:233 (assert_eq!(left, [west.clone()])). Not mine and not edited; it was still there after three gate runs over about 10 minutes. With only that lint allowed on the command line, clippy passes on all targets of the hooks crate. Whatever the gate runs after that clippy step has not been seen.
HOOKS: ItemPart::is_combine_repairable (crafting grid) and ItemPart::can_grindstone_repair (grindstone) -> attack_wands::Charged (fire, frost, lightning, excavation, equal trade) and world_wands::PortableHole -> answer false. level_tick_post -> magic_mirror_transport::tick -> magic_mirror_errands::tick.
1 REPAIR: ItemWandBasic.java:13,39 for the five wands. The Portable Hole too (ItemPortableHole.java:15 setNoRepair). Scribing tools unchanged: ItemInkwell.java:13 sets canRepair = true. The test checks that both hooks are registered for these items and not for the scribing tools; it does not run a crafting grid or grindstone. The anvil does not ask these hooks (Horizon's doc of is_combine_repairable), see follow_up.
2 REGIONS: no change needed. tools.rs keeps a sweep until the part with the player ticks (5 s at most), world_wands.rs keeps the swaps of chunks that are not held (existing test a_swap_outside_the_held_chunks_is_not_worked).
3 MIRRORS: yes, a partner was out of reach: in a region ServerHost::level is None for other dimensions, and load_chunk fails for chunks it does not own. New magic_mirror_errands.rs: a saved queue (on Removed) addressed to the partner's place. The item is discarded first, then queued; the part with the partner lets it out or sends it back, and then the sender's link is forgotten. Unlinking and linking on placement (also broken by regions) go the same way. After 0.5 s the server's own part loads an unloaded partner; after 10 s a stack goes back to its sender. Tests cover the rules with a stand-in world of two parts, the save format and the queue, not two real hosts.
LIMITS: a stack queued after the partner level's last saved copy is lost if the server stops or crashes before the next tick (the same window as other Removed users). Vis paid for a stack that comes back is not refunded.
4 SOUNDS: trade thaumcraft.wand 0.25/1.0 (it is in WorldTicker.java:178, not in ItemWandTrade); excavation thaumcraft.rumble 0.3/1.0 every 1200 ms (ItemWandExcavation.java:102-104). Ours matched already; test the_wands_sound_as_in_the_original.
GAPS: none for horizon in the crafting grid and grindstone.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 FAIL (see LEFT); cargo test --locked: hooks 607 passed, core passed (1041 in the main suite).

### 2026-12-29T00:21:41Z · @hook-engineer

[hook-engineer] partial: The ticket's own work is written and its tests pass, but make agent-gate still FAILS on the same clippy lint in glue/entities/golems/lid.rs:233, outside this ticket's paths. No code changed in this run. Blocked on issue thaumcraft-3-fix-5; do not restart this bead before that is fixed.
Files: mods/thaumrust_3/hooks/src/glue/items/attack_wands.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/glue/blocks/mod.rs, mods/thaumrust_3/hooks/src/glue/blocks/held.rs, mods/thaumrust_3/hooks/src/glue/blocks/removed.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_transport.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror_errands.rs
STATUS: partial
This run only re-ran the checks; the files listed are the earlier run's. Its design notes and limits are in the ticket's comment and in target/fleet/inbox/done/tc3-wand-repair-20261228T191951.json.
LEFT: make agent-gate. Only error shown: clippy::cloned_ref_to_slice_refs at glue/entities/golems/lid.rs:233, assert_eq!(left, [west.clone()]). Clippy suggests comparing with std::slice::from_ref; not tried. The file has no commit yet and was last written 2026-12-28 19:06, so it looks like another ticket's new file; I did not edit it. Already filed as thaumcraft-3-fix-5. Once that is fixed, run make agent-gate MOD=thaumrust_3; if it passes this ticket can close. Gate steps after that clippy step have not been seen.
HOOKS: ItemPart::is_combine_repairable (crafting grid) and ItemPart::can_grindstone_repair (grindstone) -> attack_wands::Charged and world_wands::PortableHole -> answer false. level_tick_post -> magic_mirror_transport::tick -> magic_mirror_errands::tick (partner in another region).
NOT TRIED IN A GAME: repair in a real crafting grid or grindstone, and mirrors across regions (unit tests with stand-ins only).
GAPS: none for horizon in the crafting grid and grindstone; the anvil is open (thaumcraft-3-check-48).
CHECK (this run): make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 FAIL; cargo test --locked: hooks 607 passed, core 1041 in the main suite and its other suites passed; clippy -D warnings: core passes, hooks passes on all targets only with that one lint allowed on the command line.
FOLLOW_UPS: none new. The six of the earlier report are all filed as issues.

### 2026-12-29T00:21:41Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-29T00:40:24Z · @conductor

Done: the work is in, both test suites and agent-gate pass (2026-12-28); the firebat's test was the contract's fault and is corrected.
