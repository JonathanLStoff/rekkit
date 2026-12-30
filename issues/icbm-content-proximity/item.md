---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:contraption-content-detector-disrupter-camo
- mod:icbm
- role:content-author
- step:3
- ticket
blocked_by: ['@icbm-content-glass', '@icbm-contracts-contraption', '@icbm-contracts-contraption-2']
---

# rustbm: Content: proximity detector, camouflage, signal disrupter (JSON)

Extend gen_contraption.py and contraption.json for the detector block, the camouflage block and the signal disrupter item (item stats: 25 V, 80000 J, stack size 1). No Rust. Done: the script runs and the JSON validates; contract-check is clean for these three ids.

Size: ~80k tokens.
Covers: proximity_detector, camouflage, signal_disrupter
Read first: spec Contraption: Proximity detector, Contraption: Camouflage, Contraption: Signal disrupter
Java: BYinGanQi, BYinXing, ItHuoLuanQi
Files: mods/icbm/gen_contraption.py, mods/icbm/content/contraption.json
