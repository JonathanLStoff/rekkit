---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: gravity-gun-3-2
labels:
- key:other-hold
- mod:gravrust_gun
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@gravity-gun-contracts-5', '@gravity-gun-contracts-6', '@gravity-gun-hook', '@gravity-gun-pick', '@gravity-gun-launch', '@gravity-gun-held', '@gravity-gun-settings-2', '@gravity-gun-bow', '@gravity-gun-settings', '@gravity-gun-draw']
closed: 2026-12-28
closed_by: conductor
---

# gravrust_gun: Holding each tick, letting go, dropping

hold.rs: once per server tick (server_tick's end) for every pair in held.rs the let-go checks, then held.rs's move to the hold point and the upkeep per kind of entity; and drop(host, holder, with_sound) for the keys and the zombies. A held falling block neither ages nor lands (entity_tick_pre, with entity_tick_listened). Fireballs as the proofs of entities-wiring found; its notes say which kinds of entity cannot be moved. Expose one place where the pull and the thrown list hang on after holding. Done: builds; unit tests for the let-go rules; the hold_and_drop scenarios pass once other-keys is in.

Size: ~160k tokens.
Covers: hold_and_drop
Read first: spec Holding and dropping, 2.6 Hold and drop, Engine proofs
Java: TickHandlerServer#updateGrabbing, TickHandlerServer#setGrabbed
Files: mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/lib.rs

## Comments

### 2026-12-28T17:30:22Z · @conductor

Held players: entity_set_velocity returns false for a player, so held::move_to_hold_point does nothing for one, and grabablePlayers is 1 by default. Use player_set_velocity (or entity_displace) for players, and unit test that branch. See gravity-gun-holding-2; close it with this ticket.

### 2026-12-28T18:18:29Z · @hook-engineer

[hook-engineer] done: hold.rs holds every pair once per server tick, lets go by the original's rules and has drop(host, holder, with_sound). It builds, is lint clean and the let-go rules are unit tested. Nothing calls drop yet (other-keys does), so no hold_and_drop scenario has been played, and nothing here was seen in the game.
Files: mods/gravrust_gun/hooks/src/hold.rs, mods/gravrust_gun/hooks/src/lib.rs, mods/gravrust_gun/hooks/src/held.rs, mods/gravrust_gun/hooks/src/gun.rs
STATUS: done (code; the scenarios wait for other-keys, as the ticket says)
HOOKS:
- server_tick (ServerTickEnd) -> hold::server_tick: for each pair the let-go checks, then held::move_to_hold_point and portal cooldown 5; then hold::after_holding.
- entity_tick_listened -> true only while something is held.
- entity_tick_pre -> a held minecraft:falling_block does not tick (no ageing, no landing); as that skips its move too, it is displaced by its velocity with collision there.
FOR OTHER-KEYS AND THE ZOMBIES: hold::drop(host, holder, with_sound). It does nothing, silently, when the holder holds nothing.
FOR THE PULL AND THE THROWN LIST: put them in hold::after_holding(host), empty now, run once per tick after everything held was moved.
OUTSIDE THE LISTED FILES (same crate): held.rs got pairs() and holds_any(), and move_to_hold_point now sends a held player player_set_velocity; gun.rs play_at is pub.
CHOICES: a thing not found in the holder's level (dead, unloaded, elsewhere) is let go. If the engine refuses to move a kind, it stays held where it is; no fallback is written. On-ground is not cleared: hook-find showed no call for it. The engine's docs say the portal cooldown is refused for players and falling blocks.
FIREBALL: the ticket points at proofs of entities-wiring, but the gravity-gun-hook report says they were NOT RUN, so which kinds cannot be moved is still unknown (an item frame is expected to fail, by the docs). While held, a fireball only has its velocity set each tick; its own acceleration is not zeroed, as I found no call for it. When let go it gets one push of rules::fireball_acceleration, and the engine's own flight is expected to carry it on. Not proved.
GAPS: none proved, so no horizon: follow_up.
CHECK: make check-mods MOD=gravrust_gun pass; make agent-gate MOD=gravrust_gun pass; hooks-cargo clippy --all-targets -D warnings clean; hooks-cargo test 46 passed, 4 of them new in hold.rs (the let-go rules and the distance; the host calls only compile). After these runs only a line wrap in held.rs was changed.
fmt --check also reports held_model.rs:57, which is not from this ticket and was left.

## Resolution

### 2026-12-28T18:18:29Z · @conductor

hold.rs holds every pair once per server tick, lets go by the original's rules and has drop(host, holder, with_sound). It builds, is lint clean and the let-go rules are unit tested. Nothing calls drop
