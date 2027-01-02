---
created: 2027-01-02
updated: 2027-01-02
type: bug
status: open
priority: high
epic: thaumcraft-4
labels:
- mod:thaumrust_4
- ticket
- role:test-smith
- step:4
- fix-first
---

# thaumrust_4: 8 blocks have a screen their contract denies

The contract of each says `"gui": null` (a right-click opens nothing), and the mod gives each a screen: alchemical_furnace, arcane_bore, arcane_spa, arcane_worktable, deconstruction_table, focal_manipulator, hungry_chest, research_table.

1. Read the original's right-click of each block (`make java-show`).
2. It opens a screen there: write that screen into the contract's `"gui"` (size, title, slots) from the original, then compare the mod's slots and picture with it and fix what differs. The standard test "opens its screen" then applies by itself.
3. It opens none there: take the screen out of the mod. Something else of the block's opens it (an item, a villager): `"no_screen": "<why>"` in the contract.

Never use `"no_screen"` just to quiet the check.

Acceptance: `python scripts/crack_checks.py thaumrust_4` no longer lists it; `make contract-check MOD=thaumrust_4` has no new line; each of these blocks is right-clicked in the running game and its screen seen (`scripts/qa/run_part.py`).

owns: planning/mods/thaumrust_4.contract, mods/thaumrust_4
