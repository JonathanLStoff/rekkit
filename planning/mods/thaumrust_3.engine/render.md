# Rendering (thaumrust_3)

All client side. `CH` = `&dyn ClientHost`. Hooks take `(&self, host: CH, event: &mut XEvent<'_>)`, registrations `(&self, _: &RegistrationContext, event)`; all in the one `impl Hooks` of `lib.rs`. `BD` = `&mut dyn BlockEntityDrawContext`.

## 1. Blocks, entities, hand: `BlockEntityDrawContext` (blocks, colours 0xRRGGBB unless said)

- `push()`, `pop()`, `translate([f32; 3])`, `rotate_about(axis: [f32; 3], degrees: f32, pivot: [f32; 3])`, `scale([f32; 3])`.
- `cube(from: [f32; 3], to: [f32; 3], faces: [Option<CubeFace<'_>>; 6], tint: u32) -> bool`: texels (16 a block), faces down, up, north, south, west, east; `CubeFace { sprite, uv: Option<[f32; 4]> }`.
- `quad(sprite: &str, corners: [[f32; 3]; 4], uv: [f32; 4], tint: u32) -> bool`: corners top left, bottom left, bottom right, top right seen from the front; `uv` in texels of 16. The back shows too (no culling), so one side is enough. A texture's own alpha blends (below 0.1 nothing is drawn), in the order drawn and with depth written: draw the farthest first. `model_part`: the same shader.
- Sprite `thaumrust_3:entity/x` is `assets/thaumrust_3/textures/entity/x.png`. False = unknown sprite.
- `block(BlockKey, &[(&str, &str)]) -> bool`; `item(&ItemStack, ItemDisplayContext, owner_yaw: Option<f32>, seed: i32) -> bool`, `item_tinted(.., argb: u32)`.
- `terrain_model_colored(ModelRef, TerrainModelOptions<'_>, color: u32) -> Result<(), TerrainModelError>`: ARGB, alpha below FF is translucent.
- `fluid_box(&FluidStack, bounds: [f32; 6], FluidBoxOptions) -> Result<(), FluidBoxError>`; `FluidBoxOptions::new(render_bottom, uv_shrink_ratio)`, `.with_argb(u32)` (non-exhaustive, no literal); `r.fluid_key("minecraft:water")` in `register`. Ours: `glue/blocks/render_essentia.rs`.
- Sprites here come from `textures/{block,item,entity,gui}`, animated by their `.mcmeta`; `textures/animated/` is in no atlas (`quad`, `cube` answer false).
- `unlit(bool)` full bright; `set_shade(false)` no shading by direction; `set_light(u32)`.
- Time: `partial() -> f32`, `animation_time() -> f64` (ticks; for motion). `spin(axis, pivot, degrees_per_tick, phase)` until `still()`.

**Block entity:** `BlockEntityPart::block_entity_submit(&self, host: CH, event: &mut BlockEntitySubmitEvent<'_>)`; `pos, block, state, entity: &ModBlockEntity, draw: BD`. Origin: the lower north-west corner. The client sees only what is synced of `entity.nbt`.
- Drawn outside the block's own cell: also `block_entity_render_bounding_box`, set `event.bounds: &mut [f32; 6]`, else it is culled.
- A renderer apart from the block's own part: `r.block_entity_part_on_block(BlockKey, P)` (P also needs an empty `impl BlockPart`). It gets the hooks keyed by block (`block_entity_submit`, `block_entity_render_bounding_box`, `block_entity_client_ticks`), not those keyed by type (`block_entity_client_tick`). Ours: `glue/blocks/render_crystals.rs` (compiled, not played).
- The block's model is drawn as well. Leave it out with `"render_shape": "ENTITYBLOCK_ANIMATED"` inside `"properties"` of `horizon/block/<x>.json` (content; items keep the model).
- On the client `entity.items` is always empty: send what you draw in `block_entity_update_tag` (it has no host: compare `stack.item()` with `ItemKey`s kept in `register`). A menu click does not sync by itself: compare in the tick, then `game.sync(pos)`.
- A second part on our own type: `let t = r.block_entity_type_key("thaumrust_3:x"); r.block_entity_part(&t, P)`: gets the hooks keyed by type too, and `Unchanged` in its tick drops only its own edits. Ours: `glue/blocks/render_devices.rs` (compiled, not played).
- The state's facing (C): `host.block_state_string(event.state) -> Option<String>`, `minecraft:x[facing=east,..]`.
- `draw.item` is centred on the pose's origin; `ItemDisplayContext::None` is the bare model: a flat item faces +z, a sixteenth thick.
- A gradient or a texture made in code: `host.create_dynamic_texture(&id, w, h, &rgba)` only with a world open: in `client_tick_post` once `local_player()` is some (ours: `glue/client/ray_texture.rs`). The first `model_baking_completed` is still in the Setup phase: the call is refused and the rest of the listener skipped. Then `host.render_assets().entity_translucent(&id) -> RenderTypeRef`, `draw.textured_quad(type, corners, uv 0 to 1, tint) -> bool`. Java's `Random`: `mod_api::LegacyRandom::new(seed: i64)`.
- Use: `mods/railcraft/hooks/src/glue/engines.rs:410`; a beam `mods/buildrust/hooks/src/glue/laser.rs:158`.
- Client state for one block entity: keep it by its `BlockEntityRef` (`event.block_entity` in the client tick equals `host.block_entity(host.level(host.dimension())?, pos)?`; one reloaded or replaced is another, and `.data(host)` of one gone is `None`). `screen_draw_v2` (`event.pos`) tells which one the open menu is of. Ours: `glue/blocks/render_infusion_altar.rs` (compiled, not played).

