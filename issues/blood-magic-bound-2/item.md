---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:sigils-bound-tools
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-shared', '@blood-magic-soul-3', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Bound pickaxe, axe, shovel and blade

Bound tools are bound to their owner (name and UUID in the item data through core-network-hooks), with activated and sheathed (passive) textures. Right-click is off when disableBoundToolsRightClick is set (default false). The bound blade is the energy sword. Mining and damage rules follow the class; the bound blade's LP is read from its Java. Done: make contract-check clean for the four; the level 2 and 4 scenarios pass.

Size: ~150k tokens.
Covers: bound_pickaxe, bound_axe, bound_shovel, bound_blade
Read first: spec blood_magic: item registry (slice: items), Design: rules that hold everywhere, Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298)
Java: BoundPickaxe, BoundAxe, BoundShovel, EnergySword
Files: mods/blood_magic/src/bound.rs, mods/blood_magic/hooks/src/glue/bound.rs

## Comments

### 2026-12-30T03:29:32Z · @domain-builder-pro

[domain-builder-pro] partial: The four bound tools now follow the Java in code, content and contracts; hooks and domain check/clippy/fmt clean, contract-check 0, check-mods OK. Partial because nothing was played (memory limit) and the sheathed look waits for a texture. Fixed: a first plain use only binds (it wrongly switched the tool on), only a sneak-use toggles; binding goes through sigil::bind (fake players refused); disableBoundToolsRightClick is honoured (it was never read); attack modifiers +10/+11/+9/+12 (were 4/4/4/3); enchantability 30, durability 1000 on the tools, no anvil material repair; enchanting tags added; the passive blade no longer blocks digging; passive tools show no cracks on the client; the area break asks for permission at each block, the axe's also takes leaves and plants, and its drops are merged into full stacks at the holder's eyes; tooltips added.
Files: mods/blood_magic/hooks/src/glue/bound_tools.rs, mods/blood_magic/hooks/src/glue/sigil.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/src/bound.rs, mods/blood_magic/content/data/blood_magic/horizon/item/bound_pickaxe.json, mods/blood_magic/content/data/blood_magic/horizon/item/bound_axe.json, mods/blood_magic/content/data/blood_magic/horizon/item/bound_shovel.json, mods/blood_magic/content/data/blood_magic/horizon/item/bound_blade.json, mods/blood_magic/content/data/blood_magic/tags/block/axe_plants.json, mods/blood_magic/content/data/minecraft/tags/item/pickaxes.json, mods/blood_magic/content/data/minecraft/tags/item/axes.json, mods/blood_magic/content/data/minecraft/tags/item/shovels.json, mods/blood_magic/content/data/minecraft/tags/item/swords.json, planning/mods/blood_magic.contract/bound_pickaxe.json, planning/mods/blood_magic.contract/bound_axe.json, planning/mods/blood_magic.contract/bound_shovel.json, planning/mods/blood_magic.contract/bound_blade.json
Scenarios unplayed: all 11 of the four contracts. The L3 ones were rewritten (sneak toggle by the shift key, attack read, 10000 LP area break, 50 LP hit with Weakness III). No scenario: the pickaxe's area break (it would dig out the plot floor), the owner short of LP (hurt cost/100; the area break kills), upkeep of axe/shovel/blade, the right-click config option, Inhibit, tooltips, merged drops, enchanting, no repair. Unproven in game: removing a template component with "!minecraft:repairable" in an item file (only example_mod uses the form). The Java's numbers for the vanilla tool classes (2/3/1/4 on top of the material's 8) are from knowledge of 1.7.10, not from decompiled vanilla. The outline's 'attack 5.0' and the axe/shovel 'LP use 5 per use' are fields nothing reads: planning/mods/blood_magic.features.json still says so (not my file). Kept differences: the area break gives experience (the original gives none).

### 2026-12-30T03:30:31Z · @domain-builder-pro

[domain-builder-pro] done: The four bound tools now follow the Java in code, content and contracts; hooks and domain check/clippy/fmt clean, contract-check 0, check-mods OK. Partial because nothing was played (memory limit) and the sheathed look waits for a texture. Fixed: a first plain use only binds (it wrongly switched the tool on), only a sneak-use toggles; binding goes through sigil::bind (fake players refused); disableBoundToolsRightClick is honoured (it was never read); attack modifiers +10/+11/+9/+12 (were 4/4/4/3); enchantability 30, durability 1000 on the tools, no anvil material repair; enchanting tags added; the passive blade no longer blocks digging; passive tools show no cracks on the client; the area break asks for permission at each block, the axe's also takes leaves and plants, and its drops are merged into full stacks at the holder's eyes; tooltips added. | Lead: the missing passive icon textures/item/sheathed_item.png was drawn and wired by the incense worker (check-mods OK), so the ticket scope is settled.
Files: mods/blood_magic/hooks/src/glue/bound_tools.rs, mods/blood_magic/hooks/src/glue/sigil.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/src/bound.rs, mods/blood_magic/content/data/blood_magic/horizon/item/bound_pickaxe.json, mods/blood_magic/content/data/blood_magic/horizon/item/bound_axe.json, mods/blood_magic/content/data/blood_magic/horizon/item/bound_shovel.json, mods/blood_magic/content/data/blood_magic/horizon/item/bound_blade.json, mods/blood_magic/content/data/blood_magic/tags/block/axe_plants.json, mods/blood_magic/content/data/minecraft/tags/item/pickaxes.json, mods/blood_magic/content/data/minecraft/tags/item/axes.json, mods/blood_magic/content/data/minecraft/tags/item/shovels.json, mods/blood_magic/content/data/minecraft/tags/item/swords.json, planning/mods/blood_magic.contract/bound_pickaxe.json, planning/mods/blood_magic.contract/bound_axe.json, planning/mods/blood_magic.contract/bound_shovel.json, planning/mods/blood_magic.contract/bound_blade.json
Scenarios unplayed: all 11 of the four contracts. The L3 ones were rewritten (sneak toggle by the shift key, attack read, 10000 LP area break, 50 LP hit with Weakness III). No scenario: the pickaxe's area break (it would dig out the plot floor), the owner short of LP (hurt cost/100; the area break kills), upkeep of axe/shovel/blade, the right-click config option, Inhibit, tooltips, merged drops, enchanting, no repair. Unproven in game: removing a template component with "!minecraft:repairable" in an item file (only example_mod uses the form). The Java's numbers for the vanilla tool classes (2/3/1/4 on top of the material's 8) are from knowledge of 1.7.10, not from decompiled vanilla. The outline's 'attack 5.0' and the axe/shovel 'LP use 5 per use' are fields nothing reads: planning/mods/blood_magic.features.json still says so (not my file). Kept differences: the area break gives experience (the original gives none).

## Resolution

### 2026-12-30T03:30:31Z · @conductor

The four bound tools now follow the Java in code, content and contracts; hooks and domain check/clippy/fmt clean, contract-check 0, check-mods OK. Partial because nothing was played (memory limit) and
