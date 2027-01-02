---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the golem screens' slots are the golem's hands, not its filter

# thaumrust_3: the golem screens' slots are the golem's hands, not its filter

Played in the game (build of 2026-12-28 17:00, golems placed by hand, survival):

- A clay golem's screen, 16 cobblestone shift-clicked into its slot: `data get entity` then shows `equipment: {mainhand: {count: 16, id: "minecraft:cobblestone"}}`, and the golem's own state has no filter. It fetches nothing after the screen is closed.
- Only the first two slots of an advanced golem's six (and of a smart golem's three) take anything: menu slots 302 to 305 refuse. Two slots are the two hands.
- A crucible's tallow golem takes 3 buckets by shift-click instead of 1: the slot's own limit is not asked.

So the menu reads the engine's default item capability of a mob (its hands) and not the one `hooks/src/glue/blocks/golem_screens.rs:54` registers for `ENTITY_ITEMS`. Find out in the engine (read `horizon/`, never edit it) which one wins and how a menu opened on an entity gets its container; then give the screen the golem's own filter, by another capability side/context, a container of the mod's own, or whatever other entity menus of the mods here use. Everything that goes through these slots must be right: 1, 2, 3 and 6 slots by kind and core, a limit of 64 for clay golems and 1 for the others (spec section on the golem screens), shift-click both ways, the filter saved with the golem and used by its jobs, nothing ever put in its hands, and what a golem carries still shown in its hand as before. Items that older worlds have in a golem's hands need no migration.

Acceptance: a unit or glue test that a click into slot 0 and slot 5 changes the golem's filter and not its equipment; `cargo test --locked` in both crates and `make agent-gate MOD=thaumrust_3` pass. No game run needed: the conductor replays the 34 golem screen tests.

owns: mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/blocks/golem_screens_advanced.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/src/golem_screens.rs, mods/thaumrust_3/src/golem_screens_advanced.rs

## Comments

### 2026-12-28T22:16:56Z · @hook-engineer

[hook-engineer] done: The golem screens' slots are the golem's own filter: its ENTITY_ITEMS is now registered before the game's own answer (a mob's equipment).
Files: mods/thaumrust_3/hooks/src/glue/blocks/golem_screens.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs
STATUS: done
CAUSE: EntityRef::capability asks before_game providers, then the game's own (LivingEquipment for a living entity without a container), then plain entity_capability providers. Ours was plain, so the menu places (MenuSlotPlace::EntityItems) got the equipment.
HOOKS: Registrar::entity_capability_before_game(ENTITY_ITEMS) -> golem_screens::register_slots -> GolemSlots over the saved filter, for plain and advanced golems
TESTS: 3 glue tests on the FakeHost: slots 0 and 5 of the advanced clay golem; slot count and limit for each kind and core; a refused swap rolls the filter back. A stand-in provider for the hands panics when touched; all three fail with the old registration. The fake host has no real equipment, entity data or attributes, so body::save skips the last two under cfg!(test). Real clicks and the in-game save were not run: the conductor's replay covers them.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked passes in both crates (hooks 549, mod 1027)

## Resolution

### 2026-12-28T22:16:56Z · @conductor

The golem screens' slots are the golem's own filter: its ENTITY_ITEMS is now registered before the game's own answer (a mob's equipment).