**Entity:** `fn register_entity_renderers(.., event: &mut RegisterEntityRenderersEvent<'_>)`: `event.renderers.register("thaumrust_3:wisp".into(), Arc::new(Wisp))`;
`trait EntityRenderer { fn submit(&self, entity: &EntityRenderState, draw: BD) -> Result<(), String>; }`
- `EntityRenderState { id, partial, age, yaw, pitch, living: Option<LivingRenderState>, item: Option<ItemRenderState>, values }`. `LivingRenderState { body_rot, y_rot, x_rot, walk_animation_pos, walk_animation_speed, scale, .. }`.
- Starts at the feet, not turned: `rotate_about([0.0, 1.0, 0.0], -yaw, [0.0; 3])` first.
- No host here; pass state in by `register_entity_render_state_modifiers`: `event.modifiers.register(type, Arc::new(M))`, `trait EntityRenderStateModifier { fn modify(&self, host: CH, entity: EntityRef, values: &mut EntityRenderStateValues) -> Result<(), String>; }`; read with `entity.values.get(key) -> Option<&Tag>`.
- Layer on a vanilla body: `register_entity_layers`, `trait EntityRenderLayer { fn submit(&self, entity: &EntityRenderState, parts: Option<&PosedParts>, draw: BD) -> Result<(), String>; }`; `draw.model_frame()` first. Tint a living entity: `render_living_tint`, `event.tint`.

**Java models:** `MeshDefinition::add_or_replace_child(parent: PartId, name, CubeListBuilder, PartPose) -> PartId`, `CubeListBuilder` with `.tex_offs(u, v).add_box(origin: [f32; 3], size: [f32; 3])`, `PartPose::offset(x, y, z)`, `LayerDefinition::create(mesh, width: u32, height: u32).bake_root() -> ModelPart`. Turn `part.get_child_mut("leg")` (`x_rot`, radians) and `draw.model_part(&ModelPart, sprite: &str, tint: u32) -> bool`. Bake once, clone to pose. Java's frame has y down: `scale([1.0, -1.0, -1.0])`, `translate([0.0, -1.501, 0.0])` before it.

```rust
struct Dart;
impl EntityRenderer for Dart {
    fn submit(&self, entity: &EntityRenderState, draw: &mut dyn BlockEntityDrawContext) -> Result<(), String> {
        draw.rotate_about([0.0, 1.0, 0.0], -entity.yaw, [0.0; 3]);
        draw.rotate_about([1.0, 0.0, 0.0], entity.pitch, [0.0; 3]);
        draw.cube([-0.5, -0.5, -4.0], [0.5, 0.5, 4.0], [Some(CubeFace::new("thaumrust_3:entity/dart")); 6], 0xFF_FFFF);
        Ok(())
    }
}
```
After `how-to/client/entity-renderers.md:14`; not compiled.

