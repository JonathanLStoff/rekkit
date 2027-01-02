---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:missiles-flight
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-explosive-registry', '@icbm-contracts-missiles', '@icbm-contracts-missiles-2']
---

# rustbm: Missile flight, launch and impact (src/missile.rs)

Pure flight: pending launch, climb, ballistic gravity, cruise and hand-held straight motion, collision flags and explosion calls through DaoDan kind hooks. No engine types. Done: make contract-check clean for missile; its level 1, 3 and 4 scenarios pass.

Size: ~170k tokens.
Covers: missile, missile_flight, missile_launch, missile_protection
Read first: spec Missiles: launch and arc formulas, Missiles: ballistic flight, Missiles: cruise and hand-held flight, Missiles: impact, collision and protection
Java: EDaoDan#j_, EDaoDan#faShe, EDaoDan#explode, EDaoDan#g
Files: mods/icbm/src/missile.rs

## Comments

### 2026-12-28T10:01:08Z · @domain-builder-pro

[domain-builder-pro] partial: Pure missile flight written: pending pad wait and claim, launch (faShe), climb, ballistic arc, cruise and hand-held straight motion, protection drop, contact flags, saved state and rebuild. Engine glue and contract-check not run.
Files: mods/icbm/src/missile/mod.rs, mods/icbm/src/missile/flight.rs, mods/icbm/src/missile.rs (removed, now missile/mod.rs)
STATUS: partial. FILES: missile/mod.rs (types, Scene, Act, Saved, constructors, restore), missile/flight.rs (launch, tick, climb, arc, cruise, touch, helpers, 3 unit tests). TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml missile -> 3 passed; cargo clippy --manifest-path mods/icbm/Cargo.toml --all-targets -- -D warnings -> clean. DEFERRED: make contract-check for missile (needs the engine glue: movers.rs step, the Scene adapter and Act carrying, not in my files); the shortcut that a pending missile does not advance its tick (see follow-ups). CORE-NEEDS: none. Notes: cargo fmt is crate-wide and rewrote formatting in blasts/mod.rs (another worker's file, not edited by me); missile files formatted with rustfmt only. Launch uses the faShe numbers (160+3D, 2D) for every route; the cruise pending setup (150+1.8D, 2.4D) is kept until launch. Reload keeps position, target, arc numbers (span, tower, rebuilt jiaSu and offset), tick, climb, high, pad, route; velocity, noclip, explode flags, anti-ballistic lock and homing track are not kept (spec quirks). Saved while climbing it goes on the same way (test). Float math is f64, not the original's float.
