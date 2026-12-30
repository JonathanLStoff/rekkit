---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: check the golem's place and size in its screen against the original

GOLEM_BOX and GOLEM_SIZE in glue/blocks/golem_screens.rs are estimated from the original's projection and were never seen in play.
