---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3-3-2
labels:
- key:be1-warded-jar
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-warded-3', '@thaumcraft-3-aspects', '@truly-astonishing-transport', '@markedly-fixed-cactus']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Warded jar: stores essentia

One aspect up to 64 with add, take and query functions, the filled jar item dropped when broken with contents, wobble on a click, saving and sync. Rules, numbers and saved state go in the src file; the engine hooks that call them go in the glue file of the same name. Done: make contract-check is clean for what this covers and its scenarios pass at their levels. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/blocks.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Also left for it by others (detail in issues/<name>/item.md): warded jar must implement AspectHolder for `aspect get|set` (thaumcraft-3-warded-17). Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~90k tokens.
Covers: warded_jar
Read first: spec Warded Jar block entity, Aspects
Java: TileJarFillable:40-87, BlockJar:51-87
Files: mods/thaumrust_3/src/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs

## Comments

### 2026-12-28T14:38:26Z · @domain-builder

[domain-builder] done: Warded jar holds one aspect up to 64 with get/add/take/set, saves and syncs, drops a jar of essentia or itself, wobbles on a click, and answers `aspect get|set`. Unit tests, clippy and contract-check pass; no scenario was played.
Files: mods/thaumrust_3/src/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/commands.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md
STATUS: done
TEST: cargo test (domain) pass, 6 new; cargo test (hooks) pass, 218, 1 new; cargo clippy --all-targets -D warnings (domain) pass; make contract-check OWNER=domain-builder clean. Nothing was played in game. In the hooks crate clippy still warns that warded_jar::add and take are unused: the phials ticket is their caller. cargo fmt differences in thaumonomicon_map.rs and arcane_ear.rs are other tickets'.
DEVIATION FROM THE JAVA: the wobble and its sound on a click follow the ticket, spec and contract notes, but the Java shows them for the brain jar only (see the follow_up).
DEFERRED: scenarios that pour or draw with phials, or place a jar of essentia, need glue/items/essentia.rs, which is still empty (tickets for phials and jar of essentia). Drawing the contents is render_essentia's.
FOR THE NEXT TICKETS: glue::blocks::warded_jar::{get, add, take, set}(game, pos, ..). A jar of essentia's custom_data is aspect (the aspect's key, text) and amount (an int); read it with tc::warded_jar::Jar::from_item(&bridge::custom_data(stack)), None = plain item, places an empty jar. Phials: the original refuses to pour above 56, so check the amount before add. Renderer: warded_jar::WOBBLES.get(pos) is [wobblex, wobblez] in degrees; the contents are machine::load::<Jar>(nbt), sent to the clients whole.
ENGINE: ItemStack::set_components replaces the whole patch; LevelHost has no game rules and no item_key (keep the ItemKey from register). Added to blocks.md.
CORE-NEEDS: none

## Resolution

### 2026-12-28T14:38:26Z · @conductor

Warded jar holds one aspect up to 64 with get/add/take/set, saves and syncs, drops a jar of essentia or itself, wobbles on a click, and answers `aspect get|set`. Unit tests, clippy and contract-check
