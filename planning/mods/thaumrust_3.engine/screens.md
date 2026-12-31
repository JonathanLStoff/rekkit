# Screens, menus, slots (thaumrust_3)

`use mod_api::*;` everywhere. `SH` = `&mut dyn ServerHost`, `CH` = `&dyn ClientHost`. `E<X>` = `event: &mut X<'_>`. Sides: (S) server, (C) client, (B) both.

## 1. Menu of a block

- Menu type: content file `data/thaumrust_3/horizon/menu/<name>.json`: `{"slots": 9, "data_slots": 2, "results": [7, 8]}` (slots 1-256, data 0-256; `results` are take-only for players).
- Slots of the block: `r.block_container(&BlockKey, ModContainer)`; key from `r.block_key("thaumrust_3:x")`. `ModContainer { slots: usize, faces: [Vec<usize>; 6], inputs: Vec<usize>, outputs: Vec<usize>, menu: Option<String> }`. Faces: down, up, north, south, west, east. `slots` must equal the menu's count. No result slots in `inputs`. Write every field.
- Right-click opens it. From code (S): `player_ref.open_menu(host, entity: BlockEntityRef) -> Result<bool, BlockEntityError>`.
- Slots: `event.entity.items: Vec<Option<ItemStack>>`; synced numbers are `event.entity.data: Vec<i32>`; saved: `event.entity.nbt: Compound`.
- `data` reaches a Horizon client as whole `i32`s. It is empty until the first values arrive: read with `data.get(i)`, never `data[i]`.

## 2. Layout and drawing (part methods)

| Call | Side |
|---|---|
| `fn screen(&self, _: &dyn Host, E<ScreenEvent>) -> Option<Screen>`; `event.block` | B |
| `fn screen_draw_v2(&self, host: CH, E<ScreenDrawV2Event>)`; `block, data: &[i32], draw: &mut dyn DrawContext, origin: [f32; 2], pos: Option<[i32; 3]>` | C |
| `fn screen_click(&self, _: CH, E<ScreenClickEvent>) -> Option<i32>`; `block, data, at: [f32; 2], right: bool`; the answer is a button id, sent to the server | C |
| `fn screen_tooltip(&self, _: CH, E<ScreenTooltipEvent>)`; `at`, push to `lines: &mut Vec<String>` | C |
| `fn menu_button(&self, host: SH, E<MenuButtonEvent>)`; `context: MenuButtonContext { player: u128, player_entity_id, pos, id }`, `entity`, `carried: &mut Option<ItemStack>` | S |
| `fn menu_quick_move(&self, host: SH, E<MenuQuickMoveEvent>) -> Flow`; `pos, entity, container_slots, slot, stack: &mut ItemStack`; `Cancel` = you moved it | S |

- `Screen { width, height, slots: Vec<Option<[f32; 2]>>, inventory_x, inventory_y, own_labels, own_background, ..Screen::default() }`, positions from the panel's top left. One entry per menu slot. `None` hides a slot, and removes it on the server too.
- `own_background: true`: no plain panel and no slot frames. `own_labels: true`: draw title and "Inventory" yourself.
- Items and labels come over your drawing; to cover them use `screen_render_post` (section 5).
- `at` is relative to the panel, `origin` is absolute. A click on a slot never reaches `screen_click`.
- While `menu_button` runs, the block entity is out of the world: change `event.entity`, do not look it up by position.
- Button ids are yours: pack several numbers into the i32.

```rust
struct Table;
#[mod_api::horizon_part]
impl BlockEntityPart for Table {
    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen { width: 176.0, height: 166.0, slots: vec![Some([80.0, 35.0])],
            own_background: true, own_labels: true, ..Screen::default() })
    }
    fn screen_draw_v2(&self, _: &dyn ClientHost, event: &mut ScreenDrawV2Event<'_>) {
        let [x, y] = event.origin;
        event.draw.sprite("thaumrust_3:gui/table", [0.0, 0.0, 176.0, 166.0], [x, y, 176.0, 166.0], None);
        let h = event.data.first().copied().unwrap_or(0).clamp(0, 48) as f32; // gauge, grows up
        event.draw.sprite("thaumrust_3:gui/table", [176.0, 48.0 - h, 8.0, h], [x + 8.0, y + 60.0 - h, 8.0, h], None);
    }
}
```
After `mods/railcraft/hooks/src/glue/screens.rs:920`, `:985`; not compiled.

