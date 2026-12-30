---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:sigils-base
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-soul-3', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Shared sigil base: ISigil shape, toggle, LP per use or interval, owner

Shared base for the 21 sigils: the activated and deactivated item states (toggle), the LP cost per use or per interval from the config LP table in the spec (LP is not EU, RF or MJ), the owner by the owner's UUID through core-network, and the LP drain as Act::Lp. Rules return acts; glue/sigil.rs holds the registration that every sigil family edits in order after this ticket. The spec gives only the shape and LP of each sigil, so each family reads its class with java-show for behaviour. Done: make contract-check clean for the base; the level 1 and 3 scenarios of the base pass.

Size: ~120k tokens.
Read first: spec Design: rules that hold everywhere, Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298), blood_magic: item registry (slice: items)
Java: ISigil, IHolding, ArmourUpgrade
Files: mods/blood_magic/src/sigil/mod.rs, mods/blood_magic/hooks/src/glue/sigil.rs

## Comments

### 2026-12-28T21:08:33Z · @hook-engineer

[hook-engineer] partial: Shared charge and hurt moved to glue/network.rs; green grove now bonemeals a block for 150 LP and grows its 7x5x7 box; holder not used because InventoryTickEvent carries no holder.
Files: mods/blood_magic/hooks/src/glue/network.rs, mods/blood_magic/hooks/src/glue/sigil.rs, mods/blood_magic/hooks/src/glue/spell_items.rs, mods/blood_magic/hooks/src/glue/orb.rs
lint_hooks blood_magic exit 0; check-mods and agent-gate not run. HOOKS: ItemPart::use_on (sigil, green grove) -> level.bone_meal -> charge owner; ItemPart::inventory_tick (sigil, toggle) -> level.block_random_tick 1 in 50 per block in 7x5x7 box round the owner. Shortcut: the 1-in-50 pick is by position and time, and no block is checked for IGrowable/IPlantable. Difference from the Java: effects, creative and hurt go to the owner, not the holding player. Only a game run can prove the bonemeal flash, growth rate and the charge on the owner's network.

### 2026-12-30T00:27:05Z · @domain-builder-pro

[domain-builder-pro] done: Sigil base verified against the Java and unified: one bind, one toggle (all 11), one charge; added the missing tooltips, the lit look, fake-player refusal and the air sigil's sound. Static checks pass; nothing was played in the game.
Files: mods/blood_magic/src/sigil/mod.rs, mods/blood_magic/hooks/src/glue/sigil.rs, mods/blood_magic/hooks/src/glue/sigils_two.rs, mods/blood_magic/hooks/src/glue/network.rs, mods/blood_magic/hooks/src/glue/bound_tools.rs, mods/blood_magic/hooks/src/glue/mod.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/art/gen_sigils_active.py, mods/blood_magic/asset-map.json, mods/blood_magic/content/assets/blood_magic/items/sigil_of_elemental_affinity.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_elemental_affinity_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_elemental_affinity_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_ender_severance.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_ender_severance_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_ender_severance_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_supression.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_supression_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_supression_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_the_phantom_bridge.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_the_phantom_bridge_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_the_phantom_bridge_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_magnetism.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_magnetism_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_magnetism_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_the_whirlwind.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_the_whirlwind_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_the_whirlwind_active.png, mods/blood_magic/content/assets/blood_magic/items/harvest_goddess_sigil.json, mods/blood_magic/content/assets/blood_magic/models/item/harvest_goddess_sigil_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/harvest_goddess_sigil_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_compression.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_compression_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_compression_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_haste.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_haste_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_haste_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_the_fast_miner.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_the_fast_miner_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_the_fast_miner_active.png, mods/blood_magic/content/assets/blood_magic/items/sigil_of_the_green_grove.json, mods/blood_magic/content/assets/blood_magic/models/item/sigil_of_the_green_grove_active.json, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_the_green_grove_active.png, mods/blood_magic/content/assets/blood_magic/textures/item/sigil_of_elemental_affinity.png
RIGHT ALREADY: bind to first user; no toggle or use while sneaking (the original toggles on a plain click, not on a sneak click); LP all or nothing; an unpaid cost takes cost/100 HP and the action goes on (syphonBatteries returns true even when unpaid), so a toggle stays on with a dry network; no nausea in this path; creative pays on switching on for some toggles and for the upkeep of bridge, magnetism and green grove. FIXED: haste, fast miner and green grove had a second toggle implementation, now all 11 go through sigils_two::Switch and blood_magic::sigil::Toggle; two bind copies are now sigil::bind; a fake player bound a sigil under an empty name, now refused; no sigil had a tooltip (description, Activated/Deactivated, Current Owner; fluid sigil mode and tank); a switched-on sigil looked the same, now custom_model_data flag 0 picks <id>_active; elemental affinity's resting texture was already lit, now dimmed; air sigil lacked the fizz sound. DIFFERENCE: a toggle's first effect now comes with the next inventory tick, not in the click. BYPASS: per-use sigils and the assassin use the base; sigil_holding.rs has its own bind_holder (it writes through set_hand, and lacks the fake-player refusal). Outside the sigils, weapons.rs, bound_tools.rs, spell_items.rs, orb.rs, ritual_items.rs, teleposer.rs and tool.rs repeat bind with network::bind and lack that refusal. TO PLAY (none played after this change): all scenarios of the 11 toggle contracts, first the haste, fast miner and green grove ones and the activated/deactivated photo; water_sigil, air_sigil. NO SCENARIO: tooltips, fake player, creative upkeep, dry network on a toggle, sneak click does nothing, the lit look of the toggles whose contract has no activated photo. CHECKS: domain and hooks clippy -D warnings, rustfmt, contract-check, check-mods. No tests run.

## Resolution

### 2026-12-30T00:27:06Z · @conductor

Sigil base verified against the Java and unified: one bind, one toggle (all 11), one charge; added the missing tooltips, the lit look, fake-player refusal and the air sigil's sound. Static checks pass
