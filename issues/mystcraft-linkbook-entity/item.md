---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:entities-linkbook
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-entity-contracts', '@mystcraft-entity-contracts-2', '@mystcraft-linking-books']
---

# mystcraft: Linkbook entity: spawn on travel, hold the book, health and drop

Build the linkbook entity: spawned by a travelling linking book, holds the book in its inventory, health follows the book, drops the book at 0 health, fire damage doubled. Done: make contract-check clean for linkbook_entity; its level 2 and 4 scenarios pass.

Size: ~90k tokens.
Covers: linkbook_entity
Read first: spec 2. Systems, 9. Hooks needed
Java: EntityLinkbook#EntityLinkbook, EntityLinkbook#a, EntityLinkbook#getBookHealth
Files: mods/mystcraft/hooks/src/entities/linkbook_entity.rs, planning/mods/mystcraft.contract/linkbook_entity.json
