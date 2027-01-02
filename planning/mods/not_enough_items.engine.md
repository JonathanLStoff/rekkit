# Not Enough Items on the Horizon mod_api: what the engine gives

Checked against `horizon/crates/horizon-mod-vocab/src` (declarations and doc comments), `horizon/crates/horizon-client` only where a test or native file is named. Side: `client` or `server` as the declaration says; `both` where it is marked. "Not found" means no declaration was found by targeted grep; nothing is guessed.

**Read first: two routes.** Spec section 11 names `native_fill`, `native_sprite`, `native_text`, `native_recipes`, `native_datapack_sync` and `screen_render_post` drawing. Those are the native mixin route (`native/mixins/<id>/*.rs`, helpers in `horizon/crates/horizon-client/src/game/native_hooks/base.rs:4786`, `:4827`, `:5199`). The mod_api route (this guide, `mods/*/hooks/src`) draws with `DrawContext` (`host/draw.rs:66`: `fill`, `sprite`, `text`, `item_stack`, `gui_tooltip`, `gui_draw_item_with`, `widget_text_field`) and only from hooks that hand over a `draw` or `batch` argument. `screen_render_post` hands over none: on mod_api it cannot draw.

**Corrections (orchestrator, checked in the declarations; they win over the text below):**
- The panel's rectangle is no gap: `screen_init_post_v2`, `screen_render_post` and every screen mouse hook carry `ScreenView` with `rect`, `mouse`, `menu`, `slots` (`client/types.rs:993`). `glue/state.rs` keeps the last one for `gui_render_post`.
- Moving and clicking slots from the client is no gap: `menu_click(menu, &[MenuClick])` (`host/menus.rs:292`), with prediction, exactly as Not Enough Items clicked windows. It refuses the creative screen.
- A player is a living entity: `host.living(player.entity())` (used in `mods/inrustrialcraft_2/hooks/src/glue/armour.rs`), so `living_heal` works.
- `screen_exclusion_areas` tells the game which rectangles the mod covers; `screen_widgets` / `screen_widget_click` draw the game's own buttons.
- `gui_render_post` draws after tooltips: draw the game's hovered tooltip again only if the panel really covers it.

---

## 1. Drawing over an open container screen

- **Hook:** `gui_render_post` (`hooks/gui_render_post.rs`, client, listen, not cancellable). Event field `batch: &mut dyn DrawContext` (named in the hook doc; in-tree example `horizon/crates/horizon-mod-host/examples/native_gui_overlay_probe.rs:60`).
- **Size:** `event.batch.size()` (`host/draw.rs:68`), in GUI pixels.
- **Order:** after the complete GUI batch, including screens, slots, tooltips, toasts and debug overlays (`hooks/gui_render_post.rs` doc). So NEI draws on top of everything, tooltips included. It does not fire while file or world loading, nor for a resource-reload overlay.
- **Screen identity:** `host.current_screen()` (`host/screens.rs:278`, `ScreensClientHost`, `ClientSetup`) gives `ScreenIdentity { id, menu }` (`client/types.rs:910`). `id` is `inventory` for every container.
- **GUI rectangle: GAP.** `ScreenIdentity` has no `rect`. The rect is only in the screen events (`ScreenView.rect`, `client/types.rs:1023`), and those events (`screen_render_post`, mouse hooks) have no `DrawContext`. `screen_slot(slot)` (`host/screens.rs:63`) gives each slot's position from the GUI's top left, which lets NEI find the panel only by guessing from slot positions.
- **Item icons with counts:** `event.batch.item_stack(&stack, at, size)` (`host/draw.rs:153`) or `gui_draw_item_with(&stack, at, Some("12"))` (`host/draw.rs:347`).
- **Cannot:** draw in the GUI's own layer between slots (no stage hook gives a `DrawContext`; `screen_render_background`, `screen_render_foreground` and `screen_render_pre` are declared with no draw argument, `hooks/screen_render_stages.rs`). Cannot draw with no screen open (not fired). A server dialog does not fire it.

