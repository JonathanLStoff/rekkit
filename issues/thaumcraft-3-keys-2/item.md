---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-misc-b
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Keys and hand mirror: contract B

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~148k tokens.
Covers: iron_arcane_key, gold_arcane_key, magic_hand_mirror
Read first: spec Arcane keys, Owned blocks, Magic Hand Mirror
Java: ItemKey:43-155, ItemHandMirror:41-102
Files: planning/mods/thaumrust_3.contract_b/iron_arcane_key.json, planning/mods/thaumrust_3.contract_b/gold_arcane_key.json, planning/mods/thaumrust_3.contract_b/magic_hand_mirror.json

## Comments

### 2026-12-28T01:24:46Z · @test-smith

[test-smith] done: Contract B for iron_arcane_key, gold_arcane_key and magic_hand_mirror: 13 scenarios, each of the 7 outlined attributes covered; not yet played, and the tooltip half of 'shows where' has no direct check.
Files: planning/mods/thaumrust_3.contract_b/iron_arcane_key.json, planning/mods/thaumrust_3.contract_b/gold_arcane_key.json, planning/mods/thaumrust_3.contract_b/magic_hand_mirror.json
STATUS: done. TESTS: 13 contract scenarios added (iron 5, gold 4, mirror 4), none played because the port does not exist yet; cargo test passes (1 existing test, none added). E2E: dry-run pass; it was not confirmed that the dry run reads contract_b, so it only proves these files broke nothing. The JSON was parsed separately. The other contract folder was not opened. UNTESTED: tooltip text, glint, rarity and sounds (no known step reads them; 'shows where' is proven by behaviour: a key refuses a second door or plate, a mirror opens by its newest link); a link into an unloaded dimension; the hand mirror's vis cost and an item it cannot send (outlined under the mirrors subsystem). COMMAND NEEDED: read the tooltip lines of a held item. HOW THE STRANGER IS MADE: there is one test player, so the owner links a key, breaks the block in creative (the Java does not restore it then, BlockArcaneDoor#removeBlockByPlayer) and /setblock puts an ownerless one at the same position (TileOwned.owner is ""). ASSUMED, not from the Java: a /setblock door or plate has no owner; the door uses vanilla's state names half and open; `break` mines in the current game mode; `use` with keep picks the linked key from the inventory; the `ui` reply names slots 'slot-' (as buildrust's pump contract does). SPEC: 'Owned blocks' is right that a level 1 guest can link only iron keys (ItemKey:64, itemstack.j() == 0).

## Resolution

### 2026-12-28T01:24:46Z · @conductor

Contract B for iron_arcane_key, gold_arcane_key and magic_hand_mirror: 13 scenarios, each of the 7 outlined attributes covered; not yet played, and the tooltip half of 'shows where' has no direct chec
