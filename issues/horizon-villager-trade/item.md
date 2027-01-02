---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: villager_trade given_item_modifier ignores set_item, set_count and sequence

Trades::apply_modifier (horizon-client/src/merchant.rs:694-889) returns the stack unchanged for functions it does not know, without a warning, so a trade cannot randomise its result item or amount in data.
