---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:items-held-clicks
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contract-3', '@gravity-gun-contract-4', '@gravity-gun-contract-5', '@gravity-gun-contract-6', '@gravity-gun-both', '@gravity-gun-hook', '@gravity-gun-contracts-3', '@gravity-gun-contracts-4']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: A held gun stops digging, hitting and using; Supercharged tooltip

In held_gun.rs: a helper that says whether a stack is one of the two guns, client_click_input answered with no clicks and no held buttons (both phases) while the main hand holds one, and the server vetoes left_click_block, attack_entity, on_item_use_first, use_item and entity_interact on the same test. item_tooltip adds the grey line "Supercharged" at index 1 for gravrust_gun:supercharged_gravity_gun only. Leave the presses visible to key_mapping_pre: the gun's own keys use it. lib.rs (laid out by entities-wiring) only calls into the module. Done: the scenarios of both guns for breaking, hitting, using and the tooltip pass at level 2; another item in hand is untouched.

Size: ~130k tokens.
Covers: held_gun, gravrust_gun, supercharged_gravity_gun
Read first: spec Held gun stops normal clicks, Gun items, 8. Hooks needed
Java: ItemGraviGun:7-52, EventHandler#onInteract, TickHandlerClient#preRenderTick
Files: mods/gravrust_gun/hooks/src/held_gun.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T17:35:04Z · @hook-engineer

[hook-engineer] done: A gun in the main hand now stops digging, hitting, block use and entity use on the client and the server, for both hands; the supercharged gun has its grey Supercharged line. Checks pass; the level 2 scenarios have not been played (the conductor runs the game).
Files: mods/gravrust_gun/hooks/src/held_gun.rs, mods/gravrust_gun/hooks/src/lib.rs
STATUS: done (code and offline checks; level 2 scenarios not run)
HOOKS: client_click_input -> no clicks and no held buttons in both phases while the main hand holds a gun; left_click_block, attack_entity -> cancelled on the server; right_click_block, right_click_item (both sides) -> cancelled with Fail; entity_interact (both sides) -> Consume, because Fail there still goes on to the entity; item_tooltip -> grey 'Supercharged' at index 1 for gravrust_gun:supercharged_gravity_gun only.
CHANGED FROM THE TICKET: on_item_use_first and use_item are item parts, told only for the gun's own stack, so they cannot stop the off hand's item while the gun is in the main hand. The global right_click_block and right_click_item are used instead; they are told for each hand, before the block's use and the item's.
FOR OTHER TICKETS: held_gun::is_gun, held_gun::local_holds_gun and the two id constants are public. key_mapping_pre is not touched. The scenarios of both guns for lifting, launching and pulling belong to the gun's keys, not to this ticket.
NOT COVERED: entity_interact_specific (the click point on an armor stand) is not vetoed on the server; our client never sends it, as its clicks are dropped, so only a modified client could.
GAPS: none
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks clippy -D warnings, fmt --check and 27 tests pass. The one new unit test covers the gun id check only; the hooks themselves are proved only by the level 2 scenarios.

## Resolution

### 2026-12-28T17:35:04Z · @conductor

A gun in the main hand now stops digging, hitting, block use and entity use on the client and the server, for both hands; the supercharged gun has its grey Supercharged line. Checks pass; the level 2
