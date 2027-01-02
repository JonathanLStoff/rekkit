---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:biome_gen-biome-symbols
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-small-library', '@mystcraft-contracts-biome', '@mystcraft-contracts-b']
---

# mystcraft: Biome symbols and selector

One age symbol per biome: identifier is the biome name, display name is the split name plus ' Biome', words Nature, Nurture, Encourage and the biome name. Sets average ground level from the biome's height and depth. Done: level 3 scenario reads the symbol's display name; level 4 scenario shows ground level follows the biome.

Size: ~100k tokens.
Covers: biome_symbol
Read first: spec World generation & resources
Java: symbol_Biome#registerLogic, symbol_Biome#formatted, symbol_Biome#displayName
Files: mods/mystcraft/hooks/src/worldgen/biome_symbol.rs, mods/mystcraft/hooks/src/worldgen/mod.rs