## 3. Drawing calls (`DrawContext`, GUI pixels, colours 0xAARRGGBB)

- `sprite(&mut self, name: &str, src: [f32; 4], dst: [f32; 4], tint: Option<u32>) -> bool`: rects are `[x, y, w, h]`, `src` in texture pixels. False = unknown sprite. Alpha in `tint` works. Names in use: `railcraft:gui/gui_coke_oven`, `minecraft:textures/gui/container/furnace.png`; vanilla sprites without `gui/sprites/`.
- `sprite_quad(name, corners: [[f32; 2]; 4], uv: [[f32; 2]; 4], tint: Option<u32>) -> bool`: turned sprite, uv 0..=1.
- `tiled_sprite(sprite, rect: [f32; 4], size: f32, argb: u32) -> bool`; `fluid(name: &str, at, size: f32)`.
- `fill(rect: [f32; 4], argb: u32)`.
- `text(&str, at: [f32; 2], argb, shadow: bool)`; `text_width(&str) -> f32`. Write `0xFF40_4040`: alpha 0 draws nothing.
- `text_scaled(&str, at: [f32; 2], argb, shadow: bool, scale: f32)`: `at` stays the top left; its width is `text_width * scale`.
- An aspect's icon: ours, `glue/client/aspect_icon.rs`: `AspectIcon { amount, bonus, backing, grey, opacity, ..AspectIcon::new(aspect) }.draw(draw, at)`.
- `item_stack(&ItemStack, at, size: f32) -> bool`; `gui_draw_item_tinted(&ItemStack, at, text: Option<&str>, argb)` for a ghost item.
- `push_clip(rect) -> Result<(), GuiClipRefusal>`, `pop_clip()`; `push_translation()`, `translate([f32; 2])`, `pop_translation()`, each `-> bool`.
- `widget_button(rect, &Text, active: bool, highlighted: bool) -> Result<(), TextFormError>`; `widget_text_field(&TextFieldView) -> TextFieldLayout`: both only draw.
- `size() -> [f32; 2]`: the whole GUI. No additive blend: `Blend` (in `gui_paint`) is only `Textured, Vignette, Nausea, Crosshair`.

## 4. Slot rules, and menus without a block

- Rules: `r.menu_part("thaumrust_3:<menu>", X)` with `impl MenuPart for X`:
  - `fn menu_slot_rules(&self, _: &dyn Host, E<MenuSlotRulesEvent>)` (B): `menu, slot, container: MenuContainer, stack, context, may_place: bool, max_stack: u32`. Use `event.may_place &= ..`. Return unless `event.container == MenuContainer::Main`: the player's slots are asked too. `event.context.slot(container, i)` reads the others.
  - `fn menu_still_valid(&self, _: &dyn LoopContext, E<MenuStillValidEvent>)` (S): set `valid`.
