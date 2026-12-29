---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: Spells glue for the chain walk (output and input facing, conduit)

spell/chain.rs run() takes a Spells trait. The real implementation needs the orientation methods (IOrientable getOutputDirection/getInputDirection, implemented in TEOrientable, not read) to read each block's sides.
