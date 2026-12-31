---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: done
priority: normal
epic: open-blocks
closed: 2026-12-29
---

# horizon: server system message to one player

grave death message on right click and /ob_inventory replies; system message finds only the client chat_line

## Resolution

### 2026-12-29T22:53:05Z · @issuectl

Not a gap: rekkit_hooks::game::Game::native_chat writes a line to one player; a command answers through its own source.