- Taking a result: mod-wide `menu_slot_take` (S): `player, menu, pos, slot, taken, left`. Heard after the click: consume the ingredients here.
- Open one for a golem or an item (S): `player_ref.open_mod_menu(host, menu: MenuKey, title: Text, extra: Vec<u8>, pos: Option<[i32; 3]>, replace: MenuReplace) -> Result<Option<i32>, OpenMenuError>`; key: `host.menu_keys().into_iter().find(|k| k.id(&*host) == "thaumrust_3:x")`.
- Then back its slots: `player_ref.back_mod_menu_slots(host, window: i32, places: Vec<MenuSlotPlace>) -> Result<(), MenuSlotBackRefusal>`; `MenuSlotPlace::HeldItem { hand, slot }`, `EntityItems { entity, slot }`. If that fails: `host.close_menu(player)`.
- Its screen: `MenuPart::menu_screen(&self, _: CH, E<MenuScreenEvent>) -> Option<Screen>`, `menu_screen_draw` (`menu, data, draw, origin`), `menu_screen_click -> Option<i32>`, `menu_screen_tooltip`, and `menu_button_click(&self, host: SH, E<MenuButtonClickEvent>)`. Place every slot; `None` closes the window.
- Closed: mod-wide `menu_closed` (S); `uuid, window`.
- Entity: `mods/railcraft/hooks/src/glue/cart_menus.rs:894`, screen `:804`; item: `mods/rustpower_2/hooks/src/lib.rs:700`.

## 5. Screens without a menu (Thaumonomicon), and drawing over any screen

- Open (C): `host.mod_screen_open(mod_id: &str) -> bool`; close `host.mod_screen_close(mod_id)`. Opening needs `&mut dyn ClientHost`: do it in `client_tick_pre(&self, host: &mut dyn ClientHost, _: &mut ClientTickPreEvent)`. One screen per mod: keep the page yourself. Escape closes.
- Draw: mod-wide `fn screen_render_post(&self, host: CH, E<ScreenRenderPostEvent>)`; `draw`, `screen: &ScreenView { id, menu, title, rect, slots, mouse, partial_tick }`. First return unless `host.mod_screen() == Some("thaumrust_3")`. It fires over every screen: so also the aspects under the cursor (`host.screen_hovered_stack() -> Option<ItemStack>`, `host.is_key_down("key.keyboard.left.shift")`).
- Input, all `(&self, host: CH, event) -> Flow`, `Cancel` swallows: `screen_mouse_button_pressed_pre` (`button` 0 left, 1 right; `modifiers` 1 shift, 2 ctrl, 4 alt), `.._released_pre`, `screen_mouse_dragged_pre`, `screen_mouse_scrolled_pre` (`scroll: [f64; 2]`), `screen_key_pressed_pre` (`key: &str`), `screen_char_typed_pre` (`c: char`).
- These give `&dyn ClientHost` only. To send, queue in a `Mutex` and flush in `client_tick_pre` with `host.screen_menu()` and `menu.click_button(host, id) -> bool`, or a message.
- Use: `rustpower_2/hooks/src/lib.rs:1099`.

## 6. Text input

Keep `String`, cursor and focus; draw with `widget_text_field` (`TextFieldView { rect, value, cursor, highlight, max_length, scroll, focused, caret_shown, bordered, text_color, suggestion, message }`); take characters in `screen_char_typed_pre`, Backspace in `screen_key_pressed_pre`. Cancel both while focused, or E closes the screen; let `key.keyboard.escape` through.

## 7. Cannot, and the way round

- Moving slots while open: `set_screen_slot` answers `NoScreen` for our own screens. Keep one fixed layout.
- A slot that takes no item but remembers one (golem filter): no ghost slot type found. Refuse in `menu_slot_rules`, take the press in `screen_mouse_button_pressed_pre`, send a button, and set it from `event.carried` in `menu_button`. UNCONFIRMED in play.
- The server cannot open a menu-less screen: send a message, open it in the client tick.

