---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the 200-tick aura resend misses nodes whose base is less than the player's distance

glue/aura.rs (not my file) has no function that lists all nodes, so aura_sync::send finds unchanged nodes with within_base around each player. A node of base 9 seen from 20 blocks is sent when it changes but not resent, so a player who joins or walks up sees it only from 9 blocks. Add to glue/aura.rs `pub fn all_nodes(host) -> Vec<AuraNode>` (or keys) from store.nodes.iter() and use it in aura_sync::send in place of the player loop.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-wire-2.
