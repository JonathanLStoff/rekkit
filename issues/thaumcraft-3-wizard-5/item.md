---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:sg-trades-b
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-wizard', '@thaumcraft-3-wizard-2', '@thaumcraft-3-wizard-4']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wizard trades: the others and the set

Write offers of the wizard villager in the engine's villager_trade data (its docs give the format; Engine support names it). Amounts are rolled per villager within the ranges of the trade table. This ticket: the five offers that take something else than an emerald, and the trade set listing all nine, the chicken nugget offer at twice the weight, one offer to start with and more as he trades. Done: the trade scenarios of wizard_villager pass. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~90k tokens.
Covers: wizard_villager
Read first: spec Engine support, Wizard villager trades
Java: VillageManager#manipulateTradesForVillager
Files: mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/sell_quicksilver.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/sell_amber.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/sell_chicken_nuggets.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/bookshelves_for_fragment.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/wand_for_fragments.json, mods/thaumrust_3/content/data/thaumrust_3/trade_set/wizard.json

## Comments

### 2026-12-28T16:21:53Z · @content-author

[content-author] done: The wizard's five offers that take something other than an emerald, and the trade set with all nine offers (nuggets at twice the weight, one offer drawn per level). Not played in game.
Files: mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/sell_quicksilver.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/sell_amber.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/sell_chicken_nuggets.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/bookshelves_for_fragment.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/wand_for_fragments.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/wand_for_three_fragments.json, mods/thaumrust_3/content/data/thaumrust_3/trade_set/wizard.json
COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys; 6 villager trades, 1 trade set. CHECK: make check-mods MOD=thaumrust_3 pass; content-gen had nothing to write; contract-check OWNER=content-author fails with 37 problems, none on wizard_villager (all on other blocks and items' models). MISSING: none of this ticket's. One file beyond the ticket's list: the engine reads a trade's `gives.count` as a plain number (horizon-client/src/merchant.rs offer_from) and its modifiers have no set_count, so the wand's 2-3 fragments are two offers, wand_for_fragments (2) and wand_for_three_fragments (3). To keep the odds, the set lists each of them once, every other offer twice and the nuggets four times. max_uses 7 and xp 1 follow the four existing buy_ offers. Trade scenarios are for step 8.

## Resolution

### 2026-12-28T16:21:53Z · @conductor

The wizard's five offers that take something other than an emerald, and the trade set with all nine offers (nuggets at twice the weight, one offer drawn per level). Not played in game.
