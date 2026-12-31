---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:blasts_basic-incendiary
- mod:icbm
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@icbm-blast-core']
---

# rustbm: Incendiary blast: fire and ice clearing

Incendiary kind: radius 14 (7 grenade) shell rays, chance cut at distance*0.55, fire on air over solid ground, clear the ice-like block, explosionfire sound, lava particle on fuse. Server only in the port (the Java has no check; kept as a no-op on clients, flagged). Done: level 3 scenarios pass for fire placement and clearing.

Size: ~40k tokens.
Covers: blast_incendiary
Read first: spec blasts_basic: incendiary blast
Java: ExHuo#doBaoZha, ExHuo#onYinZha, ExHuo#getRadius
Files: mods/icbm/src/blasts/incendiary.rs

## Comments

### 2026-12-28T09:24:56Z · @domain-builder

[domain-builder] partial: Incendiary blast written: radius 14 (7 for the grenade) shell rays, per reached cell a distance chance test, fire on air or snow over solid ground, ice cleared to air, then the explosionfire sound at centre + 0.5. Lava particle on fuse is not done (no fuse-lit hook in Blast).
Files: mods/icbm/src/blasts/incendiary.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml: 27 pass (1 new: fire only on air over solid ground). CLIPPY: -D warnings pass. make contract-check MOD=rustbm OWNER=domain-builder: matches. DEFERRED: lava particle at centre + 0.5 on fuse (onYinZha): Blast has no fuse-lit event and the Particles Act would need the glue to call it when the fuse is lit; not written. Server-only: no check in the blast; the glue runs it on the server (Java has none). LIMITS: (1) the rays are all cast before any block changes, so a ray does not see ice that an earlier ray cleared (Java changes blocks during the walk); (2) the chance distance uses the reached cell's centre, not the exact ray point, because Shell::reached gives block positions only. Sound name is rustbm:explosionfire (mod sound, not a vanilla 26.4.1 id). Constructor: new(grenade: bool). CORE-NEEDS: Shell could give exact ray points and a per-point visit during the walk (for the two limits above).

### 2026-12-28T09:24:58Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
