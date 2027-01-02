---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- mod:openblocks
- step:3
- role:content-author
- needs-all-items
closed: 2026-12-30
closed_by: conductor
---

# openblocks: creative tab file and three names

The mod's one creative tab, once the blocks and items exist, and three names that are still made up.

1. mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json in the shape of mods/oxidized_shards' tab: title `itemGroup.openblocks.openblocks`, icon `openblocks:flag`, items in the order of src/creative_tab.rs, each group's own list from its `## For base` heading (every colour, every trophy, normal and inverted sky, the crayons and pencils as components), then the eleven materials. Every id that the mod registers and the original shows is in it once.
2. en_us.json: the imaginary item is "Magic Crayon" or "Magic Pencil" by its kind (jar: item.openblocks.crayon.name, item.openblocks.pencil.name), an empty tank item is "Tank" and a filled one "%s Tank" with the fluid's name (jar: tile.openblocks.tank.filled.name), the mounted_block entity is "Floating Block" (jar: entity.OpenBlocks.Block.name). Use the keys the item code of these groups asks for.

Done: make check-mods MOD=openblocks is clean, and a script shows that every item id of the mod is in the tab and every name comes from the jar.

Size: ~60k tokens.
Covers: creative_tab
Read first: spec Creative tab (`tabOpenBlocks`)
Files: mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/lang/en_us.json, mods/openblocks/src/creative_tab.rs

## Comments

### 2026-12-31T04:47:02Z · @subagent

[subagent] done: The creative tab stands in the original's order (220 entries), the flag once; empty maps in it work; the search hides the two items the original hides; three made-up names corrected.
Files: mods/openblocks/content/data/openblocks/horizon/creative_tab/openblocks.json, mods/openblocks/content/assets/openblocks/lang/en_us.json, mods/openblocks/tests/creative_tab.rs, mods/openblocks/hooks/src/base/search_tab.rs, mods/openblocks/hooks/src/base/mod.rs, mods/openblocks/hooks/src/lib.rs, planning/mods/openblocks.contract/zz_tab.json
STATUS: done. TEST: cargo test --test creative_tab, 6 passed; hooks clippy and check-mods clean. PLAYED on the final build native-data-e0e5dbecf7fb: run tab4 3 of 3 (order, empty maps, what entries hold), run tab6 6 of 6 (cans, sky, books, three searches). Counter-proof: run tab3 on the build before search_tab.rs, both hidden-item scenarios fail. All five scroll positions and ten tooltips looked at. PROOFS: paintcan 16 stacks and empty_map four: it_lists_every_kind_once; canvasglass hidden: it_leaves_out_only_the_glass_canvas_and_the_height_map (tab) and 'tb6 the search finds the canvas and no canvasglass' (search). DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-31T04:47:02Z · @conductor

The creative tab stands in the original's order (220 entries), the flag once; empty maps in it work; the search hides the two items the original hides; three made-up names corrected.
