---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-recipes-match
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-core', '@blood-magic-soul-2', '@blood-magic-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Alchemy recipe match, tiers and table tick rules

Pure recipe logic. AlchemyRecipe.doesRecipeMatch: the orb level must reach the recipe tier; inputs are unordered and each recipe slot needs a distinct input with the same item and meta (meta 32767 = any); a block input never matches a non-block recipe item; recipes shorter than 5 pad with null. Output: an empty output slot takes the result; the same item with room adds its count; inputs are consumed one each (containers return their container). Crafting: 100 progress, speed 1 (5 while accelerationTime > 0); LP is syphoned each tick (amountUsed x speed) through core-network; an empty network stalls the craft with no error. Potion branches belong to the flask and agents tickets. Done: the match and LP rules compile; the table's L3 scenarios (craft at tier, stall without LP) pass when the writing table ticket lands.

Size: ~140k tokens.
Read first: spec Alchemic chemistry set (TEWritingTable, block writing table)
Java: AlchemyRecipe#doesRecipeMatch, AlchemyRecipeRegistry, TEWritingTable
Files: mods/blood_magic/src/alchemy/mod.rs, mods/blood_magic/src/alchemy/recipe.rs

## Comments

### 2026-12-28T19:24:02Z · @domain-builder-pro

[domain-builder-pro] done: Alchemy recipe match, input consumption, output placement and the recipe-branch craft tick written as pure rules in alchemy/recipe.rs; clippy clean.
Files: mods/blood_magic/src/alchemy/recipe.rs
STATUS: done. FILES: mods/blood_magic/src/alchemy/recipe.rs (mod.rs unchanged, it already declares recipe). TEST: cargo clippy -q --manifest-path mods/blood_magic/Cargo.toml --all-targets -- -D warnings: pass. cargo test not run (no tests per user rule). DEFERRED: the potion branches (flask, ingredient, catalyst, binding, blank slate, filling, combination; Java lines 237-481 and the potion helpers) belong to the flask and agents tickets; the recipe registry (registerRecipe calls, alchemy.json alchemy_recipes) belongs to the recipes lane; the table wiring (slot layout, sides, network syphon passed as the pay closure, container callback, decrementing accelerationTime before the tick) belongs to the writing table ticket. CORE-NEEDS: none. Design: ItemBlock test is implied by item-id equality (same item, same class), so no is_block predicate is needed. Output merge compares item id only, as the original (func_77973_b), keeps the result's damage. Consume runs before the result is placed (brief order); the result is computed from the recipe before consumption. Input matching is greedy in recipe order (first free matching input per slot), as the original, which is not a full bipartite matching: a case where a different assignment would fit is refused, as in Java. Java read: AlchemyRecipe#doesRecipeMatch, AlchemyRecipeRegistry#getResult and getAmountNeeded, AlchemyRecipe#getAmountNeeded, TEWritingTable#isRecipeValid, getSpeedIncrease, isWorking, getResultingItemStack, getAmountNeeded, decrementSlots, getRecipeForItems, func_145845_h lines 229-247 and 380-573 (potion branches 248-379 not read: out of scope). Obfuscated names read with standard 1.7.10 MCP meanings: func_70301_a getStackInSlot, func_70298_a decrStackSize, func_70299_a setInventorySlotContents, func_77973_b getItem, func_77960_j getItemDamage, func_77969_a isItemEqual, func_77976_d getMaxStackSize, func_77946_l copy, func_77994_a stackSize, func_145845_h updateEntity. Open question: none beyond those meanings; confirm func_77969_a is isItemEqual (meta equality without NBT), which the port assumes.

## Resolution

### 2026-12-28T19:24:02Z · @conductor

Alchemy recipe match, input consumption, output placement and the recipe-branch craft tick written as pure rules in alchemy/recipe.rs; clippy clean.
