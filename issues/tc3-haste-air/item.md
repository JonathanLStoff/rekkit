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
- role:content-author
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Haste in the air, the enchantments' anvil cost

# thaumrust_3: Haste in the air, the enchantments' anvil cost

1. **Haste** gives no air speed. In the original Haste III is about 2.5 times normal in the air (`EventHandler:246-248`). `hooks/src/glue/items/worn.rs` declares the attribute `thaumrust_3:air_speed` for this kind of thing: read what it does and add a second effect to `haste.json` that gives the Java's amount per level, at the Java's conditions.
2. **anvil_cost** is 4 for Haste, Potency and Treasure. 1.4.7's anvil charges by the enchantment's weight: 10 costs 1 a level, 5 costs 2, 2 costs 4, 1 costs 8, any other weight nothing. Look up the weight each of the mod's six enchantments gives in the Java and set the cost by this table (0 where the weight is another; say so in the report if the engine refuses 0).

Acceptance: `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass; the report writes out a contract scenario for 1 as a follow_up, plain JSON in `why`, beginning with {"name":.

owns: mods/thaumrust_3/content/data/thaumrust_3/enchantment

## Comments

### 2026-12-28T22:09:42Z · @content-author

[content-author] done: Haste adds 0.495 air speed per level (Haste III: 2.485 times normal); anvil_cost follows 1.4.7's weight table for all six enchantments. Two cases need the hook: creative flight and Haste on the Boots of the Traveller.
Files: mods/thaumrust_3/content/data/thaumrust_3/enchantment/haste.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/potency.json, mods/thaumrust_3/content/data/thaumrust_3/enchantment/wandfortune.json
STATUS: done. COUNTS: 3 enchantment files changed; 0 blocks, items, recipes, loot tables, lang keys. CHECK: make check-mods MOD=thaumrust_3 COMPLETE=1 pass, contract-check pass, agent-gate pass. MISSING: none. Air speed: EventHandler:246-248 sets 0.02 + level * 0.015 * 0.66; over the game's 0.02 that is +0.495 a level. Weights (Config:458-478): Potency 4, Frugal 5, Charging 2, Treasure 3, Haste 3, Repair 2, so anvil_cost 0, 2, 4, 0, 0, 4. The engine reads anvil_cost as an unsigned number (horizon-items enchant.rs:468) and the checks accept 0; the cost was not tried on an anvil in the game. The air speed was not measured in the game either.

## Resolution

### 2026-12-28T22:09:42Z · @conductor

Haste adds 0.495 air speed per level (Haste III: 2.485 times normal); anvil_cost follows 1.4.7's weight table for all six enchantments. Two cases need the hook: creative flight and Haste on the Boots
