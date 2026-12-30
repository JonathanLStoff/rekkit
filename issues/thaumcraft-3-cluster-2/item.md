---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: cluster smelting for tin, silver and lead is defined twice, with different rules for the ingot

Rank 2; sure that both exist, not sure what the game does with them. Java registers one recipe per cluster, to the first ingot of the ore dictionary (Config:2906-2908, 2934-2936). Ours has six files, recipe/smelting/metals/native_{tin,silver,lead}_cluster_<mod>.json, with a fixed order (rustpower_2, thermal_expansion, inrustrialcraft_2), and also generates recipes from the c:ingots tag order (src/recipes/bonus.rs:162-185, hooks/src/glue/smelting_bonus.rs:116-124). With one metal mod there are two equal recipes; with two such mods they can name different ingots, so which one a cluster gives may depend on load order. A grep of the mod's rs, json, toml and py files found no reference to the six files by name. Fix: probably delete them.

## Resolution

### 2026-12-29T08:22:54Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
