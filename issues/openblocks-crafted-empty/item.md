---
created: 2026-12-30
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-31
closed_by: conductor
---

# openblocks: a crafted empty map keeps its scale as a text

## Description

## Comments

### 2026-12-31T05:44:52Z · @domain-builder-pro

[domain-builder-pro] done: A crafted empty map and one from the creative tab are one stack; the same for the next larger ones.
Files: mods/openblocks/content/data/openblocks/recipe/empty_map.json, planning/mods/openblocks.contract/zz_gate.json
build 2 = data-builds/native-data-492ae6fdcf3c; old build = data-builds/native-data-e0e5dbecf7fb. Written as a number like in the tab it still did not stack: the engine makes an int of a whole number in a recipe result and a byte in the tab (seen in gta1). So the recipe says "Scale": false, which gives the byte 0b in both. Played: gt7 fix four map memories (fails on the old build in gtb3, passes in gta7); gt7 a crafted empty map and one from the creative tab (gta2): a hopper joins the two to a stack of 2, a crafted map made larger has 1b and joins the tab's second map. ItemEmptyMap#createMap writes a byte. The cartographer itself was not given a crafted map; it reads the same byte.

## Resolution

### 2026-12-31T05:44:52Z · @conductor

A crafted empty map and one from the creative tab are one stack; the same for the next larger ones.
