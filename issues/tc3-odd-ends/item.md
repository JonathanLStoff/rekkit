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
blocked_by: ['@tc3-notes-tint']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: chunk regeneration keys, straw golems under glass, faint texels, research ties

# thaumrust_3: chunk regeneration keys, straw golems under glass, faint texels, research ties

Four small differences left over. For each: do it, or say why it is not one.

1. **Regeneration keys.** `ore_veins.json` and `biome_info.json` set `regen_key` before the chunk unloads: EventHandler:96-100 writes the current key on every save, so a chunk may be saved with the new key and never queued. Set it after the unload, as `chunk_regeneration.json` now does.
2. **Straw golems** (low). `golems/harvest.rs` `find()` lowers a drawn height to `Heightmap::MotionBlocking`; AIGotoGrownCrops.findGrownCrop:80-82 uses the world's height value, which goes by light, so cactus and glass do not count. Under a glass roof our golem rarely finds the crop.
3. **Faint texels.** Aura nodes now drop texels of alpha <= 0.1 (`node.wgsl`), as the original's alpha test does. The mod's Java turns the test off only in GUITicker, BlockRenderer, RenderSpecialItem, TileCrystalCoreRenderer:85-119 (rays), RenderEventHandler:182-245 (overlay) and UtilsFX:587-601. So the sparkle (31 percent of its texels are that faint), beams (17), runes (8) and bolts (6) lose theirs too: give their pipelines the same rule.
4. **Research ties.** `src/research/notes.rs` takes the first entry on a tie in the order of the entry tables; ResearchManager#findMatchingResearch:96-122 walks `ResearchList.research`, a `HashMap` by key. Walk ours in that order: Java 6/7's String hash, its supplemental hash (`h ^= (h >>> 20) ^ (h >>> 12); h ^ (h >>> 7) ^ (h >>> 4)`), the table size for this many entries (load 0.75, doubling from 16), buckets by index, and in a bucket the last one put first, with the reversal at each resize. A test with the real keys.

Acceptance: unit tests for 1, 2 and 4; `cargo test --locked` in both crates, `make check-mods MOD=thaumrust_3 COMPLETE=1` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/worldgen, mods/thaumrust_3/hooks/src/glue/entities/golems, mods/thaumrust_3/hooks/src/glue/render, mods/thaumrust_3/hooks/src/glue/aura_render.rs, mods/thaumrust_3/src/research, mods/thaumrust_3/content/assets/thaumrust_3/shaders, mods/thaumrust_3/content/data

## Comments

### 2026-12-28T23:40:13Z · @hook-engineer

[hook-engineer] done: Faint texels and research ties are done; the golem height and the ore_veins/biome_info key order were already in the tree. One contract scenario (world_generation, flat world) still sets the key before the unload: a follow_up.
Files: mods/thaumrust_3/src/research/hash_order.rs, mods/thaumrust_3/src/research/list.rs, mods/thaumrust_3/src/research/mod.rs, mods/thaumrust_3/src/research/notes.rs, mods/thaumrust_3/hooks/src/glue/aura_render.rs, mods/thaumrust_3/content/assets/thaumrust_3/shaders/pipeline/runes.wgsl, mods/thaumrust_3/content/assets/thaumrust_3/shaders/pipeline/node.wgsl (deleted: runes.wgsl now does the same)
STATUS: done
1. Regeneration keys: no change by me. A script over the steps showed every non-DEFAULT key in ore_veins, biome_info and chunk_regeneration is set after 'execute if loaded' fails. The exception is world_generation (follow_up). regen.rs marks a chunk when it loads or is regenerated, not at every save as EventHandler:96-100 does, so in our port a key set before the unload still queues the chunk. Existing unit test: a_chunk_without_the_current_key_is_regenerated_when_a_switch_is_on. I added none.
2. Straw golems: no change by me. harvest.rs find() already goes by the highest block that stops light, with the unit test a_crop_under_glass_comes_up_at_three_of_the_five_heights.
3. Faint texels: runes.wgsl now drops alpha <= 0.1 (sprite times colour), so everything that uses it does: node sparkle, core, bore and wand beams, runes, all bolts, and also wisps, flashes, scorches, mirror sheen and glass, and the aspect tags on jars. None of these is in the ticket's list of places where the Java turns the test off: RenderEventHandler:182-245 is the node meter of the HUD, not the tags, and UtilsFX:587-601 is drawGradientRect. The core's rays (TileCrystalCoreRenderer:85-119) have a texture of their own, not this shader, and are unchanged. The aura test that pinned the sparkle to the other shader is removed. NOT seen in the game: no client was run; the shader's code is that of the former node.wgsl.
4. Research ties: hash_order.rs is the Java 6 map; find_matching walks it. Our tables are in the original's registration order (85 of 85 compared with Config#initResearch). The expected order of the real keys in the test comes from a separate Python simulation. On POWER + FIRE a new player now gets NITOR, before ALUMENTUM. Java 7 grows its map at a slightly different moment, which could change the order inside a bucket; Java 6 is what is ported.
HOOKS: register_render_pipelines -> aura_render::pipelines -> all node sheets and the sparkle use the runes shader
GAPS: none
CHECK: cargo test --locked passes in both crates (mod 1039, hooks 581); make check-mods MOD=thaumrust_3 COMPLETE=1 pass; make agent-gate MOD=thaumrust_3 pass. The contract scenarios were not played.

## Resolution

### 2026-12-28T23:40:13Z · @conductor

Faint texels and research ties are done; the golem height and the ore_veins/biome_info key order were already in the tree. One contract scenario (world_generation, flat world) still sets the key befor
