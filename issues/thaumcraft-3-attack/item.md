---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-charged-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Attack wands: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Wand of Fire: the port differs from the Java on purpose. Letting go early charges the wear for the ticks used (the original zeroes the counter first and charges nothing). Give it a scenario: bare durability, {"use_item": 1}, then the damage component shows about 20 wear (18 to 22), and a second one for a full pull of 50 ticks, about 50. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~148k tokens.
Covers: wand_of_fire, wand_of_lightning, wand_of_frost
Read first: spec Charged wands, Wand of Fire, Wand of Lightning, Wand of Frost
Java: ItemWandFire#getTargets, ItemWandFire:62-96
Files: planning/mods/thaumrust_3.contract/wand_of_fire.json, planning/mods/thaumrust_3.contract/wand_of_lightning.json, planning/mods/thaumrust_3.contract/wand_of_frost.json

## Comments

### 2026-12-27T23:41:41Z · @test-smith

[test-smith] done: Contract A for wand_of_fire, wand_of_lightning and wand_of_frost: 22 scenarios, every outlined attribute covered at its level. Not played in the game: the port does not exist yet.
Files: planning/mods/thaumrust_3.contract/wand_of_fire.json, planning/mods/thaumrust_3.contract/wand_of_lightning.json, planning/mods/thaumrust_3.contract/wand_of_frost.json, mods/thaumrust_3/tests/e2e_actions.json
STATUS: done
TESTS: 22 scenarios added (fire 9, lightning 9, frost 4), none run live. cargo test passes, but the crate has 1 test and none is about these wands.
CHECKS: contract-check SCHEMA=1 only prints the format. The full contract-check fails for the mod (800 problems); for these three wands its only lines are 'in the contract, not in the port', expected before the build. Because that line may hide its other checks, I compared covers with the outline separately: every attribute has a scenario at its level.
E2E: dry-run pass. e2e-gen added the three wands to trigger_items; right, all three act on right-click.
UNTESTED: PvP gating (needs a second player), sounds and particles, enchantability, rarity and no anvil repair (not outlined).
WAND OF FIRE WEAR: as the ticket says, 1 s gives 18 to 22 and a full pull (2.5 s) 47 to 53. With 10 uses left both streams break, from the Java's uses left + 1.
TIMING RISKS, if one fails live without a port fault: use_item 2.5 may start a second pull; use_item 0.2 must land on at least 1 tick; the Frugal ranges are about 3 sigma or wider, so a rare random miss is possible. Frugal on frost relies on held right-click throwing every 4 ticks.
IDS: the enchantments thaumrust_3:potency and thaumrust_3:charging are as in arcane_bore.json; thaumrust_3:frugal is my assumption, by the same pattern. The shard is thaumrust_3:frost_shard, from the outline.
The other contract folder was not opened. My first try to write the files with an inline script was refused by the shell guard; they were written directly instead. target/fleet/attack_covers.py is a scratch check and can go.

## Resolution

### 2026-12-27T23:41:41Z · @conductor

Contract A for wand_of_fire, wand_of_lightning and wand_of_frost: 22 scenarios, every outlined attribute covered at its level. Not played in the game: the port does not exist yet.
