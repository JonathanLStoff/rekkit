---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:parity-critic
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: review the infusion altar, the recipe book and the worktable's screen

# thaumrust_3: review the infusion altar, the recipe book and the worktable's screen against the Java

Check mode of the parity-critic, for this part of the mod only (all new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`). Behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so. Keep your context under 150k tokens: read a method or a range of lines at a time and write each finding to the progress file when you make it.

Files (under mods/thaumrust_3): src/infusion_altar*, src/recipes/book.rs, src/arcane_worktable_screen.rs, src/bellows.rs, hooks/src/glue/blocks/infusion_altar*.

Also: do ties between crucible recipes go to the first one registered (ThaumcraftCraftingManager:190-205) and not to file id order; the bellows' refused clicks and falling off; do the arcane wood recipes take vanilla logs (2) and greatwood logs (4); a tin, silver or lead cluster smelted in a plain furnace (src/recipes/bonus.rs:176: 1 xp, the original 2?); `/progress/tc3-review-craft.md` in target/fleet has the first reviewer's notes on the altar's Java.

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:37:31Z · @parity-critic

[parity-critic] partial: Compared the infusion altar, recipe book, worktable and altar screens and bellows with the Java. Rules and numbers match. Two findings: the formed altar's inner glow layer is missing (medium), and a craft pays no aspects at all when one source has gone (low). contract-check and agent-gate pass. One small comparison is left.
No code changed; no cargo run and no game started, so the glow finding comes from the Java, the model files and the texture alpha, not from a screenshot.

MATCHES THE JAVA: infusion_altar/{mod,sources,structure}.rs and the hooks glue (slots, result order, 12/5 search every 20 ticks, first of equal sources, 25 vis, square order, falling apart, drops without the result, smoke and fizz); infusion_altar_screen.rs and arcane_worktable_screen.rs (all positions, texts, colours, pulse); render of the wand and streams; recipes/book.rs.
RECIPES: all 11 crucible recipes read by eye against Config:1814-1840. The 124 arcane and infusion recipes: a script compared research, recipe key, vis, aspects, registration line and shaped/shapeless with Config:800-1812; the golem loops were read by eye for the files printed (not every wood and iron golem file, and no stone or clay one). Ingredients, patterns and result counts were NOT compared for all recipes, only for those read (candles, warded stones, crystal clusters, arcane wood, some golems).

QUESTIONS: (1) Crucible ties go to the first one registered: ThaumcraftCraftingManager:199 uses a strict >, the port sorts by `order`, and the crucible orders are the Config line numbers with no duplicates, so file id never decides. Equal orders exist only among loop-made grid recipes, whose inputs differ. (2) Bellows: refused clicks (BlockWoodenDeviceItem:25-44, 97-120) and falling off (BlockWoodenDevice:213-224) match, as do the turn, the furnace push and the pump. (3) Arcane wood: 9 vanilla logs give 2, 4 greatwood logs give 4 (Config:852-853); match. (4) Cluster xp: already fixed, 2.0 in src/recipes/bonus.rs cluster_recipes and in every native_*_cluster*.json; the infernal furnace still gives 2 (points() caps at the count, TileArcaneFurnace:260-271).

LEFT: crucible::take, alembic::take and warded_jar::take, and what each says it holds, against takeFromSource and sourceContains of the Java tiles. The token budget ended there.

CHECKS: make contract-check: 'thaumrust_3 matches its contract.' make agent-gate: 'Gate passed (mods/thaumrust_3).'

VERDICT: fail (the missing glow layer)

## Resolution

### 2026-12-28T21:38:11Z · @conductor

Reviewed; what was left is in tc3-altar-charge.
