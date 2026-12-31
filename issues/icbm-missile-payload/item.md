---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: missile payload attributes (22)

payload lines name missile items owned by the missile slice; they need that slice's contract

## Comments

### 2026-12-28T10:01:09Z · @domain-builder-pro

[domain-builder-pro] partial: Pure payload written: Payload ids and items, impact explosions (kind 0 plain 5.0, kinds via blasts Source, specials plain 6.0), anti-ballistic lock and steer, cluster and nuclear cluster children, homing track and retarget, tracker aim. Engine half open.
Files: mods/icbm/src/missile/payload.rs
STATUS: partial (pure half). FILES: missile/payload.rs. TEST: no tests added here (the flight tests in missile/flight.rs cover the impact path); cargo clippy --manifest-path mods/icbm/Cargo.toml --all-targets -- -D warnings -> clean; cargo test -q --manifest-path mods/icbm/Cargo.toml missile -> 3 passed. DEFERRED: the engine half: carrying out Act::Boom (a Running blast for Boom::Blast, newExplosion for Boom::Plain), Act::Sound, Act::Claim (set the pad's eDaoDan only when empty), Act::Drop (ItDaoDan meta id / ItTeBieDaoDan meta id-100 with kick), Act::Spawn (a child missile in the mover list), the radar Track act, and the tracker's chat message and held-item check around aim_at. CORE-NEEDS: none. Notes: Scene.missile(id).ahead must be the target's guJi(4) (predicted spot four ticks ahead); the Java guJi method was not read, so the engine must compute it as the original does. Cluster and nuclear children are launched with the launch numbers and spawned after their sound act; the parent goes silently when its children are out (returns before any blast).
