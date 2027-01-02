---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: the wrench cannot be crafted: vanilla iron bars take its pattern

## Description

Two rows of three iron ingots give 16 iron bars (seen in the game, run ge3), never the wrench. The recipe equals the original's (Config.java 833-835), where the same clash existed; which one won there is not checked. A person decides: keep the original, or change the pattern. The scenario 'six iron ingots in two rows of three make one wrench' fails until then.

## Resolution

### 2026-12-30T12:06:50Z · @conductor

The user chose the new shape on 2026-12-30: 'i i' / 'iii' / ' i '. Played in the game (run wr2): six iron ingots make one wrench, kept after a chunk reload.
