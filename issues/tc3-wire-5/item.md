---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: research table bonuses, golem, wand and pickaxe wiring

Open ends the other tickets left; each one's detail is in issues/<name>/item.md. Some may be done already: check first, with one search each.
- the altar's block entity must call infusion_altar_sources (thaumcraft-3-altars)
- research_table_bonus must hand over its bonuses (thaumcraft-3-research-31)
- research_table_bonus must register with research_table::bonuses_with (thaumcraft-3-research-35)
- research_table_screen must draw the aspects, buttons and tooltips (thaumcraft-3-research-32)
- research button must look unusable during the 150 ms after a press (thaumcraft-3-research-34)
- the research popup should use thaumonomicon_map::icon_item (thaumcraft-3-research-33)
- call the shared wear functions from the wands (thaumcraft-3-call-24)
- Pickaxe of the Core calls glue::items::worn_draw::found (thaumcraft-3-pickaxe-2)
- the sparkle message has no count, so every caller shows 5 sparkles (thaumcraft-3-sparkle)
The original's Java decides what is right.
Done: every line is true or answered in your report; cargo test --locked passes in both crates; `make check-mods MOD=thaumrust_3` passes.

## Comments

### 2026-12-28T18:07:17Z · @hook-engineer

[hook-engineer] done: All nine open ends are settled: six were already wired, three were done here (popup icon, research button during the 150 ms, sparkle count). Both crates' tests, clippy, check-mods and agent-gate pass. Nothing was played in the game.
Files: mods/thaumrust_3/src/net.rs, mods/thaumrust_3/src/items/growth_hoe.rs, mods/thaumrust_3/src/items/earthmover.rs, mods/thaumrust_3/hooks/src/glue/net_effects.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_structure.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_popup.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_table_screen.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/items/world_wands.rs, mods/thaumrust_3/hooks/src/glue/worldgen/infused.rs, mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs
STATUS: done
HOOKS:
- altars: already wired. infusion_altar.rs calls sources::load, find, tick, take and store. Slot order agrees with the contract: output 0 at (132, 28), wand 1 at (132, 61).
- research-31, research-35: already wired. research_table_bonus::register calls bonuses_with.
- research-32: already wired. research_table_screen::register calls look_with and draws the aspects, buttons and tooltips.
- research-34: done here. research_table::paused(); the screen draws the button unusable while it is true (GuiResearchTable:145-153).
- research-33: done here. The popup draws thaumonomicon_map::icon_item, so a metal's nugget falls back to the tags as on the map.
- call-24: already wired. attack_wands and world_wands call wear and wear_slot.
- pickaxe-2: already wired. The server's look sends Message::CoreAspect; the client's tools::shown calls worn_draw::found.
- sparkle: done here. Message::Sparkle and net_effects::block_sparkle take a count: tilled block and grown sapling 2, bone meal 3 (ItemElementalHoe:49,65,70,75), shovel 4 (ItemElementalShovel:60,66), all others 5 (PacketHandler:280, TileCrucible:368).
- Also fixed: colour -1 (the crucible) went to the client's sparkle as kind -1; it is now a random kind for each sparkle (UtilsFX:31).
- The ticket's title names a golem, but none of its nine lines does: no golem code was looked at.
OUTSIDE THE TICKET: while I worked, the placed_feature JSON gained thaumrust_3:not_flat as its first placement (what tc3-flat-worlds asked for), which broke one test each in worldgen/infused.rs and worldgen/silverwood.rs that read placements by position. I changed those two tests to find placements by type and to expect not_flat; the count, height and chance they check are the same.
One check-mods and agent-gate run in between failed on content/assets/minecraft/atlases/blocks.json (outside owned namespaces), a file dated 13:04 that is not mine and that I did not touch; the last run of both passes.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-28T18:07:17Z · @conductor

All nine open ends are settled: six were already wired, three were done here (popup icon, research button during the 150 ms, sparkle count). Both crates' tests, clippy, check-mods and agent-gate pass.
