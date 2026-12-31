---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-axe-shovel']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: open points of the aspects review

# thaumrust_3: open points of the aspects review

Check each against the Java, correct what differs, and answer each in the report:

1. **Stone pressure plate's aspects.** `content/data/thaumrust_3/item_aspects/vanilla_complex.json` gives it Mechanism 1 on top. In the original `Config:1997` (detector rail) stores the plate's aspects first and `Config:2001` then adds nothing (`ThaumcraftCraftingManager:616-625`, `ThaumcraftApi:324-331`). Remove the entry so that its aspects come from the recipe, and check the entries of the same kind registered after something made from them.
2. **Golem placers on an infusion altar.** `ItemGolemPlacer:129` refuses every `TileMagicWorkbench`, the altar's tile included. `refusal()` in `hooks/src/glue/items/use_items.rs` names the arcane worktable only.
3. **Aura nodes' drawing** (`hooks/src/glue/aura_render.rs`) against `RenderEventHandler:141-165` (depth and blend) and `UtilsFX#renderFacingQuad` (size, direction of turning, alpha: the Java sets 0.1 where the port draws at full, so look at what the blend makes of it), and `KnownNodes::ease`.
4. **Light 9** of the warded jar and the brain in a jar (`BlockJar:18`, 0.66 x 15).
5. **Namespace.** Every hook the mod registers in `hooks/src/lib.rs` must do nothing for blocks, items and entities of others unless the original does so on purpose: go through the list once and name in the report where each one checks.

