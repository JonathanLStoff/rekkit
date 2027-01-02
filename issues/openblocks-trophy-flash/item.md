---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: a trophy looks like a zombie pigman for a frame when it is placed

## Description

## Comments

### 2026-12-31T17:47:55Z · @domain-builder-pro

[domain-builder-pro] done: A placed trophy is no longer a zombie pigman for a frame: it is drawn once the server has said which mob it is. Flag, imaginary block and guide likewise.
Files: mods/openblocks/hooks/src/decor/trophy.rs, mods/openblocks/hooks/src/decor/trophy_draw.rs, mods/openblocks/hooks/src/decor/flag.rs, mods/openblocks/hooks/src/imaginary/block_entity.rs, mods/openblocks/hooks/src/guide/block_entity.rs, planning/mods/openblocks.contract/zz_glass.json
CAUSE as the lead read it, from the code: the client made the block entity with the default kind and drew it until the server's data came. The client's own block entity is now empty and nothing but the stand is drawn until the data is there. The right mob at once is not possible: the placement hook a client gets has the item's id, not its data.
THE SAME FAULT, repaired: flag (default colour and angle), imaginary block (drawn as the pencil's), both guides (default size and colour; the real shape then grew out of the default one).
NOT REPAIRED: paint can (the lid is part of the block's model and has the default colour until the data comes; it cannot be left out by itself). By reading: a full tank is empty and a canvas is plain until the data comes. No flash of a wrong look by reading: elevators (colour is in the block), grave, golden egg.
PROOF: no single frame was caught, so the repair of the flash is not shown in the game. A unit test holds the rule (no kind known before the server's data). The trial in zz_glass.json shows that a trophy set by command is a zombie pigman (kind 5) and drawn; it holds on the old build too.
OLDER: trophy 5 of 5 drawn (glf5) and the rest in glf3 and glf7; flag and imaginary in glf3, glf4, glf6; guides in glf2, glf3: all pass. glf4's two failures are sonicglasses' (see openblocks-sonic-256).
make agent-gate MOD=openblocks: passed. 909 domain tests and the hooks crate's tests pass. Build: native-050b304-3828e3cd3744 (2 builds made).

### 2026-12-31T17:54:28Z · @conductor

Unit test only, the first frame could not be photographed. Rest: openblocks-placed-paint. Commit bb9b513ff.

## Resolution

### 2026-12-31T17:47:55Z · @conductor

A placed trophy is no longer a zombie pigman for a frame: it is drawn once the server has said which mob it is. Flag, imaginary block and guide likewise.
