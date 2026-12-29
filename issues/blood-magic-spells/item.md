---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: Spells glue for the chain walk (output and input facing, canInputRecieve, conduit)

spell/chain.rs run() takes a Spells trait that reads each block and the next position. The real implementation needs getOutputDirection, getInputDirection, canInputRecieve and the conduit class, none of which are in this brief.
