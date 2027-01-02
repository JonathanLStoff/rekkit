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

# thaumrust_3: tin, silver and lead: nuggets need only the ingot; one smelting recipe a cluster

# thaumrust_3: tin, silver and lead: nuggets need only the ingot; one smelting recipe a cluster

1. Config:1827-1837, 2903-2905: when any ingot of the metal exists the crucible recipe is there and gives Thaumcraft's OWN nugget (itemNugget 2, 3, 4), and so does the infernal furnace bonus. Ours
   (recipe/crucible/{tin,silver,lead}_nugget.json, smelting_bonus/bonuses.json:10-12, tags/item/<metal>_nuggets.json) also wants an item in c:nuggets/<metal>, so with a mod that has the ingot but no nugget
   (inrustrialcraft_2 has tin so) the research can be learnt and nothing can be made. Rule: another mod's nugget first (as now: rustpower_2's), else our own thaumrust_3:<metal>_nugget (its item model is there; if the
   item is not registered, register it, hidden where the metal is missing, as the clusters are; it belongs in c:nuggets/<metal> and nine make an ingot, as the original's ore dictionary recipes gave).
   The crucible recipe and the bonus need only the ingot tag.
2. Each cluster's smelting is there twice: six files recipe/smelting/metals/native_<metal>_cluster_<mod>.json and the generated ones (src/recipes/bonus.rs:162-185, glue/smelting_bonus.rs:116-124). The original
   registers one, to the first ingot found (Config:2906-2908). Keep the generated ones only, unless the recipe viewer needs the files; say which.

Acceptance
- [ ] With only an ingot present: recipe, bonus and nugget work. One smelting recipe a cluster.
- [ ] Tests for each; the contract scenarios named or needed are written or corrected in planning/mods/thaumrust_3.contract/<name>.json.
- [ ] make agent-gate MOD=thaumrust_3 passes.

owns: mods/thaumrust_3/content, mods/thaumrust_3/src/recipes, mods/thaumrust_3/hooks/src/glue/smelting_bonus.rs, mods/thaumrust_3/hooks/src/glue/recipe_types.rs, mods/thaumrust_3/src/items/registry.rs, mods/thaumrust_3/hooks/tests, mods/thaumrust_3/tests, planning/mods/thaumrust_3.contract/tin_nugget.json, planning/mods/thaumrust_3.contract/silver_nugget.json, planning/mods/thaumrust_3.contract/lead_nugget.json, planning/mods/thaumrust_3.contract/smelting_bonus.json, planning/mods/thaumrust_3.features.json

## Comments

### 2026-12-29T08:31:23Z · @hook-engineer

[hook-engineer] done: Tin, silver and lead nuggets need only the ingot: our own nugget is registered and stands in where no other mod has one. Each cluster has one smelting recipe, the generated one. Gate passes; the new scenarios have not been played in the game.
Files: mods/thaumrust_3/src/recipes/bonus.rs, mods/thaumrust_3/hooks/src/glue/smelting_bonus.rs, mods/thaumrust_3/hooks/src/glue/named_item.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/tin_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/silver_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/item/lead_nugget.json, mods/thaumrust_3/content/data/c/tags/item/nuggets/tin.json, mods/thaumrust_3/content/data/c/tags/item/nuggets/silver.json, mods/thaumrust_3/content/data/c/tags/item/nuggets/lead.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/tin_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/silver_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/crucible/lead_nugget.json, mods/thaumrust_3/content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json, mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_lead_cluster_thermal_expansion.json (deleted), mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_silver_cluster_rustpower_2.json (deleted), mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_silver_cluster_thermal_expansion.json (deleted), mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_inrustrialcraft_2.json (deleted), mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_rustpower_2.json (deleted), mods/thaumrust_3/content/data/thaumrust_3/recipe/smelting/metals/native_tin_cluster_thermal_expansion.json (deleted), planning/mods/thaumrust_3.contract/tin_nugget.json, planning/mods/thaumrust_3.contract/silver_nugget.json, planning/mods/thaumrust_3.contract/lead_nugget.json, planning/mods/thaumrust_3.features.json
STATUS: done
HOOKS: data_pack_files -> smelting_bonus::data_pack_files -> pushes one smelting recipe per cluster (first ingot that exists) and the nugget crafting (nine to the first ingot, Config:2909; an ingot to nine, Config:2904, only where no other mod's nugget exists). edit_creative_mode_tab_contents -> creative_tab -> hides clusters and nuggets of missing metals.
NUGGET CHOICE: named_item::first_of takes another mod's item before ours whatever the pack order, so the crucible, the furnace bonus and the book agree. named_item.rs is NOT in the ticket's owns list; it had to change because our nugget is now in c:nuggets/<metal>.
CLUSTERS: the six files were deleted. The generated recipes join the server's ordinary recipe load through data_pack_files; I saw nothing that needs the files, but did not open a recipe viewer to confirm. Copper keeps its one file.
LIMIT: the ingot-to-nine condition knows other nuggets by id, <mod>:<metal>_nugget for rustpower_2, thermal_expansion and the mods of the ingots found, because a reload listener reads only the winning pack's tag file. With several ingot mods the cluster gives the winning pack's ingot.
CONTRACTS: shared_with became not_shared (with the Java lines) in the three nugget contracts and features.json; new attribute 'nine craft into an ingot when the metal exists' with a scenario each; tin also has the ingot-only crucible and ingot-to-nine with inrustrialcraft_2. Those accept any mod's tin nugget, as a scenario cannot require a mod to be absent. smelting_bonus.json already named our nuggets and was left as it is; the bonus with only an ingot is covered by unit tests, not by a scenario. inrustrialcraft_2's silver ingot tag is empty and no port has a lead ingot without a nugget, so silver and lead ingot-only are unit tests only.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; make contract-check MOD=thaumrust_3 pass. The harness was not run.
GAPS: see follow_ups.

## Resolution

### 2026-12-29T08:31:24Z · @conductor

Tin, silver and lead nuggets need only the ingot: our own nugget is registered and stands in where no other mod has one. Each cluster has one smelting recipe, the generated one. Gate passes; the new s
