---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:enchant-enchantments-contract-b
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: explosive / last_stand / flim_flam: contract (writer B)

Write one contract file per name from the Java: explosive, last_stand and flim_flam (the three enchantments). Each: the enchantment's id from its config key (211, 212, 213; the port has no numeric id), max level, table weight 2, minimum and maximum enchantability per level, the supported items (armour for explosive and last stand, every item for flim flam), creative-list presence (books, no recipe for explosive and last stand), and a scenario per attribute of planning/mods/openblocks.parts/enchant.features.json for these three enchantments. Done: the files exist and make contract-check passes for each name.

Size: ~90k tokens.
Covers: explosive_enchantment, last_stand_enchantment, flim_flam_enchantment
Read first: spec Explosive enchantment (EnchantmentExplosive, ExplosiveEnchantmentsHandler), Last Stand enchantment (EnchantmentLastStand, LastStandEnchantmentsHandler), Flim Flam enchantment (EnchantmentFlimFlam, FlimFlamEnchantmentsHandler)
Java: EnchantmentExplosive, EnchantmentLastStand, EnchantmentFlimFlam
Files: planning/mods/openblocks.contract_b/explosive.json, planning/mods/openblocks.contract_b/last_stand.json, planning/mods/openblocks.contract_b/flim_flam.json

## Resolution

### 2026-12-30T02:18:05Z · @conductor

Not written: the person decided on 2026-12-29 that one or two Opus agents do the rest; one Opus agent checks writer A's three files against the Java instead of a second copy.
