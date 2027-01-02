---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- mod:thaumrust_3
- step:1
- story
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: 1 Spec

## Description

## Comments

### 2026-12-27T22:27:22Z · @spec-writer

[spec-writer] done: Map of Thaumcraft 3.0.3 (1.4.7 only): overview, systems, structures, world generation, registry, recipes, hazards, hooks, and the features outline.
Files: planning/mods/thaumrust_3.md, planning/mods/thaumrust_3.features.json
STATUS: done (map mode). SPEC: planning/mods/thaumrust_3.md. REGISTRY: 100 block ids from 24 original blocks, 94 item ids (92 in the outline; nitor and arcane_door are listed as blocks), 18 entities, 4 multiblocks, 24 systems, 185 recipes (39 crafting, 46 arcane, 78 infusion, 11 crucible, 5 smelting, 6 smelting bonus; ore-dictionary recipes in Config#initModCompatibility not counted), 14 GUIs. HOOKS: API 8-40. CORE: inventory, side, frequency::DyeColor, multiblock, util, hooks; nothing new. OPEN: 5. Scope is 1.4.7 only by the coordinator's change of 2026-12-27; nothing in either file comes from 4.2.3.5. CHECKS: fleet-tickets CHECK=1 fails only because there are no tickets yet; contract-check reports 192 missing attributes, all due to map mode, and no duplicates. Behaviour not read is marked confirm in the spec.

### 2026-12-27T22:27:52Z · @conductor

Reopened: the map round is done, the part round (tc3-spec-*) is not. Decisions on the map's open questions: (1) licence: a person settles it before release, does not hold the port. (3) Metals from rustpower_2/thermal_expansion absent: their recipes switch off, as the original does. (4) Aura regeneration: if the 1.4.7 Java already moves a node back toward its base level, keep the original's rate and only make sure a node at 0 also recovers; otherwise +1 vis per node per 1200 ticks (one minute) while its chunk is loaded, up to base, as one named constant. (5) Flying Carpet and Rod of the Nine Hells: the items part looks for loot or research sources; if none, creative only as the original.

### 2026-12-27T22:35:16Z · @conductor

block_entities, not confirmed from the Java (for the tickets and the Check step): who the pressure plate's third setting accepts (BlockWoodenDevice read to line 470); what stops ItemPortableHole#createHole; the crucible's contact damage type (lh.m); what uses TileFloatingCrystalRenderer. Before filing tickets, one spec-writer pass must add the cross-part 'after' links: spec-add-dependencies, spec-order-parts, spec-infernal-furnace, spec-blocks-part.

### 2026-12-27T22:42:21Z · @conductor

Order edits for the linking pass, besides those already noted: be1-gui-infusion after be2-altar-craft; be1-gui-research-table after be2-research-table; be1-gui-hand-mirror after be2-mirror-transport; be1-render-starfield after be2-mirror-link; be1-plate after be2-owned; be1-gui-golems and -advanced after ent-golem-core; ent-golem-supply after be2-marker. The blocks part must skip be1's and be2's blocks and still has the 16 warded stones and warded glass (use be2-owned).

### 2026-12-27T22:43:58Z · @conductor

For the linking pass: write the four world generation decisions above into their tickets (og-nodes: scattered features; sg-tower-village: add_template_pool_elements; greatwood and ore heights as the original), and add the after keys thaumcraft-3-order-2 lists. og-mound-template waits for a person's yes to a converter script; og-mound and og-hilltop wait on it.

### 2026-12-27T22:48:33Z · @conductor

Linking pass, mound: og-mound-template is no longer blocked. Its description must say: run 'py -3 scripts/convert_mound.py --mod-id <id> --out <the .nbt>' and never read the class; write the loot table chests/burial_mound (vanilla dungeon table plus 1 in 20 one of the five elemental tools). Three chests, not one: (9,1,7) jungle temple loot facing south, (9,1,11) stronghold library loot facing north, (10,1,9) the mod's table facing west. Spawners: skeleton (4,5,4), zombie (4,5,14). After make rename-mod the converter must run again with the new id.

### 2026-12-27T22:49:08Z · @conductor

For the other parts: does any flux event or other class place BlockFluxGoo (the blocks part found none besides itself and its falling entity)? For the linking pass: correct the map's Hazards and the entities part's 'Falling flux goo' section to the Java, and add tickets that create and declare the src/ modules the be1, be2 and bl code tickets fill (as og-modules-logic does).

### 2026-12-27T22:50:50Z · @conductor

Decisions from the items part: (a) Wand of Fire: keep the original's free early release (not in planning/classic-bug-policy.md). (b) Flying Carpet: the original never places the entity, has no recipe and no creative tab entry for it. Default: register the item (creative tab, because the harness wants every item there) with no use, and defer the carpet entity and its riding tickets (ent-carpet and what only it needs) until the person says otherwise; they have been asked. (c) Rod of the Nine Hells: creative only. (d) The name is Wispy Essence. Linking pass, items: add it-contract-systems-a/-b and their after links on it-wand-vis, it-wand-build, it-gear-repair; confirm recipe line ranges and java members; contracts for the shared ids alumentum, flying_carpet, iron_golem_guardian; test-smith contract pairs for the features be1/be2/ent tickets cover.

### 2026-12-27T22:52:42Z · @conductor

Linking pass, scope: mark flying_carpet (item and entity) and the Rod of the Nine Hells deferred in the spec and the outline, with the reason and date; remove their tickets (ent-carpet, it-carpet-*, the rod's) and take them out of shared tickets, covers and after lists; correct the registry counts. Wand of Fire ticket and its contract tickets: early release charges the wear for the time used, with a test for it (replaces decision (a) above). Overrides decisions (b) and (c) above.

### 2026-12-27T22:56:31Z · @conductor

Aura: other2 confirms the 1.4.7 code never regenerates a node by itself, so the rule is +1 vis per node per 1200 ticks up to base, from 0 too (AURA_REGEN_TICKS), a deliberate change. For the linking pass: the MUST COME AFTER list in tc3-spec-other2's report (target/fleet/inbox/done/) and its three open follow-ups. Decided there: Haste is applied once, by the enchantment's movement_speed attribute, and it-gear-boots does not add it again; its air speed is dropped only if the engine has no way to do it. Chest loot: an extra roll with the original's weights over the vanilla total.

### 2026-12-27T22:58:05Z · @conductor

Cross-part order applied by script to all part files except other3: 152 after links from the reports, no cycles; the five carpet tickets removed and flying_carpet and rod_of_the_nine_hells taken out of covers. First-person hand drawing exists in the engine (hooks render_hand, render_arm). Flux goo stays creative only. Left for the linking pass by a spec-writer: the rod's text in shared tickets, contract pairs for features, module tickets, spec corrections, other3's links.

### 2026-12-27T23:02:30Z · @conductor

other3 is partial. Left: (1) links from its report (script ready, applied after the linking pass ends); (2) o3-modules must not declare client::aspect_icon, o3-aspect-icon does and lists glue/client/mod.rs; (3) compare registrations of blocks, items, entities, tile entities with the merged outline; (4) Config:2913-3039 unread (silver, part of lead). Decided: research entries are Rust tables (o2-research-a to -d, entries_a.rs to entries_d.rs); o1-research-model has no JSON loader. Recipes of blocks belong to o3-recipes-*: take the word out of be1-content-*.

### 2026-12-28T04:12:45Z · @conductor

Differs from the original (make contract-check)

## Resolution

### 2026-12-27T22:27:22Z · @conductor

Map of Thaumcraft 3.0.3 (1.4.7 only): overview, systems, structures, world generation, registry, recipes, hazards, hooks, and the features outline.

### 2026-12-27T23:07:48Z · @conductor

Spec for 1.4.7: 100 blocks, 90 items, 17 entities, 3 deferred entries, 408 tickets (47,055k). Registrations and recipes compared with the Java. The tracker's order and texts compared with the ticket files: no difference.

### 2026-12-28T04:40:31Z · @conductor

Closed again: the outline matches; reopened only by a check run while the mod was paused.

## Reopen Notes — 2026-12-27

_Add rationale for reopening here._

## Reopen Notes — 2026-12-27

_Add rationale for reopening here._
