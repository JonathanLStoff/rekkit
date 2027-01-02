---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:luggage-render
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luggage-item', '@openblocks-luggage-item-2', '@openblocks-luggage-item-3', '@openblocks-luggage-mob']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: luggage mob and item: model, entity renderer, item renderer

model.rs: the body (16 x 7 x 8 at (0, 13, 0)), the lid (16 x 2 x 8 from (0, 13, 4), pitch only lifting while walking), and 21 legs (1 x 4 x 1 at height 20, a 7 x 3 grid, x -6 to 6 and z -2 to 2 in steps of 2), texture size 128 x 64. render.rs: shadow radius 0.5; texture luggage.png or luggage_special.png; the body tint when special; the creeper overlay on pass 1 only when special and named with an owner (scroll age * 0.01, grey 0.5, additive, lighting off); pass 2 restores. item_render.rs: the mob model in the item's place for every item type, translated 0.5 in x and z, the inventory cleared to 27 then read from the tag, lightmap off afterwards. Done: make contract-check clean for luggage (its item drawing) and luggage_mob (its drawing); L3 scenarios pass.

Size: ~120k tokens.
Covers: luggage, luggage_mob, luggage_special_form
Read first: spec model (ModelLuggage), entity renderer (EntityLuggageRenderer), item renderer (ItemRendererLuggage), luggage_mob: special form
Java: ModelLuggage:14-61, EntityLuggageRenderer:23-53, EntityLuggageRenderer:55-73, ItemRendererLuggage:30-51
Files: mods/openblocks/src/luggage/model.rs, mods/openblocks/src/luggage/render.rs, mods/openblocks/src/luggage/item_render.rs

## Comments

### 2026-12-30T16:57:51Z · @domain-builder

[domain-builder] done: Model, special look with the charge, and the item's drawing.
Files: mods/openblocks/hooks/src/luggage/render.rs, mods/openblocks/src/luggage/model.rs, mods/openblocks/src/luggage/render.rs
Unit tests: cargo test luggage 22 passed (domain), hooks 4 passed; clippy has nothing for these files; check-mods OK. Runs lug9-lug13 are on one build (no failures except the middle click, fixed after it); lug14 is on the last build. Pictures looked at: standing from the front and turned to both sides (lug3), walking with the lid opening and legs swinging, special with an owner and the moving charge (lug6), item in slot, hand and on the ground (lug5, lug6). Held bag scenario passed (lug13). The charge is drawn after the translucent blocks, so a luggage seen through water or stained glass may show it differently; not looked at.

## Resolution

### 2026-12-30T16:57:51Z · @conductor

Model, special look with the charge, and the item's drawing.