## Learned by tickets (compiled, not played)
- A working example of our own with slots, buttons and drawing: hooks/src/glue/blocks/golem_screens.rs. Copy its shape before you read anything of the engine.
- A mob's slots: an ENTITY_ITEMS handler, `r.entity_capability(&ENTITY_ITEMS, kind, |host, entity, ()| Option<Box<dyn ResourceHandler<ItemResource>>>)`; its capacity is the whole limit, not the space left. All golems with slots have one.
- A menu file with 0 slots is refused: declare one, place it far outside the window, refuse items in `menu_slot_rules`.
- `menu_screen` knows only the menu's name: another slot layout needs another menu type. `back_mod_menu_slots` refuses all places when one does not resolve; fewer places than slots is allowed.
- A menu without a block: the part's hook is `blockless_menu_still_valid {player, menu, pos, eye, valid}`, not `menu_still_valid`.
- `menu_quick_move` cannot empty a slot: after `Cancel` the engine writes `event.stack` back over the clicked slot, and an `ItemStack` is never empty. Only note the click there and move the stack in `block_entity_tick`. The event names no player: `host.acting_player()`, else (the world's owner) `host.player(host.players().singleplayer_profile()?.uuid)`. Example: glue/blocks/arcane_worktable.rs.
- `menu_slot_pickup(&self, _: &dyn Host, E<MenuSlotPickupEvent>)` (MenuPart, B): `menu, slot: usize, container, stack, context, may_pickup`. Set false to refuse a take, for example of a stale result. `context.slot(Main, i)` gives the slots as they are at the click.
- `menu_slot_take` (Hooks, S): `slot` is an `i32`, `left: Option<&ItemStack>`. Not told for a quick move you answered with `Cancel`.
- `menu_still_valid` (MenuPart, S) is asked each tick for each viewer: `player: u128, pos, valid`, no level. It tells who has the menu open; do not rely on it for the world's owner (only LAN code calls it): also note `use_item_on`'s `click.player`.
- Slot 300+k of the harness, menu slot k and `item replace block .. container.k` are all `items[k]`: there is no remapping.
- A living entity in a screen: `draw.entity(&GuiEntity::existing(entity), GuiEntityView::new([x0, y0, x1, y1], pixels_per_block, offset_y, GuiEntityLook::At(host.cursor())))`, the box by its corners.
- A random number on the server without a goal: `level.with_random(host, |random| random.next_int_bound(n).ok())` (`Option<Option<i32>>`, `level` from `entity.level(host)`); used to draw a screen text once per opening in glue/blocks/golem_screens_advanced.rs (compiled, not played).
- A blockless menu's slot with no place behind it moves nothing on a click. `MenuSlotPlace::HeldItem` locks the held stack's own slot. For a slot of your own: `MenuSlotPlace::ModItem { provider, key, slot }`, with `r.place_provider(name, Arc<dyn PlaceProvider>)` (its `stack` must stay the same item) and `r.item_capability(&ITEM_ITEMS, item, |host, place| Option<Box<dyn ResourceHandler<ItemResource>>>)`. Traps: such storage is not rolled back when a transaction aborts; a change made outside a click shows only after `back_mod_menu_slots` again. Example: glue/blocks/hand_mirror_screen.rs.
- `menu_slot_rules` cannot tell a click from a shift-click; the slot's handler can: on a click `host.menu(uuid, window)?.cursor()` still holds the stack (not while swapping: taken off just before).
- A screen without a menu, drawn and dragged: glue/blocks/thaumonomicon_map.rs. No call gives the GUI's size outside a drawing hook: keep the origin of the last `draw.size()` for the mouse hooks. `event.button` is an `i32`, key events have `repeat: bool`. No call tells which key a mapping such as inventory is bound to.
- Styled text (C): `host.text_width(&Text) -> Result<i32, _>`, `host.text_split(&Text, width: i32) -> Result<Vec<Text>, _>`; enchanting letters by `TextStyle.font = Some("minecraft:alt")`; draw it with `draw.gui_paint(&[GuiDraw::Text { text, x, y, color, shadow }])`. Also `draw.fill_gradient(rect, top, bottom)`.
- `sprite`'s `src` is in the picture's own pixels: gui_researchback.png is 1024 x 1024, 4 to a unit of the original.
- `player.drop_stack(host, stack, thrown_by_player) -> Result<Option<ItemStack>, _>` throws it in front of the player; `Ok(Some(_))` = refused, yours again (player dead or gone).
- An item's tooltip (C): `ItemResource::of(&stack).tooltip(host: &dyn ClientHost, advanced: bool, creative: bool) -> Option<Vec<TooltipElement>>`; `TooltipElement::Text(Text, u32)` has its colour beside it as ABGR, `u32::MAX` = none. Draw with `draw.gui_tooltip(&[Text], at: [f32; 2]) -> Result<(), TextFormError>` (vanilla's box, `at` = the mouse), after everything else.
- `host.play_local_sound(&SoundPlay, delay)` works from a `&dyn ClientHost`, so from the mouse hooks too: no queue needed.
- The Thaumonomicon's pages: glue/blocks/thaumonomicon_pages.rs. A recipe page is drawn by the function given to `draw_recipes_with` in `register`: `fn(&mut PageDraw, Kind, key: &str)`; `PageDraw` has `heading`, `line`, `overlay`, `result`, `ingredient` (tooltip and click to its research), `cycle.shown(&alternatives)`, `place`, `draw`; `recipe_stack` turns a recipe's stack into the engine's. gui_researchbook*.png have 2 pixels to a unit.
- Turned text (C): `draw.gui_paint(&[GuiDraw::Push(vec![PoseOp::Translate(x, y), PoseOp::Rotate(radians), PoseOp::Scale(s, s)]), GuiDraw::Text { x: 0, y: 0, .. }, GuiDraw::Pop])`; `use mod_api::client::hud_layout::PoseOp;` (not in the root). A positive angle turns clockwise. `gui_tooltip` draws at once: what is drawn later covers it. `host.cursor()` is the mouse in GUI pixels. Example: glue/blocks/thaumonomicon_recipes.rs (compiled, not played).
- Crafting table recipes: `host.recipes_of_type("minecraft:crafting") -> Arc<[Recipe]>`, shaped and shapeless in one type (the file's `type` is `minecraft:crafting_shaped`). `ingredients` leaves empty cells out: take their places from `json["pattern"]`; `ingredients[i].order` has tags spelled out. A client sees a world's data packs in it only because `datapack_sync` pushes the type. Example: glue/blocks/thaumonomicon_recipes.rs (compiled, not played).
- Shift-click in a block's own menu type without `menu_quick_move` is `ChestMenu`'s: container to inventory from the hotbar's end, inventory to container where `menu_slot_rules` allows, never between main slots and hotbar. Example with the slots' stacks read on the client: glue/blocks/arcane_bore_screen.rs (compiled, not played).
- Lava and water have no item, and `draw.fluid` paints them as a flat colour: `draw.sprite("block/lava_still", [0.0, 0.0, 16.0, 16.0], to, None)`, no `minecraft:` in the name, draws the first picture (UNCONFIRMED in play).
- `screen_tooltip`'s `lines` are plain `String`s, drawn white as `Text::literal`: colour one with a `\u{a7}` code (`\u{a7}b` aqua, `\u{a7}7` grey; UNCONFIRMED in play). Example: glue/blocks/research_table_screen.rs.
- Over every container screen (C): `host.screen_hovered_stack()` covers the creative tabs too and is `None` when no container is open. The GUI Scale option is `host.gui_options().gui_scale: u32` (0 = automatic), the scale in effect `host.gui_scale() -> Option<u32>`. To enlarge what a helper draws, wrap the `DrawContext`: `Enlarged` in glue/client/screen_aspects.rs (compiled, not played).
- Slanted lines (C): `draw.quad(points: [[f32; 2]; 4], argb)`, corners in order round it; one display pixel is `1.0 / host.gui_scale()`. `GuiDraw::Blit` with `Blend::Nausea` (the additive one) draws nothing in a screen: for light added to a known backdrop B use the colour B + light. Example: glue/blocks/research_table_screen.rs (compiled, not played).
- The saved data of the menu's block on a client: `event.pos` of `screen_draw_v2` is the place the server opened (not the clicked block), then `host.block_entity(host.level(host.dimension())?, pos)?.data(host)`: what `block_entity_update_tag` sent. Example: glue/blocks/infusion_altar_screen.rs (compiled, not played).
