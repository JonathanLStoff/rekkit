### Block in flight look
`RenderBlock` (all of it), for the `block` entity. The mod registers no blocks of its own.
- Drawn as the block with its metadata, full size (1.0, so 0.0375 past the 0.925 box on every side), its middle on the middle of the entity. It never turns or tumbles, whatever the entity's yaw. White, lit by the light where the entity is.
- Drawn in its item form: a chest shows the chest model, closed; a spawner shows only its cage.
- Shadow radius 0.5 (`RenderBlock#<init>`). `EntityBlock#R` returning 0 is the shadow's height offset, so the original has a shadow; the port defers it (horizon-declared-general).

### Block in flight look on Horizon
Module `mods/gravrust_gun/hooks/src/block_look.rs`, client only, two registrations for `gravrust_gun:block`:
- `register_entity_render_state_modifiers`: an `EntityRenderStateModifier`. A renderer gets no host, so this is what reads the entity's synced block state and puts it in `values` under `gravrust_gun:block` (a `Tag`: name and properties). It has `&dyn ClientHost`, and `attachments()` needs `&mut`: read with `attachment_query("gravrust_gun", <name>)`, then the row of the entity.
- `register_entity_renderers`: an `EntityRenderer`. The pose starts at the entity's feet, already interpolated and not turned, and `BlockEntityDrawContext::block` draws from the block's lower north-west corner: `translate([-0.5, -0.0375, -0.5])` (y: 0.4625 - 0.5), then `block(name, properties)`. Do not turn by `yaw`. Leave the light alone: the game sets it from where the entity is.
- `block` draws chests and other special models too, with default tints (grass is the default green, as the original's item form).
- The state is drawn as it will be set down (decided: a chest or furnace keeps its facing, where the original's item form showed a fixed side).
- No value yet (the first frames, before the sync arrives): draw nothing, return `Ok`. `block` false: return `Err` with the block's name. The game logs that once and stops asking until the next resource load, and an error in the log fails the harness.
- Shadow: Horizon casts none for general entities and offers no call for it. Port without it until it does.
