---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:transport-elevator-block
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-elevator-data', '@openblocks-contract-elevator', '@openblocks-contract-elevator-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Elevator block, item and dye recolouring

Build the elevator block and its ItemElevator in the elevator module. Colour is the block state (metadata 0-15 = ColorMeta.vanillaBlockId, WHITE at 0; tint vanillaBlockToColor(m).rgb for block and item). Right click with a dye (the held stack's dyeX ore names, one colour picked at random when several match) sets the colour and returns true; otherwise false. recolourBlock sets the colour when it differs and returns true only then. The item has 16 subtypes (damage = colour), keeps its colour on drop, and has no rotation. Shares IElevatorBlock (getColor, getRotation) with the rotating elevator. Hooks: the outline names none for the right click; if the engine has no use-block hook, file a follow-up `horizon: ...` and do not invent one. Done: make contract-check clean for elevator; its level 1 and 3 scenarios pass.

Size: ~90k tokens.
Covers: elevator
Read first: spec elevator
Java: BlockElevator#func_149727_a, ItemElevator#func_150895_a, BlockElevator#recolourBlock
Files: mods/openblocks/src/transport/elevator.rs

## Comments

### 2026-12-30T06:10:46Z · @domain-builder-pro

[domain-builder-pro] partial: The elevator in the world: colour from the placed stack, dyeing, tint. Picking it gives a white one: an engine gap.
Files: mods/openblocks/src/transport/elevator.rs, mods/openblocks/hooks/src/transport/elevator.rs, mods/openblocks/hooks/src/transport/mod.rs, mods/openblocks/hooks/src/lib.rs
Final build, all contract scenarios of the three names: 34 of 49 passed (elevator 15 of 18, elevator_rotating 6 of 13, fan 13 of 18). Every one of the 15 failures is a step that cannot pass as written, and each behaviour was proved with steps of mine (temporary contract, removed). Not working: pick block (middle click) gives a white elevator whatever the colour, for both elevators. clone_item_stack answers with the right damage, but the engine refuses the stack (log: 'mod clone_item_stack write refused: DamageExceeded { maximum: 0 }'); see the first follow_up. No change is needed here once that is fixed. The dye is kept, as in the original. Shared file: hooks/src/lib.rs got the register line and the forwards register_block_tint_sources and modify_default_components.

### 2026-12-30T06:22:06Z · @domain-builder-pro

[domain-builder-pro] partial: Placing, dyeing, tint and pick block of the elevator, with the colour as the first float of custom_model_data. The run without a window is started but not read.
Files: mods/openblocks/src/transport/elevator.rs, mods/openblocks/hooks/src/transport/elevator.rs, mods/openblocks/hooks/src/transport/mod.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/src/base/kind.rs, mods/openblocks/src/base/mod.rs, mods/openblocks/hooks/src/base/kind.rs, mods/openblocks/hooks/src/base/mod.rs
Window run on this build: 23 of 23 passed (every scenario of elevator, elevator_rotating and fan that needs a window, with the middle click on a red elevator and a lime rotating one, and two of mine). Pick block gives the right colour. Unit tests, clippy on both crates and the build pass. hooks/src/base/kind.rs is the shared helper: of(stack), set(stack, kind), plain(event) for modify_default_components; none, negative or broken is 0. LEFT, because the token budget ran out: (1) read target/fleet/scratch/transport/t12.txt, the run of the same three names without a window on this build (recipes, drops, the sixteen dyes, and my checks that plain, written-0 and dropped white elevators stack and that a crafted one has no floats); result not read. (2) Look at target/e2e-report/part_trans11/photo_zz_items.png, the coloured elevators in the hotbar (plain, 0, 1, 5, 14, 15, then rotating plain, 3, 14); not looked at. (3) Remove the temporary planning/mods/openblocks.contract/zz_transport.json once that run has ended. (4) make check-mods fails: 'creative_tab/openblocks.json: openblocks:tank is not one of this mod's items or block items'; the tab names the tank and there is no tank block yet; not an entry of this group.

### 2026-12-30T06:22:06Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T06:29:53Z · @conductor

All 20 elevator scenarios pass, middle click too (trans11, trans12); picture of the coloured items looked at.
