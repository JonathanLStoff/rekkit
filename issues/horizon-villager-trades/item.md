---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: villager trades cannot roll the item or count they give

merchant.rs offer_from reads gives.count with as_u64, so a number provider silently becomes 1, and apply_modifier passes over set_count without a word. Mods must write one trade per amount and weight the set by hand.
