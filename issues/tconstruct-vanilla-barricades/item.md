---
created: 2027-01-02
updated: 2027-01-02
type: bug
status: open
priority: high
epic: peculiarly-free-hands
labels:
- mod:tconstruct
- ticket
- role:content-author
- step:4
- fix-first
---

# tconstruct: the four barricades show only vanilla textures

barricade_oak, barricade_spruce, barricade_birch and barricade_jungle use nothing but vanilla's planks, and nothing says whether that is meant.

Read which texture the original gives them (`make java-show`). It uses the vanilla wood too: write `"vanilla_look": "<why>, <file.java>:<line>"` in the four contracts. It has textures of its own: give each barricade one (never a copied or recoloured vanilla texture).

Acceptance: `python scripts/crack_checks.py tconstruct` no longer lists it; `make contract-check MOD=tconstruct` has no new line.

owns: planning/mods/tconstruct.contract, mods/tconstruct/content
