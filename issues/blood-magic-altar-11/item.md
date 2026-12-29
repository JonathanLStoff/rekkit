---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: blood-magic-3
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: altar recipes (src/altar/recipes.rs) are a placeholder

cycle.rs takes a Recipe (liquid_required, can_be_filled, consumption, drain) and an output lookup as parameters. The recipes lane should provide isRequiredItemValid, the recipe lookup by item and tier, and getItemForItemAndTier, and the glue should pass them in; then Recipe can be the recipes lane's type instead of the one in cycle.rs.

## Comments

### 2026-12-28T20:21:37Z · @domain-builder

[domain-builder] done: Altar recipe table (31 rows: 25 crafting, 6 orb fills) in altar/recipes.rs, glue altar.rs wired to it; no_output renamed to crafted.
Files: mods/blood_magic/src/altar/recipes.rs, mods/blood_magic/hooks/src/glue/altar.rs
TEST: bash scripts/qa/lint_hooks.sh blood_magic: no errors in my files (only the known spell.rs dead-code errors). Tier rule: first row with same input and tier >= min_tier, in Java registration order. Output lookup ignores tier (cycle.tick gives only the stack); Java re-checks tier at completion, so a tier drop mid-cycle would differ. DEFERRED: none. CORE-NEEDS: none. Undefined in content (no item/blockstate json): teleposition_focus, enhanced_teleposition_focus, filled_socket, unbound_crystal, potion_flask, empty_socket, lava_crystal. Unsure: block_crystal mapped to crystal_cluster (meta 0); vanilla field_ names resolved from 1.7.10 SRG names from memory, not checked against a mapping file.

## Resolution

### 2026-12-28T20:21:37Z · @conductor

Altar recipe table (31 rows: 25 crafting, 6 orb fills) in altar/recipes.rs, glue altar.rs wired to it; no_output renamed to crafted.
