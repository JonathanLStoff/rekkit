---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: a server reload listener cannot read a tag's files from every pack

ServerReloadContext::read gives only the winning pack's bytes. Tags merge across packs, so thaumrust_3 sees one mod's c:ingots/<metal> file when several have one, and must name other mods' nuggets by id.
