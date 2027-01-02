---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: command that runs the burial mound step at a position

The contract's notes ask for it (site check, template and node together). Without it neither the node nor a refused site can be played. It belongs in glue/commands.rs, with a small public entry in glue/worldgen/mound.rs that takes a level and a column instead of a NewChunk.
