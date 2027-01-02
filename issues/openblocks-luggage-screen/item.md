---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:luggage-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luggage-item', '@openblocks-luggage-item-2', '@openblocks-luggage-item-3', '@openblocks-luggage-mob']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: luggage screen: container, GUI, slot layout

The container: the mob's inventory as 9 columns at (8, 18); the player's inventory at y 85 (27 slots) or y 139 (54 slots); valid while the mob is alive and the player is within 8 blocks. The screen: 176 wide, 167 high for 27 slots or 221 for 54; the title is the custom name or the lang key openblocks.gui.luggage. The server decides each slot change. Done: make contract-check clean for luggage_screen; its L3 scenarios pass with the GUI slot positions of the contract.

Size: ~100k tokens.
Covers: luggage_screen
Read first: spec screen (GuiLuggage, ContainerLuggage), luggage_mob: inventory
Java: GuiLuggage:8-21, ContainerLuggage:8-18, OpenBlocksGuiHandler:20-25
Files: mods/openblocks/src/luggage/screen.rs, mods/openblocks/src/luggage/container.rs

## Comments

### 2026-12-30T16:58:01Z · @domain-builder

[domain-builder] done: Both screens: 176x167 with 27 slots, 176x221 with 54.
Files: mods/openblocks/hooks/src/luggage/screen.rs, mods/openblocks/src/luggage/screen.rs, mods/openblocks/src/luggage/container.rs
Unit tests: cargo test luggage 22 passed (domain), hooks 4 passed; clippy has nothing for these files; check-mods OK. Runs lug9-lug13 are on one build (no failures except the middle click, fixed after it); lug14 is on the last build. Passed: both sizes with their slot positions (lug12), opens on a click and closes at 9 blocks but not at 7 (copies, lug11). Pictures of both looked at (lug3, lug5): own background, title in the middle, custom name shown.

### 2026-12-30T17:27:10Z · @domain-builder

[domain-builder] partial: The screen still stays open after its luggage is gone: cause and plan found, no code changed (token budget reached).
LEFT: (1) close the screen in the same tick when its luggage is gone; (2) take OPEN entries out when a player closes the screen or leaves; (3) build once and replay with --drawn: 'the screen closes when its luggage is gone', 'a plain click on the luggage opens its screen', 'lightning while its screen is open loses nothing', 'a sneak click with a full inventory leaves', 'the screen stays open 7 blocks'. Nothing was built or played for this message.

READ IN THE ENGINE'S SOURCE: LoopContext, which blockless_menu_still_valid gets, has no entity access, so the check cannot be made there. entity_is_valid is false for a stale handle and for a mob marked removed, but looks only at `removed`, so a mob that is still dying after /kill should count as valid; the scenario looks 10 ticks after the kill. host.close_menu(uuid) sends ContainerClose and calls guest_close_all. menu_closed is told when the player closes, another menu opens or the player leaves.

PLAN (untried): in lib.rs level_tick_post (server side, already forwards to others) call a screen::level_tick(host, event.level) that goes through the OPEN entries of that level; gone = !entity_is_valid || living.alive == Some(false); then remove the entry and close_menu. Keep the level in the entry, because handles are looked up in the level in place. Keep the window id in the entry too and let menu_closed remove only the same window: open() inserts the new entry before CloseFirst closes the old menu.

NOT YET READ: whether guest_close_all (horizon-client/src/game) gives the stack on the cursor back to the player; the fields of MenuClosedEvent.

### 2026-12-30T19:00:31Z · @domain-builder

[domain-builder] done: The luggage screen closes when its luggage dies, is removed or leaves the level; what the cursor held goes back to the player.
Files: mods/openblocks/hooks/src/luggage/screen.rs, mods/openblocks/hooks/src/lib.rs
Played in the game (build native-050b304-e1efd3a78c75, drawn): run lgA: 'the screen closes when its luggage is gone, and the apple in the hand is not lost' (failed before this change), 'a plain click on the luggage opens its screen', 'the screen stays open 7 blocks from the luggage and closes at 9', 'the contents go along into another dimension', 'lightning while its screen is open loses nothing': pass. In lgA 'a luggage given, placed, picked up and placed again never doubles' and 'a sneak click with a full inventory leaves the luggage ...' failed, on a loaded computer; both pass in run lgB, played by themselves, same build. The likely cause in lgA is a click held long that counts twice (picked up, then placed again); that was not proven, only that the same build passes. ContainerLuggage.func_75145_c asks the distance and that the owner is not dead: the distance stays in blockless_menu_still_valid, the life is asked each tick of the level (lib.rs forwards level_tick_post and, new, menu_closed). The entry goes when its own window closes, so also when the player leaves. Only the death by /kill was played; a luggage another player picks up, and a player who leaves with the screen open, were not (one player in the harness).

## Resolution

### 2026-12-30T16:58:01Z · @conductor

Both screens: 176x167 with 27 slots, 176x221 with 54.

### 2026-12-30T19:00:31Z · @conductor

The luggage screen closes when its luggage dies, is removed or leaves the level; what the cursor held goes back to the player.

## Reopen Notes — 2026-12-30

_Add rationale for reopening here._