- Pixels of one of our own textures (C): `texture_sprites` and `sprite_pixels` know only the block arrays, never `entity/x`. Register the PNG a second time in `register_runtime_sprites(&self, _: &RegistrationContext, event)`: `event.sprites.push(RuntimeSprite { atlas: TextureAtlas::Blocks, id, png: include_bytes!(..).to_vec() })`, id `thaumrust_3:block/x` (not an existing texture; at most 256x256 and 256 KiB), then `host.texture_sprites(&["thaumrust_3:block/x"])`. Ours: the golems' cracks at ten strengths, `glue/entities/golems/render.rs` (compiled, not played).
- A `ModelPart` with a dynamic texture: `model_part` takes sprites only, so draw its `polygons` (`vertices` {pos in texels, u, v}, `normal`) with `textured_quad`, after its own offset and turns z, y, x; same file, `draw_cracks`.

## 2. First-person hand

- `fn render_hand(&self, host: CH, event: &mut RenderHandEvent<'_, '_>) -> Flow`: `render: &mut HandRender { player: u128, hand, stack: Option<&ItemStack>, partial, interpolated_pitch, swing, equip, packed_light, translation, rotation, scale, .. }`, `draw: BD`. Return `Continue` unless `render.stack` is yours. `Cancel` removes only the default geometry.
- View space in blocks, +x right, +y up, -z into the screen. `render`'s pose moves the default geometry, `draw`'s pose moves yours.
- Arm skin: `host.local_player_arm_skin() -> Option<(&str, bool)>` (true = slim), then `model_part(&arm, skin, 0xFF_FFFF)` with `host.bake_layer("minecraft:player#main" or "minecraft:player_slim#main") -> Option<ModelPart>`, `.get_child("right_arm")`, its `z_rot = 0.1`. Bake once.
- `render.swing` is 0 to 1, `render.equip` 0 when fully raised (Java's 1 - equipped progress). `textured_quad` draws nothing in the hand; `quad` and `set_glint` do.
- Held in both hands like a map: `glue/client/held_items.rs`, `in_both_hands(host, event, item, |draw, tilt| ..) -> bool`, a square 0 to 2, y down. Ours: `held_thaumometer.rs` (compiled, not played).
- Text, also in block entities and entities: `draw.text(&Text, at: [f32; 2], color: 0xRRGGBB, glowing: bool, outline: Option<u32>) -> Result<f32, TextFormError>`, one line, a unit a font pixel, y down, read from negative z of an unflipped pose; `draw.text_width(&Text) -> Result<f32, _>`. Wrap with `host.text_split`. `quad` takes `thaumrust_3:gui/x` sprites as well, always opaque (tint is RGB). Ours: `held_notes.rs` (compiled, not played).
- The player's view: `host.local_rotation() -> Option<[f32; 2]>` (yaw unwrapped, pitch); the eye: `host.camera()?.position` (first person).

## 3. HUD

- `fn register_gui_layers(.., event)`: `event.layers.push(GuiLayer { id: "thaumrust_3:goggles".into(), placement: GuiLayerPlacement::AboveAll })` (or `BelowAll`, `Above(String)`, `Below(String)`).
- `fn gui_layer_draw(&self, host: CH, event: &mut GuiLayerDrawEvent<'_>)`: `layer: &str, draw: &mut dyn DrawContext`. Check the id. Drawing calls: screens.md section 3; `draw.size()`.
- `host.local_player() -> Option<PlayerRef>`; worn: `living.equipment(host, EquipmentSlot) -> Option<ItemStack>`.
- Is a screen open (C): `host.current_screen() -> Option<ScreenIdentity>`, `None` in normal play. Ours: `glue/client/goggles_hud.rs` (compiled, not played); its `worn(host)` tells whether the local player wears the goggles.
- Eyes in water (both sides): `entity.is_under_water(host) -> Option<bool>`; `is_in_water` is any part of it. Ours: `glue/client/wand_hud.rs` (compiled, not played).
- Over everything, open screens and F1 too: `fn gui_render_post(&self, host: CH, event: &mut GuiRenderPostEvent<'_>)`, drawing with `event.batch: &mut dyn DrawContext`. It also fires in the main menu: ask `host.local_player()` first. Ours: `glue/blocks/research_popup.rs` (compiled, not played).
- `host.translate(key: &str) -> Option<String>` (C): a lang key's text in the player's language. The game's 160x32 toast box is the sprite `minecraft:toast/advancement`.

## 4. In the world without a block or entity (nodes, bolts, beams)

- `fn submit_custom_geometry(&self, host: CH, event: &mut SubmitCustomGeometryEvent<'_>)`: `view: &WorldRenderView { camera: [f64; 3], partial_tick, game_time }`, `draw: &mut dyn WorldDrawContext`. World coordinates (f64), 0xAARRGGBB, unlit, alpha works.
- `lines(&[WorldLine]) -> Result<(), DrawError>`; `WorldLine::new(from, to, color, width: f32, WorldDepth)`. `quads(&[WorldQuad])`; `WorldQuad::new(corners: [[f64; 3]; 4], color, WorldDepth)`. No texture. `WorldDepth::{Tested, ThroughWalls}`.
- Textured or additive: a pipeline. In `register_render_pipelines`: `event.pipelines.push(RenderPipeline::new(id: Identifier, shader: Identifier, PipelineBlend::Additive, WorldDepth::Tested).textured(PipelineTexture::Sprite(Identifier)).optional())`; shader `assets/thaumrust_3/shaders/pipeline/<x>.wgsl`:
  `fn pipeline_fragment(input: PipelineInput) -> vec4<f32> { return pipeline_texture(input.uv) * input.color; }`
  Resolve in `client_setup` and again in `client_resources_reloaded`: `host.render_assets().render_pipeline(&id) -> Result<RenderPipelineRef, RenderPipelineError>`. Draw: `event.draw.pipeline_quads(pipeline, &[PipelineQuad { corners, uv: [[f32; 2]; 4], color }]) -> Result<(), PipelineDrawError>`; `PipelineQuad::spanning(corners, color)`, then set `.uv`. `pipeline_texture` repeats: `uv` beyond 0 to 1 starts the sprite again. Quads show from both sides; corners top left, bottom left, bottom right, top right. Ours: the runes, `glue/client/particle_block.rs` (compiled, not played).
- Aura nodes and the sparkle between two of them: `glue/aura_render.rs` (`transfer(h, from, to)`; compiled, not played). A pipeline writes no depth unless asked, and a layer must be its own `pipeline_quads` call to lie over the one before.
- Face the player: corners from `host.camera() -> Option<Camera>`; `view: [f32; 16]` by columns, so right is `view[0], [4], [8]`, up `view[1], [5], [9]`.
- A pipeline's own data: `.reads_buffer("name", bytes: u32)` (a multiple of 16; in the shader `name: array<vec4<f32>>`), filled in the draw with `event.draw.write_pipeline_buffer(pipeline, 0, offset, &bytes) -> Result<(), PipelineDrawError>`. The way to a texture chosen at run time. Ours: the bore's crumbs, `glue/client/particle_bore.rs` (compiled, not played).
- A pipeline's fragment also gets `input.position: vec3<f32>` (the point in blocks from the camera) and `front_facing`; `input.color` and `pipeline_texture` are decoded with a power of 2.2, the result is encoded again before the blend, so `Additive` adds colours as the screen shows them. Many layers fit in one quad: loop in the shader (`textureLoad`, no derivatives). Ours: `glue/blocks/render_starfield.rs`, `starfield.wgsl` (shader validated with naga, not played).
- What the player looks at (C): `host.crosshair_target() -> Option<CrosshairTarget>`; `CrosshairTarget::Block { pos: BlockPos, state, hit: BlockHit { point, face, .. }, .. }` or `Entity { .. }`. World text: `event.draw.text(&WorldText::new(at, text, argb, depth).scale(f32))`, always facing the camera; pipeline quads are drawn after a stage's plain quads and lines (for text: UNCONFIRMED), so digits over a textured icon are a second pipeline, submitted after it. Ours: `glue/items/worn_draw.rs`, `digits.wgsl` (compiled, not played).
- `host.block_states().is_solid_render(state) -> Option<bool>`: an opaque full block (the original's `isBlockOpaqueCube`).
- Any block's texture (C): `host.block_sprites(&[BlockState]) -> Vec<Option<BlockSprites>>` (`sides: [Vec<FaceSprite>; 6]` down, up, north, south, west, east; `particle: Option<SpriteRef>`), `host.sprite_pixels(&[SpriteRef]) -> Result<Vec<Option<Vec<u8>>>, String>` (square RGBA, any edge; slow: once a block, again after a reload), `host.block_tint_color(state, tint_index, pos) -> Option<u32>`.
- Light and walls (C): `level.brightness(host, LightLayer::Sky, pos) -> Option<i32>`, `level.get_sky_darken(host) -> Option<i32>`, `host.block_collision(pos) -> Vec<[f64; 6]>` (local to the block).
- Limit: 4,096 lines and quads each a view, all mods.
- A block whose shape depends on its neighbours (`register_block_state_models` picks one model a state and sees none): `add_section_geometry(&self, _: &RegistrationContext, event: &mut AddSectionGeometryEvent<'_>)`, `event.renderers.register(Arc::new(R))`, `trait SectionGeometry { fn add(&self, origin: [i32; 3], context: &mut dyn SectionGeometryContext); }`. Quads in the chunk mesh, not of the 4,096: `context.add(sprite, SectionQuad { positions (0 to 16 in the section, counter-clockwise), uvs (0 to 1), color: ARGB, light: [sky, block], translucent }) -> bool`; `context.level()`: `block_state(pos)`, `brightness(layer, pos)`, the chunk and its 8 neighbours. No host, asked on worker threads for every section, also of air; shade it yourself. One bad quad refuses the whole section.
- Leave a block's model out of the world from code: part hook `block_render_visibility(&self, host: CH, event)`, `event.hidden = true`, asked for each state when a world is joined, before meshing; the section geometry still reads the real state. All states: `host.block_keys()`, `host.block_states().states_of(key)?.iter()`. Ours: `glue/blocks/render_flux_goo.rs` (compiled, not played).

## 5. Particles

- Own type: sprite set in `assets/thaumrust_3/particles/<x>.json`; motion in `register_particle_providers`: `event.providers.register("thaumrust_3:x".into(), Arc::new(P))`, `trait ParticleProvider { fn tick(&self, particle: &mut ModParticle); }`; `ModParticle { position, previous, velocity, age, lifetime, size, rgba: [f32; 4], frame, removed, state: [f64; 4] }`. No host, no level; alpha by `rgba[3]`.
- Spawn (C, `&mut dyn ClientHost`): `host.add_particle(&ParticleOptions, at: [f64; 3], velocity: [f64; 3]) -> bool`; `add_particle_data(&ParticleOptions, data: [f32; 4], at, velocity) -> bool`. `data` arrives as `ModParticle::state`; only for a mod's own type.
- Spawn (S): `level.send_particles(host, &ParticleOptions, state: Option<BlockState>, at, spread: [f64; 3], speed: f64, count: i32) -> bool`.
- Options: `ParticleOptions::simple(key)`, `colored(key, rgba)`, `dust(key, rgb, scale)`, `item(key, layers)`, `block(key, sprite, tint)`; `key: ParticleKey` from `r.particle_key("minecraft:smoke")` in `register`. `ParticleOptions::named` (in the guide) does not exist. It takes our own ids too.
- Ours (compiled, not played): `glue/client/particles.rs` (types, groups, count, sight, draws), `particle_light.rs` (sparkle, wisp, arc). A new type: a line in `TYPES`, its json, its provider.
- Blend: `register_particle_groups(&self, _: &RegistrationContext, event: &mut RegisterParticleGroupsEvent<'_>)`, push to `event.groups` a `ParticleGroup { id, blend, particles }`; `ParticleBlend::{Opaque, Translucent, Additive}`. A type is in one group only.
- Server with data: `host.level_send_particles_data(level, &options, data, at, spread, speed, count)`. It cannot know a client's particle setting: make them in `client_tick_post` instead.
- Setting (C): `host.graphics_options().particles` (0 all, 1 decreased, 2 minimal). There is no fancy or fast setting.
- Traps: `ParticleOptions::color` and `scale` do nothing for a mod's type (send them in `data`). A particle may be drawn before its first tick, with the json's size: give it `"size": [0.0, 0.0]`. `size` is the half width. The provider's `age` is 1 in the first tick.
- Limits of a mod's particle: lit by the world (no full bright), none beyond 32 blocks or on minimal, a third dropped on decreased, no collision, only its json's sprites (never a block's texture). A quad that must not face the player is no particle: a pipeline (section 4).
- The engine never moves by a provider's `velocity`, so it can keep three more numbers; it sets `previous` to `position` before each tick. `host.is_paused()`, `host.dimension() -> &str` (C) for particles kept by the mod itself.
- json `horizon:behaviour` keys: velocity, velocity_jitter, animation (age, loop, random, first), frame_ticks, gravity, friction, lifetime, size, alpha; any other key voids the whole block.

## 6. Tints

- Block: `register_block_tint_sources`: `event.sources.register(vec![TintLayer::Source(Arc::new(T))], vec!["thaumrust_3:x".into()])`, `trait BlockTintSource { fn color(&self, state: &BlockState, metadata: &dyn BlockMetadata) -> u32; }`. The model face needs a `tintindex`.
- Item: `item_tint_source`: `source: &str, config, stack, color: u32`; name it in the item's model JSON and push it to `event.sources: &mut Vec<String>` in `register_item_tint_sources`.
- Item drawn from code (posed, tinted models by its stack; every display context): `items/<x>.json` = `{"model": {"type": "minecraft:special", "base": "<model with the display>", "model": {"type": "thaumrust_3:x"}}}`; global `register_special_model_renderer(&self, _: &RegistrationContext, event: &mut RegisterSpecialModelRendererEvent<'_>)`: `event.renderers.register("thaumrust_3:x".into(), Arc::new(R))`, `trait SpecialModelRenderer { fn extract(&self, host: CH, stack: &ItemStack, config: &Tag) -> Result<Vec<SpecialModelPart>, String>; }`; `SpecialModelPart::new(model).with_transform([f32; 12] row-major 3x4, blocks).with_tints(vec![ARGB])`. Asked once a stack; `register_with_context(kind, SpecialModelContext::FRAME, r)` for each frame. Trap: a missing model refuses the whole answer. Ours: `glue/items/essentia_jar.rs` (compiled, not played).

## 7. Cannot, and the way round

- Alpha from code on `quad`, `cube`, `model_part` (RGB tint): put it in the texture, or use `terrain_model_colored`, `item_tinted`, `fluid_box`, or a pipeline.
- Additive blend in a block entity or entity: only `submit_custom_geometry` with a pipeline has it.
- Pipeline textures: block or item atlas sprites only (`textures/block`, `textures/item`; not `textures/particle`): one sheet, a cell by `uv`. Sampled nearest at mip 0, so cells do not bleed.

## Entity textures

Whole original sheets in `textures/entity/<name>.png`, used as `thaumrust_3:entity/<name>`.

- Clay Golem, Advanced Clay Golem: `golem_clay`
- Stone Golem, Advanced Stone Golem: `golem_stone`
- Iron Golem Guardian: `golem_iron`
- Wood Golem: `golem_wood`
- Straw Golem: `golem_straw`
- Tallow Golem: `golem_tallow`
- Every golem, over its own sheet: `golem_decoration` when it wears decorations (`ModelGolemAccessories`), then `golem_damage` when hurt (its own model, alpha 1 - health share). What it carries is drawn with that item's own texture.
- Angry Zombie, Giant Angry Zombie: `bzombie`; villager form `bzombievil`
- Firebat: `firebat`
- Frost Shard: `frostshard`
- Wisp: `wisp` (4x4 frames, frame age % 16, tinted by aspect, additive); its core is cells 24 to 39 of the 8 wide `particles.png` sheet, here already as `textures/gui/hud_particles.png`. A pipeline cannot sample either folder (section 7): it draws `textures/block/wisp` and `wisp_core`.
- Additive quads that face the player, and bolts: `glue/client/glow.rs` (`Glow`: a sprite, its pipeline, `draw`), `glue/client/lightning.rs` (`add(host, from, to, speed, multiplier, colors)`), `glue/entities/mobs/wisp_look.rs` (compiled, not played). `Glow` only adds light: a dark bolt (type 5) has its own `Translucent` pipelines, and `Bolt` lives 2 to 4 ticks after it arrives, a longer life is counted outside it: `glue/client/node_sparks.rs` (compiled, not played).
- Golem Dart: none of the mod's; vanilla's arrow (1.4.7 `/item/arrows.png`), tinted 0.5, 0.5, 0.6. Trap: `quad`, `cube` and `model_part` know vanilla's sprites without `minecraft:`: `entity/projectiles/arrow`. Ours: `glue/entities/golems/darts.rs` (compiled, not played).
- Magic Item, Following Item: none; the item's own texture (Magic Item adds untextured white to magenta rays).
- Alumentum: none; its renderer draws nothing.
- Flying Carpet: deferred, `carpet.png` not brought over.
