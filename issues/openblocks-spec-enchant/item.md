---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: open-blocks
labels:
- mod
- mod:openblocks
- path:planning/mods/openblocks
- step:1
- role:spec-writer
closed: 2026-12-29
closed_by: conductor
---

# openblocks: spec part enchant

Part mode, part `enchant`: the Java in target/fleet/parts/openblocks/enchant.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:54:02Z · @spec-writer

[spec-writer] partial: Part enchant outlined: explosive, last stand and flim flam enchantments, luck and its two commands, the 17 pranks with their registry and blacklist. Only the tickets are left (tickets not written).
Files: planning/mods/openblocks.parts/enchant.md, planning/mods/openblocks.parts/enchant.features.json
STATUS: partial (tickets not written). SPEC: planning/mods/openblocks.parts/enchant.md (includes ## For base). REGISTRY: 0 blocks, 0 items, 3 enchantments, 4 flim flam recipes (in Config.java, not a registry), 0 GUIs. TICKETS: 0 tickets, not written. KEYS depended on in other parts: gadgets-lore (LoreGenerator.generateLore and generateName, used by epic-lore and living-rename). HOOKS: engine hooks named in the Hooks section; gaps creeper powered-flag setter and sheep fleece-colour setter. CORE: none needed (enchantments and pranks are group-internal; a luck store uses player_persistent_data). OPEN: 3. fleet-tickets CHECK=1 shows only coverage notes for features of this part and other parts (tickets not yet written). Open questions: (1) TorchBowRecipe.java is in the enchant part list but is a bow torch recipe, not an enchantment; no group owns it. (2) Feature ids for the 17 pranks are new (openblocks.features.json had only flim_flam_registry, flim_flam_command, luck_command and the three enchantment ids). (3) The /luck overflow clamp and the server-wide cap on snowballs and creepers are decisions for the conductor.

### 2026-12-29T23:00:45Z · @spec-writer

[spec-writer] done: Enchant part: outline brought in line with the conductor's answers, features corrected, and 15 tickets written (1660k). The fleet-tickets check has no problem in an enchant line; its 24 problems are coverage gaps for other groups' features.
Files: planning/mods/openblocks.parts/enchant.md, planning/mods/openblocks.parts/enchant.features.json, planning/mods/openblocks.tickets/enchant.json
STATUS: done. SPEC: planning/mods/openblocks.parts/enchant.md (## For base included). REGISTRY: 0 blocks, 0 items, 3 enchantments, 17 prank features, 2 commands, 4 flim flam book recipes (no GUI). TICKETS: 15 tickets, 1660k tokens; keys depended on in other parts: gadgets-lore (LoreGenerator.generateLore and generateName, used by enchant-prank-names), base-scaffold and base-content (enchant-enchantments-content). HOOKS: all named in the outline; checked with make hook-find: entity_merge_nbt (sheep colour, Color byte), summon (creepers with NBT), level_height (skyblock build top: lowest y + height). No engine gap now: the creeper and sheep gaps are closed by NBT (conductor's answer). The two hook reads still to find by the ticket agents: the lore write on a stack and the engine's read of enchantments possible at power 30 (both named in enchant-prank-items and enchant-prank-names with the rule to report a missing one as horizon). CORE: none needed. OPEN: 1 (see follow_ups).

Changes to the outline (conductor's answers): explosive jump has no key (the boost is applied by the side that runs the jump); last stand formula is fixed Rust, no formula setting; bane takes the first main slot that can NOT be enchanted, is not enchanted, is not a filled bucket, saddle or potion, and is not damaged; creepers and sheep set by NBT (no gaps), sheep colour mod 16; skyblock cap is build top - 6 (build top from level_height), a player above it goes to build top - 5, skipped in the Nether and the End; /luck clamps to i32; no server-wide cap on snowballs or creepers; luck starts at 0 after death; the emerald tag is c:gems/emerald; TorchBowRecipe not ported.

Ticket shape: contracts enchant-enchantments-contract-a and -b cover the three enchantments (names explosive, last_stand, flim_flam). Code tickets: enchant-luck-rolls, enchant-last-stand-cost, enchant-explosive, enchant-last-stand-hook, enchant-registry, enchant-luck-store, enchant-commands, and five prank tickets of 4, 3, 3, 4, 3 pranks (enchant-prank-items, -names, -mobs, -places, -sounds; 17 in all). Roles: test-smith, content-author, domain-builder, domain-builder-pro, hook-engineer. No ticket lists a src/enchant/mod.rs, a pranks/mod.rs or the hooks counterparts (per the conductor).

## Resolution

### 2026-12-29T23:00:45Z · @conductor

Enchant part: outline brought in line with the conductor's answers, features corrected, and 15 tickets written (1660k). The fleet-tickets check has no problem in an enchant line; its 24 problems are c
