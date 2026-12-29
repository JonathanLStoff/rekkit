---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-base
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-scaffold', '@blood-magic-core', '@blood-magic-acts', '@blood-magic-soul-2', '@blood-magic-soul-3', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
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
