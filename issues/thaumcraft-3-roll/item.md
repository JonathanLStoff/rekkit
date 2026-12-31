---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: roll the wizard's shard kind and 2-3 result amounts in Rust

Java VillageManager lines 19-20 roll 2-3 shards of one of 5 kinds and 2-3 fragments for the wand. Trade data cannot: gives.count is a fixed number and trade modifiers have no set_item/set_count. Until done, buy_shards.json always gives 2 air shards and the wand offer (wizard-5) a fixed count. Splitting into ten files would make shards about ten times as likely. Suggested, untried: when a wizard gains offers, rewrite them once with merchant_offers + merchant_set_offer (horizon-mod-vocab/src/host/merchants.rs:40,78), with a saved attachment marking which offers are rolled so they survive reloads and level-ups. Unrolled offers read as empty until a player first trades or add_offer runs, so the trigger must run after the roll and before the player sees them.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-trades-2.
