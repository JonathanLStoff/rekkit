---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks: corrected scenario for the reload of an inverted panel

The third block stands 6.2 blocks from the player, out of reach, so the scenario cannot pass as written; only its position is changed. Passed in run img5. Paste: {"name": "an inverted panel (Mode 5) survives a chunk reload with its IsInverted and PanelHeight", "level": 5, "covers": ["saved in the block entity only; bad data clamped or ignored"], "steps": [{"hold": "openblocks:imaginary[custom_data={Mode:5b,Uses:10.0f}]"}, {"use": "openblocks:imaginary[custom_data={Mode:5b,Uses:10.0f}]", "on": [1, -1, 2]}, {"wait": 3}, {"reload_chunk": true}, {"expect_data": [1, 0, 2, "IsInverted[^a-z]+1"]}, {"expect_data": [1, 0, 2, "PanelHeight[^a-z]+1"]}]}

## Resolution

### 2026-12-30T12:20:41Z · @conductor

Position moved into reach in imaginary; the inverted panel survives the reload, im1/im2.
