---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-block
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-altar-4', '@blood-magic-altar-5', '@blood-magic-acts', '@blood-magic-contracts', '@blood-magic-contracts-2']
closed: 2026-12-28
---

# blood_magic: Blood altar block and tile entity: right-click, slot, LP

hooks/src/glue/altar.rs: blood_altar (BlockAltar and TEAltar, one inventory slot). Shape and faces from its contract. Right-click: sneaking does nothing; an empty slot with a held item takes one into the slot and starts the cycle; an empty hand with a filled slot gives the item back and sets the altar inactive; a divination or seer sigil shows the LP and tier in chat; an IAltarManipulator item passes. Done: contract-check is clean for blood_altar and its scenarios at their levels pass; photo for the block.

Size: ~150k tokens.
Covers: blood_altar
Read first: spec Block and tile entity, blood_magic: block registry (blocks part)
Java: BlockAltar#func_149727_a
Files: mods/blood_magic/hooks/src/glue/altar.rs

## Comments

### 2026-12-28T19:59:18Z · @hook-engineer

[hook-engineer] partial: Blood altar hooks not written: budget reached after research; altar.rs is still the placeholder.
HOOKS: none yet. GAPS: none found in horizon. CHECK: make check-mods MOD=blood_magic not run (no code). Remaining work and the event shapes gathered are in target/fleet/progress/blood-magic-blood.md. Event structs are in mods/rustpower_2/.horizon/sdk/api/crates/horizon-mod-vocab/generated/mod_api_generated.rs (horizon/ source has them only via macro). Design: block_container with 1 slot (engine stores under Items), block_fluids for the LP input tank, block entity nbt keys as the brief names, tier re-read in Cycle::due, recipes a None placeholder.
