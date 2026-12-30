---
created: 2026-11-12
updated: 2026-12-27
type: epic
status: in-progress
priority: normal
labels:
- mod
- mod:rusty_nether_ores
- needs:rekkit_core
- path:mods/rusty_nether_ores
- tier:Std
- wave:2
beads_id: rk-vs29
---

# rusty_nether_ores

rk-aol

## Beads import

- Beads id: `rk-vs29`
- Beads status: `open`
- Beads priority: `2`
- Beads type: `epic`
- Created (Beads): 2026-11-07T05:45:29Z

## Comments

### 2026-12-27T22:30:41Z · @conductor

9 spec parts grouped into 3 spec-writers (A blocks+items, B entities+ore gen, C other): the mod is ~2,300 lines of Java, and one agent per part would cost ~1.4M tokens. Decisions on the spec's questions are in its section 9.

### 2026-12-27T22:38:49Z · @conductor

Contract tickets: the 7 blocks2-tests-a-* go to one test-smith and the 7 blocks2-tests-b-* to a second, neither told of the other (near-identical ores, one template each); the two-writer rule and make contract-compare stay as they are. Iridium: the ore drops itself, as the original does when no mod registers ingotIridium. blocks2-hazards must also be after the armed_ore and hellfish tickets.

### 2026-12-27T22:53:43Z · @conductor

hooks/src/lib.rs is fully wired by the scaffold: it forwards block_drops (drops), player_destroyed_block and block_changed (hazards, then hellfish), entity_invulnerability_check, entity_join_level, finalize_spawn, register_entity_renderers (hellfish). BlockPart methods (exp_drop, on_block_exploded, on_destroyed_by_player) and the EntityPart tick are attached in each module's own register(r, ctx). So no code ticket edits lib.rs, and drops, hellfish and veins need not wait for entities-armed-ore.

### 2026-12-27T23:05:05Z · @conductor

Contract sets compared: 95 differences, 94 of them the spec/attributes labels only set B wrote (checked equal to the outline) and nether_gold_ore's not_vanilla note only set A wrote (true in the Java: BlockNetherOres). No factual conflict, so no third writer. Aligned and merged.

### 2026-12-27T23:38:44Z · @conductor

hellfish_netherrack is in vanilla's Building Blocks tab as in the original: outline entry vanilla_tab, hook edit_creative_mode_tab_contents; pack_mod's completeness rule reads both. pack_mod also accepts horizon/entity_type now.
