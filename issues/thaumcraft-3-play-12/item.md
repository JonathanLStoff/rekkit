---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-8
---

# thaumrust_3: play the crystal_core and node_magnet scenarios once the wand starts the core

Not played: the server tick, the chunk reload (active and speed kept, pillars in a chunk that loads later), and the runes on the client are only compiled and unit-tested. Whether BlockEntityRef::data answers on a client before the first sync is also unseen; if not, a core starts there at rest until the next message.
