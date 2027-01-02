---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: soul-shards-8
closed: 2026-12-28
closed_by: conductor
---

# soul_shards: confirm 'execute if items block' works on Horizon before the forge scenarios are judged

The slot-order (level 6), reload and some smelting scenarios use it to tell the three slots apart. If the engine lacks it they fail with a correct port, and the test-smith should change them to expect_slot in the open menu.

## Resolution

### 2026-12-28T22:45:57Z · @conductor

Works: 'execute if items block 2165 100 1024 container.0 ...' answered in the first run in the game.
