---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-2-scaffold
labels:
- key:contracts-carriers-a
- mod:icbm
- role:test-smith
- step:2
- ticket
- needs-split
---

# rustbm: Contracts of carriers, writer a

Write planning/mods/icbm.contract/<id>.json for each id covered, through the generator mods/icbm/gen_contracts_carriers.py. Spec: planning/mods/icbm.parts/{carriers}.md and .features.json (each attribute there gets a scenario). Brief: target/fleet/prompts/icbm-contracts.md. Ids: s_mine, condensed_explosives, shrapnel_explosives, incendiary_explosives, chemical_explosives, anvil_explosives, repulsive_explosives, attractive_explosives, fragmentation_explosives, contagious_explosives, sonic_explosives, breaching_explosives, rejuvenation_explosives, thermobaric_explosives, nuclear_explosives, emp_explosives, exothermic_explosives, endothermic_explosives, anti_gravitational_explosives, ender_explosives, hypersonic_explosives, antimatter_explosives, red_matter_explosives, condensed_grenade, shrapnel_grenade, incendiary_grenade, chemical_grenade, anvil_grenade, repulsive_grenade, attractive_grenade, condensed_minecart, shrapnel_minecart, incendiary_minecart, chemical_minecart, anvil_minecart, repulsive_minecart, attractive_minecart, fragmentation_minecart, contagious_minecart, sonic_minecart, breaching_minecart, rejuvenation_minecart, thermobaric_minecart, explosive, blast, grenade, explosive_minecart.

Size: ~200k tokens.
Covers: s_mine, condensed_explosives, shrapnel_explosives, incendiary_explosives, chemical_explosives, anvil_explosives, repulsive_explosives, attractive_explosives, fragmentation_explosives, contagious_explosives, sonic_explosives, breaching_explosives, rejuvenation_explosives, thermobaric_explosives, nuclear_explosives, emp_explosives, exothermic_explosives, endothermic_explosives, anti_gravitational_explosives, ender_explosives, hypersonic_explosives, antimatter_explosives, red_matter_explosives, condensed_grenade, shrapnel_grenade, incendiary_grenade, chemical_grenade, anvil_grenade, repulsive_grenade, attractive_grenade, condensed_minecart, shrapnel_minecart, incendiary_minecart, chemical_minecart, anvil_minecart, repulsive_minecart, attractive_minecart, fragmentation_minecart, contagious_minecart, sonic_minecart, breaching_minecart, rejuvenation_minecart, thermobaric_minecart, explosive, blast, grenade, explosive_minecart
Files: mods/icbm/gen_contracts_carriers.py

## Comments

### 2026-12-28T08:28:02Z · @test-smith

[test-smith] partial: 47 carrier contract files (23 explosive blocks incl. s_mine, 7 grenades, 13 minecarts, 4 entities) with 383 scenarios from mods/icbm/gen_contracts_carriers.py; 2 banned-region attributes and 22 payload attributes have no scenario (named below).
Files: mods/icbm/gen_contracts_carriers.py, planning/mods/icbm.contract/s_mine.json, planning/mods/icbm.contract/(47 files: *_explosives, *_grenade, *_minecart, explosive, blast, grenade, explosive_minecart)
Counts: 47 files; 383 scenarios; 318 outline attributes plus 46 per-kind lines (placed-from, lit-explosive blast) from the ticket text. Uncovered (named): (a) 22 block 'payload of X_missile...' attributes: the missile slice, not carriers; (b) 'all mods together: a banned region ends it at once' (blast) and 'a banned grenade region turns it into an item' (grenade entity): no step sets a region flag. Banned-region halves of the 7 grenade items and the L7 lines of blocks/carts are covered only by an unbanned placement or throw, so the ban itself is untested. Facts not in spec/steps: wrench item id (facing cycle 0-5 is uncovered); blast destruction per kind (blasts_*.md not read: scenarios check the centre block removal and entity lifecycle, not radius damage); grenade bounce/flight not asserted; cart 'breaking it while unprimed drops the item' has no break step; item stack clamp (max_stack 1 for carts) left to the contract field; entity NBT for the minecraft:item drop uses an nbt match. Level 5 for blocks stores the kind by placing the item then reading explosiveID; carts, grenades and blasts read haoMa before and after reload. Tool bug: scripts/qa/lint_scenarios.py crashes on any argument (it builds planning/mods/... paths from its own glob), so no linter pass. Shared folder planning/mods/icbm.contract/ also holds files I did not write (e.g. antidote.json); I did not open them. Did not run make fleet-inbox: the ticket prompt says not to.

### 2026-12-28T10:25:04Z · @test-smith

[test-smith] partial: Carrier contracts regenerated (47 files). Contract-check total 871 -> 730; lint 62 lines before and after, none in carrier files. Ban-region, missile-slice, recipe and minecart-sprite attributes left uncovered by design.
Files: mods/icbm/gen_contracts_carriers.py, planning/mods/icbm.contract/*_explosives.json (22), planning/mods/icbm.contract/s_mine.json, planning/mods/icbm.contract/*_grenade.json (7), planning/mods/icbm.contract/*_minecart.json (13), planning/mods/icbm.contract/explosive.json, planning/mods/icbm.contract/blast.json, planning/mods/icbm.contract/grenade.json, planning/mods/icbm.contract/explosive_minecart.json
TESTS: 0 added (contract scenarios only; no Rust). E2E: not run (game not started). COUNTS: contract-check 871 before, 730 after (carrier files account for the change); lint scenarios 62 lines before and after, none in carrier files. FIXES: short-fuse kinds (condensed fuse 1, breaching fuse 10; fuse below 40) check the blast result (block air, stone gone in a 3x3 box for condensed, 5x5 for breaching) instead of the TNT; every kind checks no rustbm:<kind>_explosives item within 5 (replaces 'no item'). incendiary and exothermic check the spot is not the explosive block; incendiary also requires fire within the 4x3x4 box after the blast. item use and persistence are no longer placeholders: the player is moved with tp (more than 2 blocks away; use-on turns the player to the target), placement from tp [1,1,5] (yaw 180) expects south, from tp [5,1,1] (yaw 90) expects east; persistence places from [5,1,1] (east), reloads the chunk, expects east. The look steps are removed. The plot floor is now 9x9 (fill ~ to ~8). WHOLE is defined at line 17 and its branch runs (attributes in outline 384 -> 1097). Level-7 'all mods together' scenarios removed (no ban region loadable). UNCOVERED: (1) ban-region and disabled-kind attributes ('all mods together') of the 22 kinds and s_mine, the 7 grenades, the 13 carts and the explosive/grenade/minecart entities: no region or kind can be set yet (43 'no test level' messages); (2) 'payload of <kind>_missile ...' (22 lines): needs the missile slice; (3) 'crafted as rcp-...' (20 lines): recipes are compared by contract-check but it still asks for a scenario, and no step crafts; (4) cart item description 'item <kind>_minecart meta N, base texture 135' (13 lines): sprite and max stack 1 are not readable by a step. RISKS: facing rule confirmed by the coordinator (Facing::placed). Not run in the game.

### 2026-12-28T10:25:04Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
