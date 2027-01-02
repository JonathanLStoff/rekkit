---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# tooling: contract-check compares 'shape' with the first multipart model, the harness's 2_shape with the hit outline

For blocks drawn by a renderer inside a full-cube outline (all spell blocks) one value cannot satisfy both: 'full' gives 13 shape problems, the model box is likely to fail 2_shape in the game.
