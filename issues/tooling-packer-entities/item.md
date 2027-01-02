---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: open
priority: normal
labels: [tooling]
---

# pack_mod and content_gen: entity types, blocks without an item, creative tab

## Description

Fixed 2026-12-27 while porting thaumrust_3: pack_mod.py accepts horizon/entity_type/<name>.json (documented by Horizon since 6a4d572e); content_gen.py writes no item or creative tab entry for a block with item: false, and lists in the tab only what a horizon/item or horizon/block file defines. Compared on five other mods: only such entries are gone. No unit tests yet.
