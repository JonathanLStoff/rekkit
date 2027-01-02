---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-29
closed_by: conductor
---

# outline bear trap: the block falls when its support goes

OpenBlock.func_149695_a breaks every ISurfaceAttachment block whose support is gone (trap, target, big button). The outline does not say it; the port does it.

## Resolution

### 2026-12-30T04:56:40Z · @conductor

Checked in OpenBlock.func_149695_a (lines 317-333): the rule is now in the outline and the redstone page, for all five blocks it holds for; cannon and sprinkler got a scenario for it.
