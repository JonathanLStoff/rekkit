---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-research-map
- mod:thaumrust_3
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@thaumcraft-3-textures-5', '@thaumcraft-3-research-12', '@thaumcraft-3-research-17', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@truly-astonishing-transport', '@markedly-fixed-cactus', '@thaumcraft-3-known-3', '@thaumcraft-3-book-2']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Thaumonomicon map screen

The draggable research map: background, lines, frames by kind, brightness by state, tooltips, and opening the pages. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Left for this ticket by others (detail in issues/<name>/item.md): tin and silver research icons need a fallback when rustpower_2 is not installed (thaumcraft-3-tin-5). Which metals exist is answered by `glue::smelting_bonus::metal_found`: use it for the transmutation recipes and entries. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing. Third list left for it (detail in issues/<name>/item.md): the Thaumonomicon map must open at the research finished last (thaumcraft-3-thaumonomicon-5).

Size: ~170k tokens.
Covers: research
Read first: spec Thaumonomicon map screen, Research and the Thaumonomicon
Java: GuiResearchWindow:43-151, GuiResearchWindow:153-240, GuiResearchWindow:241-350, GuiResearchWindow:351-426
Files: mods/thaumrust_3/src/thaumonomicon_map.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_map.rs

## Comments

### 2026-12-28T14:24:23Z · @domain-builder-pro

[domain-builder-pro] partial: The research map's rules (17 unit tests pass) and its glue (drawing, dragging, tooltips, opening pages) are written and compile, but are not yet called from hooks/src/lib.rs: the token budget ended before that edit. Nothing was seen in the game.
Files: mods/thaumrust_3/src/thaumonomicon_map.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_map.rs
STATUS: partial (context budget reached).

