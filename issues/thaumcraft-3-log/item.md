---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-5
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: log blockstate has no axis variants

blockstates/greatwood_log.json has a single variant, so a log laid on its side would still show its ends on top and bottom. The contract draws the ends on the two faces of the stored axis. silverwood_log.json was not read in full; check it too. Owner: content-author.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
