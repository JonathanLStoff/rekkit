---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: send Message::ResearchFinished when a player finishes a research

No code sends it yet (glue/research.rs is a stub), so the popup never shows and its scenarios cannot pass. The sender is both learning from a Discovery (each sibling finished with it gets its own message) and `thaumrust_3 research <player> give <key>`: glue::net::to_player(host, player, &Message::ResearchFinished(key)).

## Resolution

### 2026-12-28T07:35:05Z · @conductor

Now part of tc3-fixes-a.
