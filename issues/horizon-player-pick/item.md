---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: open
priority: normal
epic: openblocks-3-code
---

# horizon: player_pick_item is not asked for a mob without a spawn egg

Game::pick_result_of (pick_entity.rs) answers None for it and the hook is told only with a stack. Worked around with client_pick and a message to the server.
