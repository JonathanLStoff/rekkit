---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:contraption-content-glass-spikes
- mod:icbm
- role:content-author
- step:3
- ticket
blocked_by: ['@icbm-contracts-contraption', '@icbm-contracts-contraption-2']
---

# rustbm: Content: glass plate, glass button, spikes (block JSON)

Write gen_contraption.py, which writes the block content JSON for these five blocks (shape, textures, creative tab, hardness and resistance, stack size, the three spike metadata entries). No Rust. Done: the script runs and the JSON validates; contract-check is clean for these five ids.

Size: ~80k tokens.
Covers: glass_pressure_plate, glass_button, spikes, poison_spikes, flammable_spikes
Read first: spec Contraption: Glass pressure plate, Contraption: Glass button, Contraption: Spikes
Java: BBuoLiPan, BEnNiu, BZha
Files: mods/icbm/gen_contraption.py, mods/icbm/content/contraption.json
