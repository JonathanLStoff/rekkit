---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun
labels:
- step:1
- mod:gravrust_gun
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: 1 Spec, part blocks

## Description

## Comments

### 2026-12-28T15:17:03Z · @spec-writer

[spec-writer] done: Part blocks: the block-in-flight renderer outlined; 3 tickets, 210k tokens. The mod registers no blocks.
Files: planning/mods/gravrust_gun.parts/blocks.md, planning/mods/gravrust_gun.parts/blocks.features.json, planning/mods/gravrust_gun.tickets/blocks.json
STATUS: done
SPEC: planning/mods/gravrust_gun.parts/blocks.md
COUNTS (registered, outlined), this part's kind only: blocks 0, 0; renderers in the list file (RenderBlock) 1, 1. Other kinds belong to the other passes.
TICKETS: 3 tickets, 210k tokens: blocks-test-look, blocks-test-b-look (60k each), blocks-look (90k). Keys depended on in other parts: entities-flying-block (synced block state), items-model-choice (last items ticket that edits hooks lib.rs). No duplicate: the entities tickets leave drawing to this part.
FOR THE other PART: its tickets that edit mods/gravrust_gun/hooks/src/lib.rs or flying_block.rs must be after blocks-look.
CHECK: make fleet-tickets CHECK=1 reports nothing about blocks.json; it still fails on items.json (test-smith tickets missing for features) and on features no part covers yet.
HOOKS: register_entity_renderers, register_entity_render_state_modifiers (new against section 8 of the spec), attachment_query, BlockEntityDrawContext::block. Read in the engine source, not run.
CORE: none
DECIDED: chests and furnaces in flight keep their facing (the original's item form shows a fixed side).
OPEN: 0

## Resolution

### 2026-12-28T15:17:03Z · @conductor

Part blocks: the block-in-flight renderer outlined; 3 tickets, 210k tokens. The mod registers no blocks.
