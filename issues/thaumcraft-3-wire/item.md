---
created: 2026-12-27
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: wire KnownNodes to the aura packets, the client tick and its readers

Nothing calls client::nodes yet, so the hud scenarios about nodes cannot pass. The node packet must call update (dimension = the client world's), the delete packet remove; each client tick must call track_world(Some(dim) or None). ease(key, 1.0) is called per tick for up to 10 fluxed nodes of the player's dimension while goggles are worn (GUITicker:87-109), and ease(key, partial) per frame for up to 10 nodes of the dimension within 64 blocks (RenderEventHandler:263-285). The goggles HUD and the Thaumometer needle read closest and previous. Skip if the packet and HUD tickets already cover this.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o2-aura-sync (its text names this issue).
