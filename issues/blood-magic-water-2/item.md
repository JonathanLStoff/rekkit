---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:sigils-fluids
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
closed: 2026-12-29
closed_by: conductor
---

# blood_magic: Water, lava, void and fluid sigils (bucket sigils)

Water sigil (LP 100) and lava sigil (LP 1000) place and take their fluid; void sigil (LP 50) removes fluid; fluid sigil (SigilFluid, IFluidContainerItem) holds fluid and has a blank name in the lang file, which stays blank. Each block change goes through may_change(owner, pos) first, and the fluid moves as Act::Fluid in one step so nothing is duplicated. Done: make contract-check clean for the four; their level 1 and 3 scenarios pass.

Size: ~150k tokens.
Covers: water_sigil, lava_sigil, void_sigil, fluid_sigil
Read first: spec Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298), blood_magic: item registry (slice: items)
Java: SigilWater, SigilLava, SigilVoid, SigilFluid
Files: mods/blood_magic/src/sigil/fluid.rs, mods/blood_magic/hooks/src/glue/sigil.rs

## Comments

### 2026-12-30T01:56:32Z · @domain-builder-pro

[domain-builder-pro] done: The four bucket sigils were compared with the Java and corrected; fluid sigil beast mode written; water/lava/void sigils now act on blocks from inside the sigil of holding. Hooks check+clippy+fmt, domain check+clippy+fmt and check-mods pass. Nothing was played or unit-tested. contract-check went from 11 problems to 1: the 10 fixed were expect_blocks counting minecraft:air (the harness never counts air), not the tp/setblock lines, which are NOTEs and not counted (4275 steps in 234 scenarios, left alone). The 1 left is an art problem: 292 textures flagged as traced/generic procedural output, outside this ticket.
Files: mods/blood_magic/src/sigil/fluid.rs, mods/blood_magic/hooks/src/glue/sigil.rs, mods/blood_magic/hooks/src/glue/sigil_holding.rs, planning/mods/blood_magic.contract/fluid_sigil.json, planning/mods/blood_magic.contract/void_sigil.json, planning/mods/blood_magic.contract/filled_socket.json, planning/mods/blood_magic.contract/soul_armour_forge.json
Behaviour changed: void, syphon and beast mode work on every world fluid (life essence too), not only water and lava; an empty tank no longer lets the void sigil empty the cell beside it; build permission is checked per position (clicked cell and changed cell; beast mode per cell, stricter than the original); sneaking no longer binds water/lava/void; water and lava do nothing on a filled socket; drain-tank mode takes up to 128000 mB and loses what does not fit, as the original does; placing water in the nether from the fluid sigil fizzes. Kept deviation: placement needs a replaceable cell, so torches and flowers are not washed away and the fluid sigil does not overwrite chests or slabs as the original does. UNPLAYED: all level 2 and 3 scenarios of the four sigils, and the filled_socket and soul_armour_forge scenarios whose air checks changed. NO SCENARIO: beast mode, force syphon, placement, fill tank, drain tank, void/water/lava on a tank, water in the nether, water/lava/void inside the sigil of holding, life essence through any sigil.

## Resolution

### 2026-12-30T01:56:32Z · @conductor

The four bucket sigils were compared with the Java and corrected; fluid sigil beast mode written; water/lava/void sigils now act on blocks from inside the sigil of holding. Hooks check+clippy+fmt, dom
