---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-data
- mod:thaumrust_3
- role:domain-builder
- step:3
- ticket
blocked_by: ['@thaumcraft-3-contract-5', '@thaumcraft-3-contract-6', '@thaumcraft-3-contract-7', '@thaumcraft-3-contract-8', '@thaumcraft-3-crate', '@thaumcraft-3-golem-10', '@thaumcraft-3-golem-9', '@tc3-gate-contracts-merged']
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: Golem numbers, accessories and saved state

Pure Rust with unit tests: golem kinds, cores and accessories; health, speed, range, armour, damage and carry limit from them; which accessories exclude each other; filter slots, marker colours, toggle and target switches; the whole state as a versioned payload. Done: unit tests cover each number in the spec sections. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done.

Size: ~110k tokens.
Covers: wood_golem, clay_golem, advanced_clay_golem, stone_golem, advanced_stone_golem, straw_golem, tallow_golem, iron_golem_guardian
Read first: spec Golem base entity, Iron golem guardian entity
Java: EntityGolemBase#addDecoration, EntityGolemBase#getRange, EntityGolemBase#aF, EntityGolemBase#getCarrySpace, EntityGolemWarrior#aW
Files: mods/thaumrust_3/src/golems/mod.rs, mods/thaumrust_3/src/golems/state.rs

## Comments

### 2026-12-28T03:22:11Z · @domain-builder

[domain-builder] done: golems/state.rs: golem kinds, cores, accessories, every number that follows from them, filter slots, marker colours, toggle and target switches, and the state as a versioned payload, with unit tests. No engine glue uses it yet.
Files: mods/thaumrust_3/src/golems/mod.rs, mods/thaumrust_3/src/golems/state.rs
STATUS: done
FILES: golems/mod.rs, golems/state.rs
TEST: cargo test pass (99 unit tests in the crate, 1 other), cargo clippy -D warnings pass, make contract-check OWNER=domain-builder pass. The covered contracts' scenarios were not played: they need the engine glue and AI of later tickets.
DEFERRED: nothing of this ticket. Potion and enchantment changes to melee damage, victim selection, teleporting and vis use are for the AI and glue tickets; their constants are in state.rs.
CORE-NEEDS: none
FOR THE GLUE: GolemState::encode/decode is JSON text under the original's keys (HomeX.., GolemType, Decoration, ItemCarried, Owner, Watched, toggle, colors, TallowType, Targets) plus Version = 1. ItemCarried and the Watched entries hold rekkit_core ItemStack fields (item_id, count, ..), not the engine's item NBT, so glue that must accept the scenarios' saved keys has to convert those two. A payload newer than version 1 is refused; missing or out-of-range values become a new golem's defaults. Setting a top hat raises max_health only, it does not heal (addDecoration). dart, regen and teleport constants are public.
JUDGEMENT: targets() gives hostiles only without the intelligence core, as the spec correction and the guardian entity's contract notes say. The Java getters (EntityGolemWarrior#canAttack*:59-73) read the saved bits without looking at the core; the two differ only for a guardian whose saved Targets were changed and whose core is not intelligence.
NOT READ IN THE JAVA: item search range (10 / 16, x1.2 rounded down), melee interval and the dart numbers are taken from the spec sections. The active slot counts per core are from the contracts' notes.

## Resolution

### 2026-12-28T03:22:11Z · @conductor

golems/state.rs: golem kinds, cores, accessories, every number that follows from them, filter slots, marker colours, toggle and target switches, and the state as a versioned payload, with unit tests.
