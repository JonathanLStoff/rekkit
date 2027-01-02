---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-misc-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Keys and hand mirror: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play. Layout, so the two contracts compare: always write `id` (the outline's id); no `type` key and no copy of the outline's `attributes` list (a scenario's `covers` names them); leave out keys whose value is empty or the engine's default; `gui.slots` in the container's own slot order; for a subsystem put every table or number in `facts`, and remarks or COMMAND NEEDED in `notes`, no other keys of your own.

Size: ~148k tokens.
Covers: iron_arcane_key, gold_arcane_key, magic_hand_mirror
Read first: spec Arcane keys, Owned blocks, Magic Hand Mirror
Java: ItemKey:43-155, ItemHandMirror:41-102
Files: planning/mods/thaumrust_3.contract/iron_arcane_key.json, planning/mods/thaumrust_3.contract/gold_arcane_key.json, planning/mods/thaumrust_3.contract/magic_hand_mirror.json

## Comments

### 2026-12-28T01:23:29Z · @test-smith

[test-smith] done: Contract A for the iron and gold arcane keys and the magic hand mirror: 3 files, 15 scenarios, every outlined attribute covered at its level. The scenarios have not been played: the items are not in the port yet.
Files: planning/mods/thaumrust_3.contract/iron_arcane_key.json, planning/mods/thaumrust_3.contract/gold_arcane_key.json, planning/mods/thaumrust_3.contract/magic_hand_mirror.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 15 scenarios added (5 per item), none played or seen to fail yet. cargo test passes (1 existing test; none added). contract-check reports only 'in the contract, not in the port' for the three items; the mod's other contract problems are not from this ticket. SCHEMA=1 only prints the format, so the full contract-check was used to validate.
E2E: dry-run pass. In e2e_actions.json the hand mirror's draft entry now targets magic_mirror as well as stone and is no longer a draft; the keys' entries were already right. Draft entries of other items were left alone.
UNTESTED: the tooltip lines ('shows where' for all three items): the scenarios prove the linked place by what the item does there, and say '(not shown: the tooltip)'. Also untested: rarity, glint, sounds; the vis cost of the hand mirror and items staying in the slot without vis (left to the mirrors subsystem); a linked dimension that is not loaded.
COMMAND NEEDED: read an item's tooltip lines.
To confirm on the first run: (1) the stranger is the same player: the wand removes his block and an ownerless one is set in the same place, as arcane_door.json does; (2) whether a screen is open is read by walking (key w moves the player only with no screen); (3) the item sent is counted with 'data get entity' within 2.5 blocks of the mirror, which assumes a reply 'data: 16'; (4) 'setblock magic_mirror strict' stands a mirror without checking its support.
From the Java, easy to miss: a key returns true from onItemUseFirst on every other block, so holding one keeps a trapdoor or chest from being used (ItemKey:135-137, scenario in iron_arcane_key); a full-access guest can link iron keys only (ItemKey:64); a door's link names its lower half (ItemKey:51-60).
The other contract folder was not opened or seen. arcane_door.json in this folder was read for its step style.

## Resolution

### 2026-12-28T01:23:29Z · @conductor

Contract A for the iron and gold arcane keys and the magic hand mirror: 3 files, 15 scenarios, every outlined attribute covered at its level. The scenarios have not been played: the items are not in t
