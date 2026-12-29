---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: gravity-gun-3-2
closed: 2026-12-28
closed_by: conductor
---

# gravity_gun spec: 'Block in flight look on Horizon' should say block() takes a BlockKey

The section says to call block(name, properties). The host method is block(BlockKey, &[(&str, &str)]) and a renderer has no host to resolve a key, so the modifier must resolve it (host.block_key) and leave it for the renderer, as block_look.rs does.

## Resolution

### 2026-12-28T18:21:33Z · @conductor

Spec line corrected.
