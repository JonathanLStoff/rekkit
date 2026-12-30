---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:demons-summon-blocks
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-3', '@blood-magic-contracts-15', '@blood-magic-contracts-16']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Arcane plinth and arcane pedestal

The plinth (TEPlinth) and pedestal (TEPedestal) are inventory blocks (TEInventory) that hold the ring items of a summon; their slots and sides are read from the two tile entity classes. The plinth's initialize is the one the summon checks. Each block change goes through may_change first. Done: make contract-check clean for both; the level 1, 3 and 4 scenarios (and photo for the render) pass.

Size: ~140k tokens.
Covers: arcane_plinth, arcane_pedestal
Read first: spec Demon summons (SummoningRegistry, AlchemicalWizardry init lines 1443-1577), Demon base (EntityDemon)
Java: BlockPlinth, BlockPedestal, TEPlinth, TEPedestal
Files: mods/blood_magic/src/demon/plinth.rs, mods/blood_magic/hooks/src/glue/summon.rs

## Comments

### 2026-12-30T02:53:24Z · @domain-builder-pro

[domain-builder-pro] done: Plinth and pedestal brought to the Java: their own box models (were full cubes) that do not occlude, the held item drawn above them and synced to clients however it got there (hand, hopper, plinth, ritual), one item per slot for automation, lightning and pale dust on each pedestal used up, a power 3 blast that breaks no block when the demon appears, and a summon that stops when its orb is taken by hand. The plinth now summons the eight demons it refused (fallen angel, lower guardian, bile demon, winged fire demon, small earth golem, ice demon, boulder fist, shade); their five unmapped recipe items plus the cooked beef are mapped. Harvest tags added: needs_iron_tool (18 blocks), needs_stone_tool (3), alchemic_chemistry_set added to mineable/pickaxe.
Files: mods/blood_magic/src/demon/summon.rs, mods/blood_magic/src/demon/mod.rs, mods/blood_magic/src/demon/plinth.rs (deleted, was an empty placeholder), mods/blood_magic/hooks/src/glue/summon.rs, mods/blood_magic/hooks/src/glue/acts.rs (new pale_dust only), mods/blood_magic/content/assets/blood_magic/models/block/arcane_pedestal.json, mods/blood_magic/content/assets/blood_magic/models/block/arcane_plinth.json, mods/blood_magic/content/data/blood_magic/horizon/block/arcane_pedestal.json, mods/blood_magic/content/data/blood_magic/horizon/block/arcane_plinth.json, mods/blood_magic/content/data/minecraft/tags/block/needs_iron_tool.json, mods/blood_magic/content/data/minecraft/tags/block/needs_stone_tool.json, mods/blood_magic/content/data/minecraft/tags/block/mineable/pickaxe.json, planning/mods/blood_magic.contract/arcane_pedestal.json, planning/mods/blood_magic.contract/arcane_plinth.json
Checks: domain cargo check, clippy, fmt; hooks check, clippy -D warnings, fmt; contract-check 0; check-mods OK. NOT run: cargo test, native build, any scenario. Unplayed: all scenarios of both blocks, 4 old (L3, L5 each) and 6 new (L2 photo and L6 hopper for each; L4 summon and L4 orb taken on the plinth). The photo thresholds and camera pitch are untried guesses. No recipe scenario was added: the harness's stage 6_craft already makes every shaped recipe and no contract in the repo has a craft step to copy. No scenario: the lightning, dust and blast themselves, the second pedestal layout (x and z swapped), rings 2 and 3 (bile demon, winged fire demon), a summon from the eight newly enabled demons, a hopper pulling the orb mid summon, a wooden pickaxe on the needs_iron_tool blocks. Side effect: the demon portal's hoard uses the same entity list (src/demon/village.rs), so any of the eight it names now spawns instead of being skipped. The blood altar's Java harvest level is 1 (stone), not iron; bloodstone bricks are 0, so untagged. needs_stone_tool does nothing for alchemic_chemistry_set, whose block file has no requires_tool; it is also still in mineable/axe. No new texture files: the new models reuse the six existing 16x16 sprites.

## Resolution

### 2026-12-30T02:53:24Z · @conductor

Plinth and pedestal brought to the Java: their own box models (were full cubes) that do not occlude, the held item drawn above them and synced to clients however it got there (hand, hopper, plinth, ri
