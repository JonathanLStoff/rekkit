---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the wizard's random offers, biome list, flux zombies, sword guard

Open ends the other tickets left; each one's detail is in issues/<name>/item.md. Some may be done already: check first, with one search each.
- roll the wizard's shard kind and 2-3 result amounts in Rust (thaumcraft-3-roll)
- the wizard's shard offer only ever gives 2 air shards (thaumcraft-3-wizards)
- a wizard can draw the same offer again when he levels up (thaumcraft-3-wizard-10)
- list the known biomes in src/worldgen/biomes.rs (thaumcraft-3-list-2)
- flux event zombies can spawn inside water or lava (thaumcraft-3-flux-13)
- holding up the Sword of the Zephyr does not halve damage (thaumcraft-3-holding)
The original's Java decides what is right.
Done: every line is true or answered in your report; cargo test --locked passes in both crates; `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T19:15:22Z · @hook-engineer

[hook-engineer] done: All six pieces are done: the wizard's offers are rolled in Rust (shard kind, 2-3 amounts, no kind twice), known_biomes() replaces the copied list, flux zombies refuse liquid, and the held Sword of the Zephyr halves damage. Checks and unit tests pass. The halved damage itself was not measured in the game, and 5 sword scenarios fail with and without this change (follow_ups).
Files: mods/thaumrust_3/src/worldgen/wizard_trades.rs, mods/thaumrust_3/src/worldgen/mod.rs, mods/thaumrust_3/src/worldgen/biomes.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/glue/worldgen/infused.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/mod.rs, mods/thaumrust_3/hooks/src/glue/flux_events.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/sword_of_the_zephyr.json, mods/thaumrust_3/tests/gear_data.rs, mods/thaumrust_3/content/data/thaumrust_3/trade_set/wizard.json (deleted), mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/*.json (deleted)
STATUS: done
The code was written by an earlier, interrupted agent on this bead; this agent read the trade, villager and zombie code, finished the checks and restored one file. The files list is put together from the code, the journal and the ticket, not from a git diff.
HOOKS: entity_join_level -> villager::joined -> keeps the profession, gives missing offers. entity_interact -> villager::met -> the same before a trade opens. trade_with_villager + level_tick_post -> villager::traded/tick -> the offer of a new level, retried until the host's window closes. register_villager_professions -> no trade set. All act only on thaumrust_3:wizard. zombies.rs spawn -> mobs is_dry, shared with flux_events fits.
LINES: (1) roll and (2) shards: 5 kinds, 2 or 3 each; the wand gives 2-3 fragments. (3) wizard-10: a kind already held is never drawn again; one offer per level, so at most five offers, where the original's list has nine kinds. (4) list-2: known_biomes(), with a test over every row. (5) flux-13: done. (6) holding: minecraft:blocks_attacks in the item JSON, (damage + 1) / 2 gets through from every side, bypassed by #bypasses_armor, no wear from it.
SWORD FILE: the earlier agent had taken blocks_attacks out for a comparison run and was cut off before putting it back, so agent-gate failed at first. Restored from its backup target/tc3_sword.json. This agent repeated the run without the component, then restored it again.
GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test of the hooks crate 505 pass; the main crate's tests pass in agent-gate.
PLAYED (e2e, wizard_villager and sword_of_the_zephyr): the wizard's [b] scenarios are not among the failures, including every kind seen among 128 wizards and offers kept through a chunk reload; the other four fail (follow_up). Sword: the same five level 2 scenarios fail with and without blocks_attacks, so it does not cause them. 'holding right-click pushes the cow [b]' failed only in the run with it, but its far cow was already missing before right-click was pressed; one run each, so not proven unrelated. Three Repair scenarios failed only in the run without it (no sword in the inventory).
NOT VERIFIED in the game: damage taken with the sword held up (no scenario measures it), zombies refused in liquid, the offer gained at a level-up.

### 2026-12-28T19:17:59Z · @hook-engineer

[hook-engineer] done: The wizard's offers are rolled in Rust (any shard kind, 2-3 amounts, no kind twice), known_biomes() replaces the copied biome list, flux zombies need a dry spot, and a held up Sword of the Zephyr halves damage. cargo test --locked, check-mods and agent-gate pass. The level-up after a trade and the sword's guard were not seen in play.
Files: mods/thaumrust_3/src/worldgen/wizard_trades.rs, mods/thaumrust_3/src/worldgen/mod.rs, mods/thaumrust_3/src/worldgen/biomes.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager_look.rs, mods/thaumrust_3/hooks/src/glue/worldgen/infused.rs, mods/thaumrust_3/hooks/src/glue/flux_events.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/sword_of_the_zephyr.json, mods/thaumrust_3/tests/gear_data.rs, mods/thaumrust_3/content/data/thaumrust_3/trade_set/wizard.json (deleted), mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/*.json (all 10 deleted)
STATUS: done
HOOKS: entity_join_level, entity_interact (server) -> villager::joined, met -> give the wizard one offer per level; trade_with_villager + level_tick_post -> villager::traded, tick -> the offer of a level gained in a trade; server_stopped -> forget the waiting ones.
PER LINE: (roll, wizards) VillageManager.java:11-20 is a table in wizard_trades.rs; the profession has no trade set any more, because a set cannot roll what is given. The 11 trade JSON files are gone. (wizard-10) A new offer is always of a kind he does not hold, nuggets twice as likely. This differs a little from the original, whose vanilla code (from memory, not in the archive) draws from the whole list and adds nothing on a repeat, but also has no level limit; here he has at most five offers. Wizards saved before this change keep a repeated offer. (list-2) biomes::known_biomes(); infused.rs builds its list from it. (flux-13) mobs::is_dry, shared by flux_events fits and zombies spawn. (holding) minecraft:blocks_attacks on the sword: (damage+1)/2 gets through from every side, bypassed by #minecraft:bypasses_armor, no wear, no cooldown. The rule is vanilla 1.4.7 from memory; the Java only shows the block pose (ItemElementalSword.java:22). The engine's block may also push a melee attacker back a little.
LIMIT: while the trade is open in the host's own window the engine refuses offer writes, so a new level's offer shows once he closes it (from reading the engine, not seen in play).
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked passes in both crates.
PLAYED: make e2e-mod ONLY=wizard_villager,sword_of_the_zephyr, twice; both runs FAILED overall. The [b] wizard scenarios pass (each kind among 128 wizards, offers kept through a chunk reload, keeps his profession, ignores a composter, skin). The other wizard scenarios fail on commands the game cannot read. A run of the sword alone without blocks_attacks had the same failures in the hit, pet, fall-wear and anvil scenarios. Three sword failures came and went between runs: the [b] cow push (once with the component), Repair I/II (without it and in one run with it), Repair [b] 'two >= 95' (got 94, once with it).
GAPS: none that block; see the horizon follow_up.

### 2026-12-28T19:18:00Z · @conductor

Report filed, status not changed to done: issuectl close tc3-trades-2: Error: validation: issue tc3-trades-2 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

### 2026-12-28T19:18:00Z · @hook-engineer

[hook-engineer] done: The wizard's offers are rolled in Rust (any shard kind, 2-3 amounts, no kind twice), known_biomes() replaces the copied biome list, flux zombies need a dry spot, and a held up Sword of the Zephyr halves damage. cargo test --locked, check-mods and agent-gate pass. The level-up after a trade and the sword's guard were not seen in play.
Files: mods/thaumrust_3/src/worldgen/wizard_trades.rs, mods/thaumrust_3/src/worldgen/mod.rs, mods/thaumrust_3/src/worldgen/biomes.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager.rs, mods/thaumrust_3/hooks/src/glue/worldgen/villager_look.rs, mods/thaumrust_3/hooks/src/glue/worldgen/infused.rs, mods/thaumrust_3/hooks/src/glue/flux_events.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/sword_of_the_zephyr.json, mods/thaumrust_3/tests/gear_data.rs, mods/thaumrust_3/content/data/thaumrust_3/trade_set/wizard.json (deleted), mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/*.json (all 10 deleted)
STATUS: done
HOOKS: entity_join_level, entity_interact (server) -> villager::joined, met -> give the wizard one offer per level; trade_with_villager + level_tick_post -> villager::traded, tick -> the offer of a level gained in a trade; server_stopped -> forget the waiting ones.
PER LINE: (roll, wizards) VillageManager.java:11-20 is a table in wizard_trades.rs; the profession has no trade set any more, because a set cannot roll what is given. The 11 trade JSON files are gone. (wizard-10) A new offer is always of a kind he does not hold, nuggets twice as likely. This differs a little from the original, whose vanilla code (from memory, not in the archive) draws from the whole list and adds nothing on a repeat, but also has no level limit; here he has at most five offers. Wizards saved before this change keep a repeated offer. (list-2) biomes::known_biomes(); infused.rs builds its list from it. (flux-13) mobs::is_dry, shared by flux_events fits and zombies spawn. (holding) minecraft:blocks_attacks on the sword: (damage+1)/2 gets through from every side, bypassed by #minecraft:bypasses_armor, no wear, no cooldown. The rule is vanilla 1.4.7 from memory; the Java only shows the block pose (ItemElementalSword.java:22). The engine's block may also push a melee attacker back a little.
LIMIT: while the trade is open in the host's own window the engine refuses offer writes, so a new level's offer shows once he closes it (from reading the engine, not seen in play).
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked passes in both crates.
PLAYED: make e2e-mod ONLY=wizard_villager,sword_of_the_zephyr, twice; both runs FAILED overall. The [b] wizard scenarios pass (each kind among 128 wizards, offers kept through a chunk reload, keeps his profession, ignores a composter, skin). The other wizard scenarios fail on commands the game cannot read. A run of the sword alone without blocks_attacks had the same failures in the hit, pet, fall-wear and anvil scenarios. Three sword failures came and went between runs: the [b] cow push (once with the component), Repair I/II (without it and in one run with it), Repair [b] 'two >= 95' (got 94, once with it).
GAPS: none that block; see the horizon follow_up.

### 2026-12-28T19:18:00Z · @conductor

Report filed, status not changed to done: issuectl close tc3-trades-2: Error: validation: issue tc3-trades-2 already has a closing status (done); use `update` to change status. Redo this work when the issue is ready (make fleet-ready).

## Resolution

### 2026-12-28T19:15:22Z · @conductor

All six pieces are done: the wizard's offers are rolled in Rust (shard kind, 2-3 amounts, no kind twice), known_biomes() replaces the copied list, flux zombies refuse liquid, and the held Sword of the
