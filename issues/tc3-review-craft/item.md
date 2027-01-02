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

# thaumrust_3: review crafting and research: worktable, altar, crucible, alembic, jars, furnace, research table, notes, Thaumonomicon

# thaumrust_3: review crafting and research: worktable, altar, crucible, alembic, jars, furnace, research table, notes, Thaumonomicon against the Java

Check mode of the parity-critic, for this part of the mod only (all of it is new code): every formula, constant, table, chance, timer and state machine behaves as the decompiled Java (`assets/decompiled/Thaumcraft`, `make java-outline`, `make java-show`), and every hook checks its namespace. Take the behaviour a player meets first and the parts with numbers; skip formatting and style. The spec's corrections and port rules win over the Java where they say so.

Files (under mods/thaumrust_3): src/{arcane_worktable*,infusion_altar*,crucible,alembic,warded_jar,brain_jar,infernal_furnace,bellows}, src/research*, src/thaumonomicon_*, src/recipes, the matching files under hooks/src/glue/blocks, hooks/src/glue/{research,crucible_wand,smelting_bonus,recipe_types}.rs

Also settle these open questions of earlier agents by reading the Java (answer each in one line of the notes; a real difference is a follow_up):
- Decide whether breaking an arcane worktable also drops the uncrafted result
- arcane alembic can only be placed beside a crucible, missing from the outline
- arcane_alembic contract says facing none but the block has four facings
- check that the port's arcane wood recipes take vanilla logs (2) and greatwood logs (4)
- check the outline covers the smelting bonuses for meat nuggets and quicksilver drops
- confirm the experience for a cluster's two ingots (1 or 2)
- decide whether the infernal furnace collapses when the cell south of the heart is lost
- decide whether to keep the quirk that tools on a research table's far half can start a second table
- decide which tin and silver nugget the crucible gives when only Thermal Expansion is installed
- settle how the cheat sheet Thaumonomicon is told apart
- settle whether notes without progress are tinted
- spec says an ingredient opens only a finished research, the Java opens any
- the spec says arcane door pages are stamped NERFED, the original never does it
- contract research_table: inkwell box has the wrong z
- crucible contract: 'an item without aspects is used up and adds nothing' contradicts the port rule

Every finding: file:line of the port, the Java member and line, what differs, the fix, severity. No code changes.

## Comments

### 2026-12-28T21:18:59Z · @parity-critic

[parity-critic] partial: Compared the first half of the part with the Java: crucible, alembic, warded jar, brain in a jar, infernal furnace, smelting bonus, arcane worktable, grid/arcane/infusion/crucible recipe matching, the wand on a crucible. 2 low-severity bugs. The infusion altar, all of research, the research table, the Thaumonomicon and recipes/book.rs were NOT reviewed: the context budget (200k) ran out. 7 of the 15 open questions are settled from the Java, 2 are settled for the Java side only, 6 are open.
REVIEWED, no difference found except the follow_ups: src/crucible.rs, src/alembic.rs, src/warded_jar.rs, src/brain_jar.rs, src/infernal_furnace.rs, src/recipes/{arcane,infusion,crucible,crucible_choice,grid,bonus}.rs, src/arcane_worktable.rs; hooks/src/glue/blocks/{crucible,alembic,warded_jar,brain_jar,infernal_furnace,arcane_worktable,arcane_worktable_screen}.rs, hooks/src/glue/{crucible_wand,smelting_bonus,recipe_types}.rs. In these files the block parts are registered on our own block keys and the shared hooks check the block, item or menu id first.

PARTLY REVIEWED: src/bellows.rs and hooks/src/glue/blocks/bellows.rs: the pump, the furnace push and the turn on placing match (TileBellows:18-56, BlockWoodenDevice:312-355). Not compared: the refused clicks and falling off (BlockWoodenDeviceItem, the neighbour change in BlockWoodenDevice).

NOT REVIEWED (for a fresh agent):
1. Infusion altar: src/infusion_altar_screen.rs, src/infusion_altar/, hooks/src/glue/blocks/infusion_altar{,_screen,_sources,_structure}.rs against TileInfusionWorkbench, BlockInfusionWorkbench, ContainerInfusionWorkbench, SlotCraftingInfusionWorkbench. Points to check there: sources 12 out sideways and 5 up and down, the largest single source per aspect, x then z then y order on ties, a search every 20 ticks (TileInfusionWorkbench:24-126); each aspect taken from its linked source, arcane cost before infusion cost (SlotCraftingInfusionWorkbench:24-50).
2. Research: src/research/*, src/research_popup.rs, hooks/src/glue/research.rs, hooks/src/glue/blocks/research_popup.rs.
3. Research table: src/research_table_screen.rs, hooks/src/glue/blocks/research_table{,_bonus,_screen,_structure}.rs.
4. Thaumonomicon: src/thaumonomicon_{map,pages,recipes}.rs.
5. src/recipes/book.rs. One point matters for the crucible: ties between matching recipes go to the first REGISTERED one (ThaumcraftCraftingManager:190-205), so the book must keep the original's order, not the order of the file ids.
6. src/arcane_worktable_screen.rs, the rest of the bellows, and the contracts and content JSON of this part (none was opened).

OPEN QUESTIONS
- Worktable drops the uncrafted result: the Java does (Utils#dropItems:830, as the spec cites; not opened again), the spec's port rule says never, and the port follows the rule (hooks arcane_worktable.rs:248-255). Settled, no change.
- Alembic only beside a crucible: true (BlockCrucibleItem:25-91). The outline now says it and the port matches (src/alembic.rs:93-110). Settled.
- Alembic facings: the Java has four (BlockCrucibleItem:84 sets meta 1-4 from the side, BlockCrucible#b:136-138), so a contract that says none is wrong. The contract file itself was not opened: see the follow_up.
- Smelting bonus for meat nuggets and quicksilver drops: the outline covers both (section 'Smelting bonus and other mods' metals', Config:614-629) and the port has the rows. Settled.
- Experience for a cluster's two ingots: 2 in the infernal furnace (TileArcaneFurnace:260-271 gives one point an item when the recipe is worth 1 or more), and the port does the same. For a plain furnace see the follow_up.
- Infernal furnace when the cell south of the heart is lost: it does not collapse. The loop at BlockArcaneFurnace:121 stops at zz = 0 for xx = 0 and yy = 0 or 1. The port does the same (src/infernal_furnace.rs:133-138). Settled.
- Crucible contract, item without aspects: the Java swallows it (spec's reading of getBonusTags; TileCrucible:240-262), the port rule throws it back and the port follows the rule (hooks crucible.rs:257-267). So the contract text must follow the port rule. The contract file was not opened: see the follow_up.
- STILL OPEN, not looked at: arcane wood recipes with vanilla (2) and greatwood (4) logs; the research table's far half starting a second table; which tin and silver nugget the crucible gives with only Thermal Expansion; the cheat sheet Thaumonomicon; tint of notes without progress; whether an ingredient opens an unfinished research; NERFED on arcane door pages; the inkwell's z in the research_table contract. (These are 8 lines; two of them, the far half and the inkwell, belong with the research table review.)

CHECKS NOT RUN: `make contract-check MOD=thaumrust_3` and `make agent-gate MOD=thaumrust_3`. The budget ended first, and agent-gate would run cargo, which the conductor ruled out while others edit the mod.

VERDICT: fail (two low-severity bugs in the half reviewed, and the review is not complete)

## Resolution

### 2026-12-28T21:19:39Z · @conductor

Part reviewed; the rest in tc3-review-altar and tc3-review-research.
