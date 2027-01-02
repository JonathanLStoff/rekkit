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

# thaumrust_3: tin, silver and lead cluster smelting is registered twice

Java: Config:2906-2908 registers one smelting per cluster, for the first ingot found. Ours: six files in recipe/smelting/metals (native_<metal>_cluster_<mod>.json) choose by which mods are loaded (for tin: rustpower_2, then thermal_expansion, then inrustrialcraft_2), and src/recipes/bonus.rs:162-185, through hooks/src/glue/smelting_bonus.rs:116-124, adds native_<metal>_cluster_<n>, which chooses by the order of the ingot tag. The ids differ, so both should load. With one metal mod they agree and are only a duplicate. With two or more they may name different mods' ingots, and which one the furnace uses was not established. The generated recipes also cover mods the files do not know, so removing the six files is probably the fix. Sure of the duplicate, not of its effect; not tried in the game.

## Resolution

### 2026-12-29T08:22:55Z · @conductor

Taken up in a tc3-fix-* or tc3-recheck-* ticket.
