---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-2-2
labels:
- key:it-contract-accessories-a-a
- mod:thaumrust_3
- role:test-smith
- step:2
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem hats and bowtie: contract A

One contract file per item from the Java: sprite, max_stack, durability, use, armour and tool values where it has them, and for every outlined attribute (thaumrust_3.features.json) at least one scenario at its level that names it in covers. Numbers come from the spec sections and the Java, never from the port. Do not read the other contract folder. Done: the files follow make contract-check SCHEMA=1 and every attribute has a scenario. Test commands: use only these forms, all under `thaumrust_3`: `node add <x y z> <level> <base> [normal|pure|dark|unstable]`; `node clear <x y z>`; `node level <x y z>`; `node flux <x y z> <aspect> <amount>`; `node info <x y z>`; `node drain <x y z> <amount>`; `flux_event <x y z> <aspect> minor|moderate|major`; `aspect set|get <x y z> <aspect> [amount]`; `vis <player> <amount>`; `research <player> give|take|list <key|all>`. For anything else use vanilla commands; if none does it, do not invent one: write `COMMAND NEEDED: <what>` in your report's notes. Aspect names are the lower-case EnumTag constants. Recipe NBT is proven by unit tests, not in play.

Size: ~148k tokens.
Covers: golem_top_hat, golem_spectacles, golem_bowtie, golem_fez
Read first: spec Golem cores and accessories, Golem base entity
Files: planning/mods/thaumrust_3.contract/golem_top_hat.json, planning/mods/thaumrust_3.contract/golem_spectacles.json, planning/mods/thaumrust_3.contract/golem_bowtie.json, planning/mods/thaumrust_3.contract/golem_fez.json

## Comments

### 2026-12-28T00:48:29Z · @test-smith

[test-smith] done: Contract A for the Top Hat, Spectacles, Bowtie and Fez: 4 files, 10 scenarios, all 4 outlined attributes covered; not played, as the port has none of these items yet.
Files: planning/mods/thaumrust_3.contract/golem_top_hat.json, planning/mods/thaumrust_3.contract/golem_spectacles.json, planning/mods/thaumrust_3.contract/golem_bowtie.json, planning/mods/thaumrust_3.contract/golem_fez.json
STATUS: done
TESTS: 10 scenarios added (3 top hat, 2 spectacles, 2 bowtie, 3 fez); none played live, the items and golems are not in the port. cargo test passes (no Rust test added). contract-check's only finding for these four is 'in the contract, not in the port'; it still exits 1 on the whole mod for that and for other items.
E2E: dry-run pass; e2e-gen added nothing new.
UNTESTED: the worn look on the golem (golem_decoration.png, RenderGolemBase:49), no step reads it; the display name 'Accessory: <name>'; the exact x1.1 of the bowtie: the scenario accepts 1.05 to 1.35 times the ground covered, because a mob's speed also sets its forward input, so the ratio may be near 1.21 (from knowledge of vanilla movement, not read in the Java here); pairs with the Visor and Iron Plating (guardian only, for those items' contracts); spectacles on tasks other than a wood golem fetching items, and with the perception core.
No COMMAND NEEDED. thaumrust_3.contract_b was not opened. wood_golem.json and golem_animation_core_perception.json in contract A were read for setup conventions.

## Resolution

### 2026-12-28T00:48:29Z · @conductor

Contract A for the Top Hat, Spectacles, Bowtie and Fez: 4 files, 10 scenarios, all 4 outlined attributes covered; not played, as the port has none of these items yet.
