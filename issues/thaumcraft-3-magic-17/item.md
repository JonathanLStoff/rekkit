---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: magic_mirror texture is not sprite ss_core.png#112

contract-check, there before this ticket: block/magic_mirror.png shows the frame with glass in it, sprite 112 is the empty frame, and asset-map.json still records it as a plain slice of 112. Either the texture or the contract and asset-map entry is wrong.

## Resolution

### 2026-12-28T17:55:35Z · @conductor

In the ticket tc3-loose-7.