```rust
// Modelled on horizon-mod-host/examples/native_gui_overlay_probe.rs:60 and
// horizon-client/.../block_screen_effect_draw_tests.rs:337.
fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    match host.current_screen() {
        Some(screen) if screen.id == "inventory" => {}
        _ => return,
    }
    let [w, _] = event.batch.size();
    event.batch.fill([w * 0.5 - 8.0, 4.0, 16.0, 16.0], 0xff_ff_00_ff);
    event.batch.text("NEI", [4.0, 4.0], 0xff_ff_ff_ff, true);
    if let Some(stack) = host.screen_hovered_stack() {
        event.batch.gui_draw_item_with(&stack, [20.0, 4.0], Some("12"));
    }
}
```

---

## 2. Mouse, scroll, keys, and typing on a container screen

- **Mouse press:** `screen_mouse_button_pressed_pre` (`hooks/screen_mouse_button_pressed_pre.rs`, client, cancel). Event has `screen` (`rect`, `mouse`), `button` (0 left, 1 right, 2 middle), `modifiers`. `Flow::Cancel` stops the slot, button, drag and hotbar key. Real: `mods/rustpower_2/hooks/src/lib.rs:1086`.
- **Mouse release:** `screen_mouse_button_released_pre` (cancel only if the press was cancelled).
- **Drag:** `screen_mouse_dragged_pre`. **Wheel:** `screen_mouse_scrolled_pre` (`hooks/screen_mouse_scrolled_pre.rs`, cancel stops the screen's own scrolling; no hotbar change).
- **Key:** `screen_key_pressed_pre` (`hooks/screen_key_pressed_pre.rs`, cancel: focus moves, Escape, inventory and hotbar keys, typing by the key). Key names are vanilla's (`key.keyboard.e`). Real: `mods/buildrust/hooks/src/lib.rs:52`.
- **Mod's own keys:** `key_mapping_matches(mod_id, id, key, modifiers)` (`host/client_input.rs:84`), `key_mapping_matches_mouse` (`:90`), `is_down` (`:66`), `consume_click` (`:74`). Register with `register_key_mapping(KeyRegistration::new(id, default_key))` (`parts/key_mappings.rs:11`, `client/key_mapping.rs:52`). Real: `mods/equivalent_rust_2/hooks/src/glue/charged.rs:275`.
- **Typed text:** `screen_char_typed_pre` (`hooks/screen_char_typed_pre.rs`, cancel swallows one character). `field` is a copy of the vanilla text box, `None` with no box focused. A mod's own search box takes characters only with `field` None, cancels each one, and does its own caret and focus. Partial, as the spec says. Own box drawing: `DrawContext::widget_text_field` (`host/draw.rs:405`), `focus_target` (`:429`), `scroll_area` (`:442`).
- **Cannot:** swallow the mouse on a container slot while keeping the screen's hover (the press hook cancels the whole press). A press in a mod-owned area that must not reach the slots has to be cancelled and redrawn by the mod.

```rust
// Modelled on mods/buildrust/hooks/src/lib.rs:52 and mods/rustpower_2/hooks/src/lib.rs:1086.
// `search_focused` and `panel_contains` are the mod's own helpers, not engine names.
fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
    if host.key_mapping_matches("not_enough_items", "search", event.key, event.modifiers) {
        self.search_focused.store(true, Ordering::Relaxed);
        return Flow::Cancel;
    }
    Flow::Continue
}

fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    let inside = self.panel_contains(event.screen.rect, event.screen.mouse);
    if inside && event.button == 0 { Flow::Cancel } else { Flow::Continue }
}
```

---

## 3. The list of all items on the client

- **Ids:** `host.item_ids()` (`host/items.rs:30`, `ItemsHost`, side both): every item id the completed registry holds, vanilla first, each once. No stack, no change.
- **Stacks and components:** `host.item_default_component(item, component)` (`host/items.rs:38`), `item_default_attribute_modifiers` (`:48`), `item_max_stack` via `max_stack_size` (`:13`), `max_damage` (`:18`), `item_abilities` (`:150`).
- **Names in the player's language:** `host.hover_name(&stack) -> String` (`host/items.rs:310`, `ItemsClientHost`, client). `hover_name_text(&stack) -> Result<Text, TextFormError>` (`host/items.rs:201`, both).
- **Creative tabs:** `host.creative_tabs()` (`host/items.rs:164`) and `built_creative_tabs()` (`:171`); the search tab's list `creative_search_items()` (`:328`, `ItemsClientHost`).
- **Stacks from ids:** `item_from_snbt` (`:133`), `item_to_snbt` (`:145`), `item_from_json` (`:190`). Stacks with components: `ItemStack` built from SNBT or from `give_stack`.
- **Cannot:** give the list before the registry is complete (read it in a hook that runs after start, e.g. `recipes_received` or a `gui_render_post` on first frame).

```rust
// Modelled on the host calls at host/items.rs:30 and :310; no in-tree mod iterates all items yet.
fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    if self.index.get().is_none() {
        let ids = host.item_ids();
        let names: Vec<(Identifier, String)> = ids
            .into_iter()
            .filter_map(|id| host.item_key(&id).map(|key| (id, key)))
            .map(|(id, key)| (id.clone(), host.hover_name(&ItemStack::of(key))))
            .collect();
        let _ = self.index.set(names);
    }
}
```

---

## 4. The recipes on the client

- **Types:** `host.recipe_types()` (`host/recipes.rs:39`, `RecipesHost`, both).
- **By type:** `host.recipes_of_type(kind) -> Arc<[Recipe]>` (`host/recipes.rs:29`, both). `Recipe` (`item/crafting.rs:146`): `id`, `kind`, `group`, `ingredients: Vec<Ingredient>`, `results: Vec<ItemStack>`, `cooking_time`, `experience`, `rule`, `json`.
- **Ingredients as stacks:** `Ingredient` (`item/crafting.rs:38`) holds `items: HashSet<String>` (ids) and `order`. Stacks of an ingredient: `recipe_ingredient_item_keys(...)` (`host/recipes.rs:203`) gives the item keys; `recipe_ingredient_test(&ingredient, &stack)` (`:211`) tests a stack.
- **By result or by ingredient:** not found as a host call. Build both indexes in the mod from `recipes_of_type` for every type in `recipe_types`, keyed by `results[*].item` and by each ingredient's `items`.
- **Which recipes:** the window's own, or the server's once they arrive. `recipes_received` (`hooks/recipes_received.rs`, client, listen) fires after a join and after `/reload`; rebuild the indexes there. The server sends its recipes only when it sets `native_datapack_sync` (hook doc).
- **Mod's own types:** the same call with the mod's type id (`mymod:crusher`), its `json` for extra fields.
- **Cannot:** read a recipe book id from the recipe alone (`recipe_book_ids(recipe_id)`, `host/recipes.rs:173`, is the only way).

```rust
// Modelled on host/recipes.rs:29-39 and hooks/recipes_received.rs:15-20.
fn recipes_received(&self, host: &dyn ClientHost, _: &mut RecipesReceivedEvent<'_>) {
    // Stores recipe ids; look the recipe up again with recipes_of_type when needed.
    let mut by_result: HashMap<String, Vec<String>> = HashMap::new();
    for kind in host.recipe_types().iter() {
        for recipe in host.recipes_of_type(kind).iter() {
            for stack in &recipe.results {
                by_result.entry(stack.item().id(host)).or_default().push(recipe.id.clone());
            }
        }
    }
    self.by_result.store(by_result);
}
```

---

## 5. The tooltip of a stack, at a pixel, and extra lines

- **Add lines:** `item_tooltip` (`hooks/item_tooltip.rs`, client, listen): `lines: &mut Vec<(Text, u32)>` (colour `rgba`, `u32::MAX` keeps the text's). Real: `mods/buildrust/hooks/src/lib.rs:43-48`; `mods/example_mod/hooks/src/lib.rs:13-20`. Asked each frame a tooltip shows, not for a hidden one.
- **Lines from the item itself, before the components:** `tooltip` (`hooks/tooltip.rs`, `scope = "item"`).
- **Draw a tooltip at a pixel:** `event.batch.gui_tooltip(&[Text], [x, y])` (`host/draw.rs:175`, on `DrawContext`), in `gui_render_post`. The hook `render_tooltip_pre` (`hooks/render_tooltip_pre.rs`, client) gets `draw: &mut dyn DrawContext` and `place` (the point it hangs from, GUI pixels) and may cancel the vanilla tooltip.
- **Hovered stack (for the tooltip position):** `host.screen_hovered_stack()` (`host/screens.rs:90`).
- **Cannot:** draw a tooltip with a custom layout from `item_tooltip` (it gives text lines only). Tooltip text for a stack that the tooltip hides is never asked.

```rust
// Modelled on mods/buildrust/hooks/src/lib.rs:43-48.
fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let id = event.stack.item().id(host);
    if id.starts_with("not_enough_items:") {
        event.lines.push((Text::literal("Shift: show usages"), 0xAA_AAAA));
    }
}
```

---

## 6. The hovered slot and stack; moving items from the client

- **Hovered item:** `host.screen_hovered_item() -> Option<ItemKey>` (`host/screens.rs:54`); hovered stack with components: `screen_hovered_stack() -> Option<ItemStack>` (`host/screens.rs:90`). Both cover container and creative screens, not a mod's own screen.
- **Slot positions:** `screen_slot(slot)` (`host/screens.rs:63`), `set_screen_slot(slot, pos)` (`host/screens.rs:81`, moves or hides a slot from the next frame).
- **Recipe fill (NEI's "+" to the grid):** client `transfer_recipe_id(recipe: &str, max: bool)` (`host/recipes.rs:140`) and `transfer_recipe(book_id)` (`:130`), `place_recipe(book_id, all)` (`:125`), `transfer_recipe_check(book_id)` (`:153`). The server side of the same action: `menu_transfer` (`hooks/menu_transfer.rs:36`, server, for a mod menu type only).
- **Shift-click fast transfer:** not found as a client host call. The click itself goes out through `container_click_sent` (`hooks/container_click_sent.rs:14`, client, listen) which only listens: the doc points to `screen_render_post` and `DrawContext`, not to a send call.
- **Cannot:** move a stack from one slot to another by the client directly (no "click slot" host call found). Use `transfer_recipe_id`, or `give`/`player_set_inventory_slot` (server, Q8).

```rust
// Modelled on the recipe transfer calls at host/recipes.rs:125-140.
fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow {
    if event.button == 0 && event.modifiers & 1 != 0 {
        if let Some(stack) = host.screen_hovered_stack() {
            host.transfer_recipe_id(&self.recipe_for(&stack), true);
            return Flow::Cancel;
        }
    }
    Flow::Continue
}
```

---

## 7. An own screen over a container screen, and closing back to it

- **Open over a container:** `mod_screen_open_over_menu(mod_id) -> bool` (`host/screens.rs:136`, `WorldOnly`). No container-close packet; Escape, `close_screen` or `mod_screen_close` returns to the covered container with nothing sent. Refused with no server menu shown (the player's own inventory, creative).
- **Open over the world or title:** `mod_screen_open(mod_id) -> bool` (`host/screens.rs:120`). Escape closes it.
- **Close:** `mod_screen_close(mod_id)` (`host/screens.rs:141`, closes only the caller's own screen).
- **Opened from a key:** `consume_click(mod_id, id)` (`host/client_input.rs:74`) in a tick hook, then `mod_screen_open_over_menu`. The spec says "cannot open from a key": that is wrong; the host call exists.
- **Draw and click it:** the hooks fire over any screen; check `host.current_screen()` for the mod's own screen id `mod` (`host/screens.rs:110` doc), draw in `gui_render_post`, take clicks in `screen_mouse_button_pressed_pre`.
- **In-tree test:** `horizon/crates/horizon-client/src/game/interface/pad_menu/mod_screen_tests.rs`.
- **Cannot:** two sub-screens over one container (one level: a second call replaces the first). Not over the creative inventory.

```rust
// Modelled on host/client_input.rs:74 with host/screens.rs:136. consume_click takes
// &mut self, so the tick hook must hand over the mutable host (client_tick_pre,
// hooks/client_tick_pre.rs:13; check its generated signature before use).
fn client_tick_pre(&self, host: &mut dyn ClientHost) {
    if host.consume_click("not_enough_items", "open_nei") {
        let _ = host.mod_screen_open_over_menu("not_enough_items");
    }
}
```

---

## 8. Client to server payloads, answers, operator check, server actions

- **Client send (typed):** `ToServer<T>::send(&self, host: &mut dyn ClientHost, value: &T)` (`payload/typed.rs:179`). Raw: `send_payload_to_server(&PayloadId, bytes)` (`host/payloads.rs:83`).
- **Send from a screen hook** (that gets `&dyn ClientHost`): `queue_payload_to_server(&PayloadId, bytes)` (`host/payloads.rs:97`), published on a later tick. Typed `send` needs `&mut`; a typed queue was not found.
- **Declare on both sides:** `payloads.payload_handlers()` (`payload/registrar.rs:198`) then `registrar("1").play_to_server_typed::<T>(PayloadId("not_enough_items:give"), |value, cx| ...)` (macro at `payload/typed.rs:489`). Real: `mods/equivalent_rust_2/hooks/src/glue/charged.rs:281-292`. The sender's value is in `value`; `cx.player() -> Result<PlayerRef, PayloadContextError>` (`payload.rs:318`).
- **Answer to the client:** a clientbound payload (`play_to_client`, `payload/registrar.rs:85`) or `players_send_bundled_payloads` (`host/payloads.rs:67`, server, `WorldOnly`).
- **Serverbound receive without a handler:** `serverbound_packet` (`hooks/serverbound_packet.rs`, server, sees each play packet; cancel drops it).
- **Operator check:** `host.player_permission_level(player) -> Option<u8>` (`host/players.rs:833`, server; `None` if unknown). Operator list by uuid: `operator_level(uuid) -> Option<u8>` (`host/players.rs:304`). Use level 2 for NEI's cheat actions (vanilla's op 2; the value is the caller's).
- **Give:** `player_give_stack(player, stack) -> Result<(), PlayerDataRefusal>` (`host/players.rs:2415`, server). Creative client `give` (`host/items.rs:293`) is client-side and creative only.
- **Delete / set a stack:** `player_set_inventory_slot(player, slot: u32, Option<ItemStack>)` (`host/players.rs:2353`; `None` clears). Read: `player_inventory_slots` (`:948`).
- **Game mode:** `player_set_game_mode(player, GameMode) -> bool` (`host/players.rs:1898`).
- **Time:** `player_set_time(player, ticks: i64, relative: bool) -> bool` (`host/players.rs:1370`); reset `player_reset_time` (`:1375`).
- **Weather:** `player_set_weather(player, rain, thunder) -> bool` (`host/players.rs:1357`), `player_reset_weather` (`:1362`); level weather `level_set_weather` (`host/levels.rs:1807`).
- **Heal:** `living_heal(living: LivingRef, amount) -> bool` (`host/living.rs:531`). No player-to-living conversion was found, so use the command route below.
- **Anything else (commands):** `ServerHost::commands().run_command(line)` (`host/services.rs:333`, runs as the console, level 4, no output).
- **Cannot:** check the sender's operator level on the client (the server decides). Cannot set a client's creative inventory from the server (menu-slots refuses the creative screen, spec section 11).

```rust
// Registration modelled on mods/equivalent_rust_2/hooks/src/glue/charged.rs:281-292.
// The handler's server access: cx.server_host() (payload.rs:326), then the players area
// (ServerHost::players, host/services.rs:26) for player_permission_level (host/players.rs:833).
let mut payloads = r.payload_handlers();
let mut view = payloads.registrar("1");
let give = view.play_to_server_typed::<GiveRequest>(
    PayloadId("not_enough_items:give".into()),
    |value, cx| {
        let player = cx.player().map_err(|e| format!("{e:?}"))?;
        let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
        match host.players().player_permission_level(player) {
            Some(level) if level >= 2 => {}
            _ => return Err("not an operator".into()),
        }
        // Then give the stack the request names: player_give_stack(player, stack) (host/players.rs:2415).
        Ok(())
    },
);
```

---

## 9. Client config file and storage

- **Config files (client and common):** `host.config_files() -> &'static dyn ConfigFiles` (`host/config.rs:71`, `WorldOnly`). Folder `config/<mod id>/` and files `<mod id>.<ext>` or `<mod id>-<rest>` (doc at `host/config.rs:62`). Methods: `read`, `write` (atomic), `list` (paged), `stat`, `delete` (`content/config_files.rs:18-40`). Size cap `CONFIG_FILE_MAX` 4 MiB (`content/config_files.rs:5`).
- **Default file:** `register_configs` (`hooks/mod_configs.rs:12-19`, both): push the text written to `config/` when the file is missing. Runs in Config. Load: `ModConfigEvent.Loading` (`hooks/mod_configs.rs:27`).
- **Bulk data:** `host.data_files()` (`host/config.rs:78`, both): `horizon-mod-data/<mod id>/` in the game folder, 64 MiB a file, never scanned as config.
- **Per world on the server:** `world_data_files()` (`host/config.rs:252`, server).
- **Per world on the client:** not found. `data_files` is one folder for the game, not per world.
- **Cannot:** save a per-world client file (see gaps). Player data on the server: `player_persistent_data` (saved with the player, `host/players.rs`), or attachments.

```rust
// Modelled on the ConfigFiles trait at content/config_files.rs:18-40 and host/config.rs:71.
fn load_settings(&self, host: &dyn ClientHost) -> Settings {
    // ConfigPath::new(&str) -> Result<ConfigPath, ConfigFileError> (content/config_files.rs:78).
    let Ok(path) = ConfigPath::new("not_enough_items.toml") else { return Settings::default() };
    match host.config_files().read(&path) {
        Ok(bytes) => Settings::parse(&bytes),
        Err(_) => Settings::default(),
    }
}
```

---

## 10. World overlays in the level (light levels, chunk borders)

- **Hook:** `render_level_stage` (`hooks/render_level_stage.rs`, client, noncancellable): `draw: WorldDrawContext`, asked per `RenderLevelStage` in frame order. Also `submit_custom_geometry` (`client/world_draw.rs:495`, `SubmitCustomGeometryEvent` with `view.game_time`) and `debug_renderer_draw` (`hooks/debug_renderer_draw.rs`, one id per registered renderer).
- **Lines and quads:** `WorldDrawContext::lines(&[WorldLine])` (`host/draw.rs:918`), `quads(&[WorldQuad])` (`:922`), `quad(corners, argb)` (`:895`). `WorldLine { from, to, color }` (`client/world_draw.rs:18`), in blocks before camera subtraction.
- **Chunk borders:** draw the 16-block edges as `WorldLine`s in `render_level_stage` (the chunk grid is computed by the mod; `level` reads are not needed for the grid).
- **Light levels:** `host.level_brightness(level, LightLayer, pos) -> Option<i32>` (`host/levels.rs:583`, both; 0 to 15, the light the server sent on a client). Block text at a position: `WorldText` (`client/world_draw.rs:117`).
- **Cannot:** draw without the stage hook (no world draw from a GUI hook). Light reads at an unloaded position give `None`, so the overlay stays empty there.

```rust
// Modelled on the WorldLine and WorldDrawContext declarations at client/world_draw.rs:18 and host/draw.rs:918.
fn render_level_stage(&self, host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
    if !self.chunk_borders.load(Ordering::Relaxed) { return; }
    // Fixed 16-block grid for the sketch; a real one follows the player's chunk.
    let mut lines = Vec::new();
    for x in (-512..=512).step_by(16) {
        let x = x as f64;
        lines.push(WorldLine { from: [x, 0.0, -512.0], to: [x, 0.0, 512.0], color: 0xff_ff_00_00 });
    }
    let _ = event.draw.lines(&lines);
}

---

## Engine gaps (one line each)

1. `ScreenIdentity` (`client/types.rs:910`) has no GUI `rect`; `gui_render_post` cannot place a box against the container panel on mod_api.
2. `screen_render_post` (and `screen_render_pre/background/foreground`) draw only on the native route (`native_fill` etc.); no mod_api `DrawContext` there, so a box between slots is not possible on mod_api.
3. Spec section 11 names native helpers (`native_fill`, `native_sprite`, `native_text`, `native_recipes`) as if mod_api; mod_api uses `DrawContext` (`host/draw.rs:66`).
4. Creative inventory screen: no hook opens or draws it; menu-slots refuses it (spec section 11, not read further here).
5. Own text field in a vanilla screen: `screen_char_typed_pre` gives characters only with no vanilla box focused; the caret, focus and drawing are the mod's (partial).
6. Typed client send from a screen hook: `ToServer::send` needs `&mut dyn ClientHost`; a typed queue variant was not found (raw `queue_payload_to_server` only).
7. Player to living: `living_heal` takes a `LivingRef`; no player-to-living conversion was found, so heal goes through `run_command` (operator level 4 as the console).
8. Results or ingredients index: no host call for recipes by result or ingredient; the mod builds both indexes.
9. Shift-click fast transfer and moving a stack between slots from the client: no click-slot host call found (`container_click_sent` only listens).
10. Per-world client settings file: not found (`data_files` is one folder for the game).
