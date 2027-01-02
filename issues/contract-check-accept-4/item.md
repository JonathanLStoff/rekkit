---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# contract-check: accept nitor's empty model

It reports 6 faces that draw nothing. BlockNitor:40-42 has render type -1 (no block drawn) and the ticket asks for an empty model. Either the contract marks the block as drawn by particles or the checker allows it.
