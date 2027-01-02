---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:be1-gui-popup
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-textures-5', '@thaumcraft-3-research-12', '@thaumcraft-3-research-10', '@thaumcraft-3-research-11', '@thaumcraft-3-hud', '@thaumcraft-3-hud-2', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Research completed popup

The box that slides in for 3 s when a research is finished, one after another. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/world.md` and `screens.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~70k tokens.
Covers: research, hud
Read first: spec Research completed popup
Java: GuiResearchPopup:62-179
Files: mods/thaumrust_3/src/research_popup.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_popup.rs

## Comments

### 2026-12-28T06:56:23Z · @domain-builder

[domain-builder] done: The research completed popup is written and wired to the ResearchFinished message: queue, 3 s clock, slide, shrunk name, icon. Compiled and unit tested, not seen in play: nothing sends the message yet.
Files: mods/thaumrust_3/src/research_popup.rs, mods/thaumrust_3/hooks/src/glue/blocks/research_popup.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/render.md
TEST: cargo test on mods/thaumrust_3 pass (439), clippy -D warnings on it pass, make contract-check OWNER=domain-builder clean, hooks crate tests pass (178). Clippy with -D warnings on the hooks crate fails on dead code of modules whose callers are not written yet; the only one of mine is take_last_learnt, which waits for the map. WIRING: one arm in glue/net.rs receive, one new method gui_render_post in lib.rs. It draws over open screens and with F1, and only while there is a local player, as GUITicker#tickEnd does. The box is the game's sprite minecraft:toast/advancement in place of /achievement/bg.png; that it looks the same and that the sprite name resolves is not checked in play. A key that is not in the research list is ignored (the original would crash). DEFERRED: the Config.foundIMP variant of the text and icon (GuiResearchPopup:120-162), which neither the spec nor the contract mentions; what sets it was not looked up. SCENARIOS: none played. CORE-NEEDS: none.

## Resolution

### 2026-12-28T06:56:23Z · @conductor

The research completed popup is written and wired to the ResearchFinished message: queue, 3 s clock, slide, shrunk name, icon. Compiled and unit tested, not seen in play: nothing sends the message yet
