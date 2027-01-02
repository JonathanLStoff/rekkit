---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-pedometer-tracker
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-scaffold-openblocks']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Pedometer tracker: per-player state, data and speeds

The per-player state under the key Pedometer (created on demand), the PedometerState start, reset and per-tick update, and PedometerData (total time in ticks, average, straight line and last check speeds, 0 at 0 ticks). The last-check values are kept as read (the update never moves lastCheckPos or lastCheckTime). Done: L3 scenarios for pedometer_tracker pass; no block or item, so no contract ticket.

Size: ~90k tokens.
Covers: pedometer_tracker
Read first: spec pedometer_tracker
Java: PedometerHandler#getProperty, PedometerHandler#updatePedometerData, PedometerState#update, PedometerState#init, PedometerState#reset, PedometerData#averageSpeed
Files: mods/openblocks/src/gadgets/pedometer_tracker.rs, mods/openblocks/hooks/src/gadgets/pedometer_tracker.rs

## Comments

### 2026-12-30T07:17:10Z · @domain-builder

[domain-builder] partial: The walk is counted on the client while a pedometer is in the hotbar; distances, speeds and times show in the game. Partial only because the token budget ended the run.
Files: mods/openblocks/src/gadgets/pedometer_tracker.rs, mods/openblocks/hooks/src/gadgets/pedometer_tracker.rs, mods/openblocks/hooks/src/lib.rs
lib.rs, my lines: pedometer::player_tick_pre in player_tick_pre; client_player_clone and client_player_logging_out call pedometer_tracker::player_replaced. TEST: unit tests pass; the contract's distance scenario fails as written (the walk of the scenario before still runs), with a reset first it passes (6 m). As in the original, two pedometers in the hotbar show speed 0 and 'last check' always equals the start. NOT CERTAIN: the start point uses the y of the feet, as the contract's `use` says; from memory the 1.7.10 client's posY was at the eyes, and no decompiled line here shows it. LEFT: nothing known.

### 2026-12-30T07:17:11Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T07:39:20Z · @conductor

Distance and data lines pass after the walk is reset first (gd1, gd2).