LEFT, IN ORDER
1. mods/thaumrust_3/hooks/src/lib.rs (unchanged by me). No screen_* hook existed there when I read it; check again before editing.
   a) In client_tick_post, after glue::client::aspect_icon::client_tick(host): glue::blocks::thaumonomicon_map::client_tick(host);
   b) New methods, for example after gui_render_post:
      fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) { glue::blocks::thaumonomicon_map::draw(host, event); }
      fn screen_mouse_button_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonPressedPreEvent<'_>) -> Flow { cancel_if(glue::blocks::thaumonomicon_map::mouse_pressed(host, event)) }
      fn screen_mouse_dragged_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseDraggedPreEvent<'_>) -> Flow { cancel_if(glue::blocks::thaumonomicon_map::mouse_dragged(host, event.screen)) }
      fn screen_mouse_button_released_pre(&self, host: &dyn ClientHost, event: &mut ScreenMouseButtonReleasedPreEvent<'_>) -> Flow { cancel_if(glue::blocks::thaumonomicon_map::mouse_released(host, event)) }
      fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow { cancel_if(glue::blocks::thaumonomicon_map::key_pressed(host, event)) }
      These bodies are not compiled; event.screen of the dragged event is taken to be a &ScreenView, as it is in the released event.
2. Add to planning/mods/thaumrust_3.engine/screens.md (I did not edit it): host.text_width(&Text) -> Result<i32, _> and host.text_split(&Text, width: i32) -> Result<Vec<Text>, _> measure and wrap styled text; TextStyle.font = Some("minecraft:alt") gives the enchanting letters, drawn with draw.gui_paint(&[GuiDraw::Text { text, x, y, color, shadow }]); there is no host.gui_size(), only draw.size() in a drawing hook, so keep the origin from the last draw for the mouse hooks; event.button is an i32; key events have repeat; sprite's src is in the picture's own pixels (gui_researchback.png is 1024 x 1024, 4 to a unit); draw.fill_gradient(rect, top, bottom); no call tells which key a vanilla mapping such as inventory is bound to.
3. Run the checks listed under TEST that were not run.

TEST
- cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml thaumonomicon_map: 17 passed.
- cargo clippy of the hooks crate, --all-targets: compiles; dead-code warnings only (mine because nothing calls the module yet, others in other tickets' files). open(), page() and possibly others stay unused until the book item and the pages call them.
- NOT RUN: the whole cargo test and cargo clippy -- -D warnings of mods/thaumrust_3, the hooks crate's tests (one of mine, the_window_is_in_the_middle, was compiled but never run), make contract-check. No scenario was played and no photo looked at.

HOW IT WORKS
- glue::blocks::thaumonomicon_map::open() asks for the map; it opens at the next client tick at research_popup::take_last_learnt(), or else where it was closed (first time column -5, row -6). For the book item ticket (thaumcraft-3-research-9): call it on the client in use_item; the page sound is that ticket's.
- page() -> Option<&'static Entry> names the research whose pages are open. While it is Some, this module draws nothing and leaves the mouse alone, and Escape or E goes back to the map, from here. The pages tickets draw when page() is Some; until they do, a click on a finished research shows an empty screen.
- icon_item(host, entry) -> Option<ItemStack> gives an entry's icon item, falling back to c:nuggets/<metal>, then c:ingots/<metal>, when the named mod's item is not there (thaumcraft-3-tin-5). The entries come from glue::research::list, which already asks metal_found.

DECISIONS AND QUIRKS KEPT FROM THE JAVA
- The drag area starts 8 pixels left of the view (GuiResearchWindow:100). A locked research's box is as wide as its hidden popup text (:375). A finished research without its parents has a bright frame, a dark icon and 'Missing research'. The map closes to a whole cell, but comes back from the pages at the exact place.
- Different from the Java: a click is tested against the map as it is at the click, not against the last drawn frame. The map area is cut with a clip instead of the depth trick.
- Assumed, not seen: that the engine draws no background of its own behind a mod screen, so the module draws the old dimming gradient itself.

DEFERRED: nothing of the spec section was left out on purpose.
CORE-NEEDS: none.

### 2026-12-28T14:34:35Z · @domain-builder-pro

[domain-builder-pro] done: The Thaumonomicon's research map is written, unit-tested and now called from hooks/src/lib.rs (tick, drawing, mouse, keys). It has not been seen in the game: the book item does not open it yet (thaumcraft-3-research-9).
Files: mods/thaumrust_3/src/thaumonomicon_map.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_map.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/screens.md
STATUS: done

THIS RUN: added the module's lines to hooks/src/lib.rs (client_tick_post, and new methods screen_render_post, screen_mouse_button_pressed_pre, screen_mouse_dragged_pre, screen_mouse_button_released_pre, screen_key_pressed_pre), added three entries to the engine reference screens.md, and ran the checks. The two map files are from the earlier run and were not changed.

TEST
- cargo test -q --manifest-path mods/thaumrust_3/Cargo.toml: pass (679).
- cargo clippy -q --manifest-path mods/thaumrust_3/Cargo.toml --all-targets -- -D warnings: pass.
- cargo test -q --manifest-path mods/thaumrust_3/hooks/Cargo.toml: pass (211). Two unused-function warnings are in this module: open() and page(), which wait for the tickets below.
- make contract-check MOD=thaumrust_3: exits with 136 problems for the whole mod; none names research, thaumonomicon or a builder. Those I saw are placeholder scenarios of other blocks, for the test-smith.
- NOT DONE: no scenario was played and no photo looked at.

FOR THE NEXT TICKETS
- glue::blocks::thaumonomicon_map::open() (client): the map opens at the next client tick at the research finished last, else where it was closed (thaumcraft-3-thaumonomicon-5).
- page() -> Option<&'static Entry>: the research whose pages are open. While it is Some this module draws nothing and leaves the mouse alone; Escape or E goes back to the map from here. Until the pages tickets draw, a click on a finished research shows no window.
- icon_item(host, entry): the icon's item, with c:nuggets/<metal>, then c:ingots/<metal>, as fallback (thaumcraft-3-tin-5).

ASSUMED, NOT SEEN: the engine draws no background behind a mod's own screen (its documentation says only that the mod draws the screen), so the module draws the dimming gradient. If the photos show it twice as dark, remove the fill_gradient call in draw().

DIFFERENT FROM THE JAVA: a click is tested against the map as it is at the click, not the last drawn frame; the view is cut with a clip instead of the depth trick; the inventory key is fixed to E.

DEFERRED: none of the spec section.
CORE-NEEDS: none.

## Resolution

### 2026-12-28T14:34:35Z · @conductor

The Thaumonomicon's research map is written, unit-tested and now called from hooks/src/lib.rs (tick, drawing, mouse, keys). It has not been seen in the game: the book item does not open it yet (thaumc
