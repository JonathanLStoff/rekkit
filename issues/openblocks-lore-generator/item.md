---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-lore
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Lore generator (names and lore sentences)

A template generator with the two grammars (hero names, lore with player and item), capitalised output with whitespace cut to one space. There is no block or item, so no contract ticket. Done: L3 scenarios for lore_generator pass.

Size: ~100k tokens.
Covers: lore_generator
Read first: spec lore_generator
Java: LoreGenerator#generateLore, LoreGenerator#generateName, LoreGenerator#generate, LoreGenerator#createHeroGenerator, LoreGenerator#createLoreGenerator
Files: mods/openblocks/src/gadgets/lore.rs

## Comments

### 2026-12-30T10:39:30Z · @domain-builder

[domain-builder] done: Hero names and item histories from the original's two grammars, pure Rust with unit tests.
Files: mods/openblocks/src/gadgets/lore.rs
PLAYED: nothing; no block or item, and its users (the flim-flam pranks that rename an item and write lore) are not written yet. Proven by 6 unit tests: the first and the last choice of every rule word for word, 4000 random texts (large first letter, single spaces, no space before a comma or point), the shares of the item's and the player's name.
USE: `ox::gadgets::lore::name(&mut random)` and `history(&mut random, player, item)`; `random` gives numbers from 0 to below 1. The caller cuts a name to 64 letters and the history to 30-letter lines, as LoreFlimFlam and RenameFlimFlam do.
UNUSED CODE: nothing had to be marked: both functions are `pub` in a library crate, which clippy never calls dead, and all else in the file is used by them, so a dead rule would still be reported.
KEPT: the original's spelling mistakes (tootbrush, hammoc, slighlty, substitues). LEFT OUT: `main`, which only counts the combinations.

## Resolution

### 2026-12-30T10:39:31Z · @conductor

Hero names and item histories from the original's two grammars, pure Rust with unit tests.