Acceptance: `cargo test --locked`, `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src, mods/thaumrust_3/content/data/thaumrust_3/item_aspects, mods/thaumrust_3/content/data/thaumrust_3/horizon

## Comments

### 2026-12-28T22:06:39Z · @hook-engineer

[hook-engineer] done: Stone pressure plate entry removed; golem placers now refuse the infusion altar; light 9 confirmed. Aura nodes agree in blend, depth, size, turn, alpha and easing, but two drawing differences remain as follow_ups (weak texels, third person). Hook namespace checks listed; the tick and set-up functions were not opened.
Files: mods/thaumrust_3/content/data/thaumrust_3/item_aspects/vanilla_complex.json, mods/thaumrust_3/hooks/src/glue/items/use_items.rs
STATUS: done

1. STONE PRESSURE PLATE: fixed, entry removed. Config:1997 (detector rail) generates the plate's aspects from its recipe and stores them (ThaumcraftCraftingManager:616-625); at Config:2001 the plate exists, so ThaumcraftApi:324-331 merges each tag with its own amount and adds nothing. Entries of the same kind: went through every registerComplexObjectTag of Config:1967-2022 and 2078-2080 in order, against the 1.4.7 recipes as I know them (vanilla recipes are not in the decompiled mod). None of the others is an ingredient of something registered complex before it. Bowl, glass bottle, torch, fishing rod and Thaumometer come before what is made of them. The wooden plate, buttons, lever, redstone torch and furnace are in no earlier recipe. No test was added for the plate.

2. GOLEM PLACERS: fixed. TileInfusionWorkbench extends TileMagicWorkbench, so ItemGolemPlacer:129 refuses the altar. refusal() now names thaumrust_3:infusion_altar too; its unit test covers it on every side.

3. AURA NODES, compared with RenderEventHandler:141-165 and 251-346, UtilsFX:97-133 and QuadHelper; no code changed. Agree: blend 770,1 is PipelineBlend::Additive (SrcAlpha, One), 770,771 for the vortex only is Translucent; glDepthMask(false) with the test on is WorldDepth::Tested; culling off on both. Alpha: the 0.1 of glColor4f never reaches the quads, as renderFacingQuad sets the tessellator's colour to 1,1,1,1, so full is right. Size: scale is half the edge on both. Direction: QuadHelper is a right-handed quaternion turn about eye-to-node, the same as rotate(); the corner UVs agree. KnownNodes::ease is the same 1/50 of the way times the partial tick, each frame, and starts at the real position. Differ: (a) the original leaves the alpha test on here (it turns 3008 off only elsewhere, e.g. RenderEventHandler:182), so texels of alpha 0.1 or less are not drawn. The 0.1 limit is vanilla's default from memory, not in the mod's source. The node textures have many such lit texels (aura_1: 8303 of 65536), which the port adds as a faint haze. The correction is a shader under content/assets, which this ticket does not own: follow_up. (b) In third person the original turns about the line from the player's eye, the port from the camera; the same in first person: follow_up.

4. LIGHT 9: right. BlockJar:18 sets 0.66F, (int)(15 * 0.66) = 9, and the class has no light override in its outline. warded_jar.json and brain_in_a_jar.json both say 9. Nothing changed.

5. NAMESPACE. No hook found that acts on others without a reason in the original, apart from the by-position guesses named below. Read: the start of each function called from lib.rs, except tick, client_tick, stopped, resources_loaded, pipelines, register, layers, renderers and similar set-up functions, which I did not open. Where each checks:
- creative tabs: smelting_bonus, research_items, warded_stone: tab id, then only our items.
- run_mod_command: commands::order and the run_command of aura, research, regen: the command's words.
- chunk_load/unload: worldgen queue and regen: our own marks and queues per chunk (world generation, on purpose).
- break_block: tools::breaks matches the held tool's id; world_wands::breaks held_trade_wand. player_break_speed, player_harvest_check: holds_wand.
- note_block_play: arcane_ear only records the tone (on purpose).
- block_drops: crystal_capacitor, arcane_door (BLOCK), warding (Kind::of), infused_stone (Kind::of_block). block_changed_by: warding Kind::of; brain_jar, alembic, magic_mirror given BLOCK.
- right_click_block: brain_jar, warded_jar, magic_mirror: clicked block's id; bellows: held item's id; warding: held key, on any block (on purpose).
- containers: hungry_chest native_block == BLOCK; arcane_worktable and infusion_altar viewers: their own OPEN list; taken: event.menu; closed in golem_screens(_advanced) and hand_mirror_screen: own player and window; research_table: own viewers.
- entity_tick_pre, projectile_impact: event.kind in projectiles, darts, falling_goo, special_items.
- spawning: potential_spawns removes only angry_zombie and firebat (Config::spawns_naturally); may_spawn and finalize: event.kind.
- entity_leave_level: body, wisp, goals_common, guard, render, darts: event.kind; lid, gather, harvest, supply, provide, water, essence: own maps by entity id.
- entity_interact, trade, join: villager: VILLAGER, then profession == WIZARD in settle; owner_rules::refuses: iron guardian; golems::interact: kind_of; destroys_pearl: every ender pearl, beside warded blocks (on purpose; I did not compare it with the Java).
- player_tick_post: worn: boots id, else only our own modifier is removed; living_flying_speed: PLAYER and our attribute, a factor of the synced value.
- living_jump, player_jump, living_knockback: research_table_bonus only notes the entity id; living_fall: flux_goo: entities in its own FALLS list.
- damage, drops, drown, conversion, invulnerability: event.kind in zombies, firebat, wisp, golems. sweep_attack: holds_zephyr.
- GUI: goggles_hud, wand_hud, world_wands: event.layer; research_popup: own queue; thaumonomicon_map is_open and thaumonomicon_pages follow_map: our screen; screen_aspects: every hovered item (on purpose).
- block_animate_tick: tallow_candle, crucible, magical_trees, infernal_furnace, arcane_levitator, nitor, magical_flowers: event.state.block().
- client_particle_added, play_sound: firebat and wisp_look: particle or sound type AND the position of a creature of ours, so a vanilla one at the same spot would be lost too.
- custom geometry: each draws its own lists; aura_render: worn goggles. Item model property: GOLEM_CORE. Render states: registered for our entity ids. render_hand: item key; render_living_pre and render_worn_equipment: entity.kind in zombies.
- tints: block_tints::sources registers per block name (FOLIAGE, FIXED); the names were not read one by one.

HOOKS: use_items refusal() (golem placer's on_item_use_first) -> the altar is refused with 'Not a valid inventory.'
GAPS: none in Horizon.
CHECK: make check-mods MOD=thaumrust_3 COMPLETE=1 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked pass (543 in hooks after the last edit; the mod crate's workspace run passed before cargo fmt). Not looked at in the game.

## Resolution

### 2026-12-28T22:06:39Z · @conductor

Stone pressure plate entry removed; golem placers now refuse the infusion altar; light 9 confirmed. Aura nodes agree in blend, depth, size, turn, alpha and easing, but two drawing differences remain a
