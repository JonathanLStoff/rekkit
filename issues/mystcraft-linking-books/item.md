---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:items-linking-books
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-item-contracts', '@mystcraft-item-contracts-2', '@mystcraft-item-contracts-3', '@mystcraft-item-contracts-4']
---

# mystcraft: Linking books: age book and linkbook use, binding and travel

Build the linking base and both books: first-update binding (age book) and link recording (linkbook), right-click opening container 4, travel with permission, durability 10 and max stack 1. Done: make contract-check clean for agebook and linkbook; their level 2 and 4 scenarios pass.

Size: ~120k tokens.
Covers: agebook, linkbook
Read first: spec 4. Tools, armor, items, 9. Hooks needed
Java: ItemLinking#activate, ItemLinking#validate, ItemLinking#createEntity, ItemAgebook#initialize, ItemLinkbook#initialize
Files: mods/mystcraft/hooks/src/items/linking.rs, mods/mystcraft/hooks/src/items/agebook.rs, mods/mystcraft/hooks/src/items/linkbook.rs, planning/mods/mystcraft.contract/agebook.json, planning/mods/mystcraft.contract/linkbook.json
