---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b3-skylands-tendrils
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-symbols-2', '@mystcraft-contracts-skylands', '@mystcraft-contracts-b-31']
---

# mystcraft: Age symbols: skylands and tendrils

Register skylands (noise terrain, cloud height 42.5, horizon 0) and tendrils (cave tunnels from the optional STRUCTURE block; taking it adds 10 times its instability factor). Default rarity 1.0. Done: make contract-check clean for these ids; their level 3 and 4 scenarios pass.

Size: ~100k tokens.
Covers: skylands, tendrils
Read first: spec Age symbols
Java: symbol_Skylands#registerLogic, symbol_Tendrils#registerLogic
Files: mods/mystcraft/src/age_symbols/caves_sky.rs
