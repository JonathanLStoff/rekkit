---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: screens, jar, notes and giant follow the Java

# thaumrust_3: screens, jar, notes and giant follow the Java

Findings of earlier agents. For each: first check whether it is already done; if not, read the Java member it names (`make java-show DIR=assets/decompiled/Thaumcraft MEMBER=...`) and make the port do what the Java does. Say per point: done before / fixed (file:line) / not a difference (why).

- Thaumonomicon aspect tooltips on a left infusion page can be covered by the right page. PageDraw.tip and tip_lines in hooks/src/glue/blocks/thaumonomicon_pages.rs are private, so thaumonomicon_recipes.rs draws an aspect's tooltip itself with gui_tooltip, which draws at once: the page and arrows drawn after it lie over it. Give PageDraw a pub method that sets the tip from an aspect (as crucible_page does) and call it instead of aspect_tip.
- does a click on a warded jar wobble it? Spec and contract say yes, the Java no. BlockJar#a:136-186: sound and wobble are inside `if (te instanceof TileJarBrain)`; for a TileJarFillable the click only returns true. The spec section 'Warded Jar block entity', the ticket and the notes of warded_jar.json say an empty hand wobbles it. Built as the ticket says. If the Java decides: remove WOBBLES and the sound from glue/blocks/warded_jar.rs (keep `clicked` answering true) and its tick line in lib.rs, and correct spec and notes.
- new crucible notes written with a full pack lose their first progress. ResearchManager#createResearchNoteForPlayer:56-63 drops the notes and still returns them, so the craft progresses them, says 'You've learned something new!' and can give the item. research_items::find_or_write drops them and answers None, so crucible_wand says the findings can't be recorded and gives no item, though ink and paper are used. Fix in hooks/src/glue/items/research_items.rs: answer the note without a slot and let the caller drop it once progressed; then adapt crucible_wand::succeeds.
- giant angry zombie's shadow is too wide. The original's shadow radius is a fixed 0.5 (ClientProxy:237). The engine multiplies the template's radius by minecraft:scale, 2.2 to 3.2. Setting shadow_radius to about 0.23 in giant_angry_zombie.json matches it when calm.
- the arcane bellows pump as an item in the inventory. TileBellowsRenderer:25-28 draws the item with the bag at sin(player ticks / 8) * 0.3 + 0.7, looking north. Our item is the still block model. Whether the engine lets a mod animate an item's model was not looked up.

Acceptance: a unit test for each rule that can be tested without a game; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` (it now also checks the hooks crate) pass.

owns: mods/thaumrust_3/hooks/src/glue, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/giant_angry_zombie.json

## Comments

### 2026-12-28T21:20:01Z · @hook-engineer

[hook-engineer] partial: Tooltips, warded jar click, crucible notes and giant's shadow now follow the Java. The bellows item's pump is written and registered but not visible until three model files and the item json (not mine to edit) are added.
Files: mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_pages.rs, mods/thaumrust_3/hooks/src/glue/blocks/thaumonomicon_recipes.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_essentia.rs, mods/thaumrust_3/hooks/src/glue/blocks/render_devices.rs, mods/thaumrust_3/hooks/src/glue/items/research_items.rs, mods/thaumrust_3/hooks/src/glue/crucible_wand.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/giant_angry_zombie.json
STATUS: partial
PER POINT:
1. Aspect tooltips: fixed. PageDraw::aspect_tip (thaumonomicon_pages.rs:244) sets the tip that is drawn last; used at thaumonomicon_recipes.rs:68 and by crucible_page. The lava tooltip of structure pages had the same fault and uses PageDraw::name_tip (:249, recipes :124). Test: an_aspects_tooltip_is_its_name_over_its_meaning.
2. Warded jar: fixed, the Java decides (BlockJar#a:136-186 wobbles and rings only for TileJarBrain; TileJar#g starts a wobble only with canSpaz, which TileJarFillable does not set). WOBBLES, the sound and the tick line are gone; clicked (warded_jar.rs:67) still takes the click. No new unit test: only a removal, and clicked needs a host. Spec and contract notes not corrected, not my files: follow_ups.
3. Crucible notes: fixed. find_or_write (research_items.rs:183) answers new notes without a slot when the pack is full; put (:228) drops them. crucible_wand::succeeds (:110) drops them progressed, and also drops them unprogressed when the roll fails, as the original does. Test: notes_without_a_slot_are_progressed_and_never_lost.
4. Giant's shadow: fixed, shadow_radius 0.2273 (0.5 / 2.2). Exact when calm; it still grows with anger, to about 0.73 at scale 3.2, where the original stays at 0.5. Test: a_calm_giants_shadow_is_half_a_block_wide_from_its_middle.
5. Bellows item: the engine can do it (SpecialModelRenderer with SpecialModelContext::FRAME). Renderer thaumrust_3:arcane_bellows is in render_devices.rs:127-175, registered at lib.rs:746, with two tests. NOT VISIBLE YET: the item still uses the still block model until the content of the follow_up exists.
lib.rs is outside the ticket's owns; edited only for the jar's tick line (which the ticket names) and one registration line for the bellows.
Nothing was looked at in a running game.
HOOKS: register_special_model_renderer -> render_devices::special_models -> pumping bellows item; right_click_block -> warded_jar::clicked -> takes the click only; client tick -> warded jar line removed.
GAPS: none.
CHECK: cargo test --locked (hooks) 533 passed; make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

## Resolution

### 2026-12-28T21:20:34Z · @conductor

Done; the bellows item's models in tc3-bellows-item.
