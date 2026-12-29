---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-2
---

# blood_magic: mimic drop absence cannot be asserted by a step

expect_item asserts presence only; a no-drop check would need an absence step

## Comments

### 2026-12-28T23:39:59Z · @subagent

[subagent] partial: Spectral phase block (countdown, click replaces it with a held block) and container (holds and returns a block), and the mimic (stores a block, draws it, counts down); lint blocked by meteor.rs in another lane.
Files: mods/blood_magic/hooks/src/glue/spectral.rs, mods/blood_magic/hooks/src/glue/mimic.rs
{"TEST": "bash scripts/qa/lint_hooks.sh blood_magic: my files compile; fails on mods/blood_magic/hooks/src/glue/meteor.rs:98 (no method height on acts::Engine), another lane's file. Lint run 3 of 3 used.", "HOOKS": ["BlockPart use_item_on (PhaseBlock, spectral_block) -> blood_magic:spectral_block -> held block id replaces it, consume_held, Success; sneak or non-block item -> None", "BlockEntityPart block_entity, block_entity_ticks, block_entity_tick (PhaseBlock) -> spectral_block -> ticksRemaining counts down, air at 0", "BlockEntityPart block_entity, block_entity_ticks, block_entity_tick (Holder) -> spectral_container -> Item string and ticksRemaining, returns the held block (air if none)", "BlockEntityPart block_entity, block_entity_ticks, block_entity_tick, block_entity_submit (Mimic) -> mimic_block -> countdown, air at 0; draws the stored block with draw.block (camouflage approach)", "pub create_phase, refresh_phase, contain (spectral.rs) and pub mimic (mimic.rs): for the sigil, phantom bridge and ritual lanes; #[allow(dead_code)] until they call them"], "GAPS": ["horizon: none needed from the engine for these; the gaps below are content and other lanes", "content: data/blood_magic/loot_table/blocks/mimic_block.json drops the mimic block item; the Java drops nothing (quantityDropped 0). Empty the pools (content file, not mine)", "content: mimic_block.json has no render_shape; camouflage's JSON hides its own model. Without it the mimic's own model draws beside the stored block", "sigil.rs and ritual.rs: no caller of create_phase, refresh_phase, contain or mimic yet; sigil/mimic.rs and sigil/spectral.rs are stubs", "spectral_block L2 (sides shown only where neighbour meta differs) not ported: the json's face culling is the engine default", "mimic: stored block's bounds, hardness and hit effects not ported (fixed hardness 2 and resistance 5 in json); reagent's omega effect on entities inside not ported (entity_inside hook and paradigms; no spell code stores a reagent)", "mimic Java bug: TEMimicBlock 7-arg createMimicBlockAtLocation calls itself (infinite recursion); not ported"], "fluid": "fluid.rs left as the stub: life_essence.json already gives sprite, tint, bucket and tick delay. canDisplace (L3) has no json key; FluidPlaceBlockEvent could express it but needs an is-solid check I did not verify. Not done.", "differences": ["phase and container store the block id (state included), not item meta", "container holds any block, not only fluids or blocks without an entity", "a freshly placed phase block has ticksRemaining 0 and goes on the first tick, as the Java does"], "CORE-NEEDS": []}
