---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:armour-forge
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-bound', '@blood-magic-scaffold', '@blood-magic-acts', '@blood-magic-core', '@blood-magic-contracts-13', '@blood-magic-contracts-14']
---

# blood_magic: Soul armour forge, filled and empty sockets

Right-click on the server with the forge layout. Every component offset must hold a TESocket, otherwise nothing happens. Each socket is emptied to air (may_change first); an ArmourUpgrade item in a socket is added to the bound piece, other items are lost (kept, it is the original's rule). A lightning bolt strikes 5 above the forge at a random offset within radius 5, and the bound piece for the type drops 1 above the forge. Done: make contract-check clean for the three; the level 1 and 4 scenarios pass.

Size: ~150k tokens.
Covers: soul_armour_forge, empty_socket, filled_socket
Read first: spec Soul armour forge (ArmourForge), Design: rules that hold everywhere
Java: ArmourForge, BlockSocket, EmptySocket, TESocket
Files: mods/blood_magic/src/omega/forge.rs, mods/blood_magic/hooks/src/glue/forge.rs
