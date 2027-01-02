---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:block_entities-writing-desk
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contract-writing-2', '@mystcraft-contract-b-8', '@mystcraft-contract-writing', '@mystcraft-contract-b']
---

# mystcraft: Writing desk: tabs, page slots, ink tank, messages

Build the writing desk's 8 slots (4 notebook tabs, 4 page slots at the read positions), its filtered ink tank and its client messages. Done: make contract-check clean for writing_desk; its level 3 and 5 scenarios pass.

Size: ~160k tokens.
Covers: writing_desk_gui
Read first: spec Machines / devices
Java: TileEntityDesk#a_, TileEntityDesk#processMessageData, ContainerWritingDesk#processMessage, GuiWritingDesk#drawPage
Files: mods/mystcraft/src/block_entities/writing_desk.rs
