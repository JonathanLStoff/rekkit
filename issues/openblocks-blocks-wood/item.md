---
created: 2026-12-29
updated: 2026-12-30
type: feature
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: blocks of wood burn 300 ticks in a furnace in 1.7.10

Vanilla 1.7.10 burns any block of Material.wood for 300 ticks (from memory of vanilla, not read); the ladder does not. No block file of any mod sets minecraft:cooking_fuel on its item, only item files do: find out whether a block's item can.

## Comments

### 2026-12-30T05:20:35Z · @conductor

Answered 2026-12-30: a block's own file takes components.minecraft:cooking_fuel (burn_time 300); done and played for the ladder. The rule is on the build page. Left: the other Material.wood blocks as their groups come; check all of them in step 4.

### 2026-12-31T03:54:05Z · @domain-builder-pro

[domain-builder-pro] done: Only two blocks are Material.wood, the ladder and the drawing table, and both already burn 300 ticks: nothing was missing
Files: planning/mods/openblocks.contract/zz_left.json
STATUS done. Read from the super call of every Block class: wood (field_151575_d) only in BlockLadder and BlockDrawingTable; both block files have cooking_fuel 300. BlockScaffolding is cloth with a fuel handler of 100 (Config 642-645), and its file has 100. No other block file has a burn time. That vanilla burns Material.wood for 300 ticks is from memory, as in the bead. Passed in ffl (final build, native-050b304-1f60dcedb755) and ffj: the drawing table burns 300 ticks; path, xp bottler and canvas do not burn. The ladder: its contract scenario "a jaded ladder burns for 300 ticks in a furnace" and the scaffolding's (100 ticks) passed in ffn, on the other agent's newer data build native-data-b2104e06d35f. TEST: cargo test (domain crate) 870 pass; clippy of the domain crate clean, of the hooks crate one warning, not mine (crane/draw_line.rs:121, useless f64::from). DEFERRED: see above. CORE-NEEDS: none.

## Resolution

### 2026-12-31T03:54:05Z · @conductor

Only two blocks are Material.wood, the ladder and the drawing table, and both already burn 300 ticks: nothing was missing
