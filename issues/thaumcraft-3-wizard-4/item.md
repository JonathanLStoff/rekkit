---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:sg-trades-a
- mod:thaumrust_3
- role:content-author
- step:3
- ticket
blocked_by: ['@thaumcraft-3-wizard', '@thaumcraft-3-wizard-2', '@thaumcraft-3-wizard-3']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Wizard trades: emerald purchases

Write offers of the wizard villager in the engine's villager_trade data (its docs give the format; Engine support names it). Amounts are rolled per villager within the ranges of the trade table. This ticket: the four offers bought with an emerald; the shard offer picks one of five kinds. Done: the files load without an error. When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~70k tokens.
Covers: wizard_villager
Read first: spec Engine support, Wizard villager trades
Java: VillageManager#manipulateTradesForVillager
Files: mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/buy_fragment.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/buy_alumentum.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/buy_nitor.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/buy_shards.json

## Comments

### 2026-12-28T16:20:18Z · @content-author

[content-author] done: The four emerald offers are written and pass check-mods, but not loaded in a game. NOT met by data alone: buy_shards always gives 2 air shards; the pick of five kinds and the 2-3 amount need Rust (follow_up).
Files: mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/buy_fragment.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/buy_alumentum.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/buy_nitor.json, mods/thaumrust_3/content/data/thaumrust_3/villager_trade/wizard/buy_shards.json
STATUS: done, with the shard roll left to Rust. COUNTS: 0 blocks, 0 items, 0 recipes, 0 loot tables, 0 lang keys, 4 villager trades. CHECK: make check-mods MOD=thaumrust_3 pass (it validates the pack; whether it checks trade contents was not looked at). make content-gen wrote 0 files. make contract-check OWNER=content-author FAILS with 37 problems, none naming wizard_villager: arcane_alembic, cinderpearl, crucible, greatwood_sapling, infernal_furnace, infusion_altar, jar_of_essentia, nitor (the block), shimmerleaf, silverwood_sapling, and one line each for 'sounds' and 'thaumrust_3'. MISSING: random shard kind and amount. FORMAT (horizon/crates/horizon-client/src/merchant.rs, offer_from line 623): wants {id, count: number or provider such as {type: minecraft:uniform, min, max}}, additional_wants, gives {id, count}, max_uses, xp, reputation_discount. 'gives.count' is a plain number only (as_u64, line 637): a provider there silently reads as 1. given_item_modifier has no set_item, set_count or sequence; unknown ones are silently ignored (line 888). For wizard-5: ranges on 'wants' (quicksilver, amber, nuggets, bookshelves) work as data; the wand's 2-3 fragments do not. In trade_set, trades may be an array and a repeated id gives double weight; with allow_duplicates false each copy is removed once drawn. CHOICES NOT FROM THE SPEC: max_uses 7 is the 1.4.7 vanilla offer default from memory, not checked in the archive; xp 1 is the engine default; no reputation_discount, so reputation does not change the price.

## Resolution

### 2026-12-28T16:20:18Z · @conductor

The four emerald offers are written and pass check-mods, but not loaded in a game. NOT met by data alone: buy_shards always gives 2 air shards; the pick of five kinds and the 2-3 amount need Rust (fol
