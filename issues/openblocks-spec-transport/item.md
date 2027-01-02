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

# openblocks: spec part transport

Part mode, part `transport`: the Java in target/fleet/parts/openblocks/transport.txt. The part is a group of planning/mods/openblocks.groups.md, not one kind of thing: write up its blocks, items, entities and screens together.

## Comments

### 2026-12-29T22:30:20Z · @spec-writer

[spec-writer] done: Transport part written: elevator, elevator_rotating, fan with teleport, rules, settings, recipes and hooks; 11 tickets (810k) with 6 contract tickets; check clean except the base-scaffold dependency owned by the base part.
Files: planning/mods/openblocks.parts/transport.md, planning/mods/openblocks.parts/transport.features.json, planning/mods/openblocks.tickets/transport.json
TICKETS: 11 tickets, 810k tokens (6 test-smith contract tickets at 40k, 5 build tickets). Keys depended on in other parts: base-scaffold (every build ticket is after it; no ticket has that key yet, so the check reports 4 lines for it).
REGISTRY: 3 blocks (elevator, elevator_rotating, fan), 0 separate items (ItemElevator is the block item of both elevators; fan uses the default item), 0 recipes for fan (none in Config), 3 recipes for the elevators, 0 GUIs, 0 entities.
HOOKS: player_jump, player_toggle_sneak, entity_teleport_to, entity_set_rotation, entity_on_block, chunk_loaded, level_entities_in, entity_push, level_best_neighbor_signal (power input, approximate), player_game_mode, set_placed_by, neighbor_changed, block_entity_tick, block_entity_submit, block_entity_view_distance, block_entity_render_bounding_box. No engine gap found.
CORE: none used; no concept shared with another queued mod in this part.
OPEN: 9
Open questions:
1. base-scaffold: the key the tickets are after; not yet in any part's tickets (base part).
2. Content files (models, textures openblocks:elevator, openblocks:elevator_rot, textures/models/fan.png, lang and sound openblocks:elevator.activate): no ticket covers them; the conductor names the asset role.
3. Fan push velocity guard: the port needs a cap; its value is a spec decision not in the Java.
4. Sound openblocks:elevator.activate: the sound call's hook not looked up (hook-find for sound play not run).
5. openmods PlayerMovementEvent.Type (JUMP, SNEAK) is not in this decompile: exactly when each fires is not checked.
6. ColorMeta (OpenModsLib, 16 colours and RGB) and ColorUtils are not in this decompile: colour names and values not checked.
7. Stained glass (field_150325_L) and ender pearl (field_151079_bi) mapped to white stained glass and minecraft:ender_pearl by name: not checked against the 1.7.10 metadata and the 26.4.1 ids.
8. Fan redstone power input: level_best_neighbor_signal is the nearest hook; equality with 1.7.10 getBlockPowerInput not checked.
9. The shapeless elevator_rotating recipe drops the colour (metadata 0): kept as the original; the spec decides whether that is a bug under the policy (it is not a crash or dupe).

### 2026-12-29T22:34:45Z · @spec-writer

[spec-writer] partial: Round 2 partly done: transport.md and transport.features.json corrected per the coordinator (wool, fan recipe, ColorMeta colours, key-press edge via movement_input and payload, per-side fan push with push_player, sound via level_play_sound, ## For base). Tickets file not yet regenerated: contract keys still old, content tickets missing.
Files: planning/mods/openblocks.parts/transport.md, planning/mods/openblocks.parts/transport.features.json, planning/mods/openblocks.tickets/transport.json (unchanged in round 2)
Round 2 (coordinator message) status. DONE: transport.md corrected (wool not stained glass; fan recipe Config.java:488 shaped f,i,s with iron bars, iron ingot, stone slab; ColorMeta colours and block-id mapping from OpenModsLib ColorUtils/ColorMeta; key press is the rising edge of the jump/sneak flag per PlayerMovementManager, read on the client via movement_input and sent as one payload via send_payload_to_server (add_payload receiver); the fan push is per side: server entity_push on non-player entities, client push_player on the local player; elevator sound via level_play_sound; a ## For base section). transport.features.json rewritten with the same corrections.
NOT DONE: planning/mods/openblocks.tickets/transport.json still has the round-1 keys (transport-<name>-contract and -contract_b; coordinator wants -contract-a and -contract-b). Missing: the three content tickets transport-<name>-content (content-author, step 3, after base-scaffold, base-content and both contracts; elevator, elevator-rotating, fan) and the code tickets' after lists must name -content and the new contract keys (code after its data ticket). The generator script was drafted but its run was refused by the budget hook, so nothing was regenerated. Then run make fleet-tickets MOD=openblocks CHECK=1 and filter for transport lines (only base-scaffold and base-content should be reported as missing for this part).
Round-1 ticket check: only base-scaffold missing for transport.
OPEN: 4 (base-content and base-scaffold not in tickets yet; the content file layout under mods/openblocks/content/ is assumed, not checked; the rider check hook entity_is_passenger is named but its use is unverified; the fan velocity cap value is a spec decision).

### 2026-12-29T22:37:36Z · @spec-writer

[spec-writer] done: Transport tickets rewritten: 4 contract tickets (elevators a/b, fan a/b), 3 content tickets, 7 code tickets; fan push capped at fanForce 0.05 a tick with no extra cap; make fleet-tickets CHECK=1 shows no transport line.
Files: planning/mods/openblocks.tickets/transport.json, planning/mods/openblocks.parts/transport.md, planning/mods/openblocks.parts/transport.features.json
BUILT ON: transport.json holds 14 tickets, 1120k tokens (contracts 160k, content 150k, code 810k). Code tickets: transport-elevator-block (dye recolouring), transport-elevator-search (pure Rust, unit tests; covers elevator_teleport, elevator_block_rules, elevator_rules), transport-elevator-teleport (movement_input, send_payload_to_server, add_payload, level_play_sound; covers elevator_event), transport-elevator-rotating, transport-fan-cone (pure Rust, covers fan_push), transport-fan-block (both sides' push), transport-fan-render. Keys depended on in other parts: base-scaffold, base-content (not yet written by the base part; the check does not flag them). Fan: transport.md Settings now says the push is at most 0.05 a tick, as in the original, with no further velocity cap; the open question is gone from the outline. Open for the conductor: (1) the right-click use-block hook for the dye is not named in the outline; the elevator block ticket says to file a horizon gap if the engine has none; (2) textures and sounds are in base's For base list, not in any ticket's files. Check run: make fleet-tickets MOD=openblocks CHECK=1 reports 102 problems, all in other parts (gadgets etc.), none in transport.

## Resolution

### 2026-12-29T22:30:21Z · @conductor

Transport part written: elevator, elevator_rotating, fan with teleport, rules, settings, recipes and hooks; 11 tickets (810k) with 6 contract tickets; check clean except the base-scaffold dependency o

### 2026-12-29T22:37:36Z · @conductor

Transport tickets rewritten: 4 contract tickets (elevators a/b, fan a/b), 3 content tickets, 7 code tickets; fan push capped at fanForce 0.05 a tick with no extra cap; make fleet-tickets CHECK=1 shows

## Reopen Notes — 2026-12-29

_Add rationale for reopening here._
