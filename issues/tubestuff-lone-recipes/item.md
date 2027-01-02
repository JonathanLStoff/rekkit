---
created: 2027-01-02
updated: 2027-01-02
type: bug
status: open
priority: high
epic: quite-dead-walk
labels:
- mod:tubestuff
- ticket
- role:content-author
- step:4
- fix-first
---

# tubestuff: the buffer and the retrievulator cannot be made without another mod

Every recipe of `buffer` (buffer_buildrust, buffer_rustpower_2) and of `retrievulator` uses items of BuildRust or RustPower 2. With TubeStuff alone a player can make neither.

Read the original's recipes. Each needs another mod there too: give each a recipe of its own from vanilla items that loads only when neither mod is there (`neoforge:conditions` with `neoforge:not` and `neoforge:mod_loaded`), at about the same cost. When the block does nothing without the other mod, write `"needs_mod": "<why>"` in its contract instead.

Acceptance: `python scripts/crack_checks.py tubestuff` no longer lists it; `make check-mods MOD=tubestuff` passes; with TubeStuff alone in the game the recipes load and craft the two blocks.

owns: mods/tubestuff/content/data/tubestuff/recipe, planning/mods/tubestuff.contract
