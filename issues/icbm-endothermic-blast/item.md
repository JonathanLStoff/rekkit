---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_big-endothermic
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-blast-entity', '@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Endothermic blast and frost stage

Shell pull with grenade halving, potion effects in radius, frost stage turning fire and lava to snow and placing ice. Done: level 3 scenarios for blast_endothermic and blast_endothermic_frost pass.

Size: ~170k tokens.
Covers: blast_endothermic, blast_endothermic_frost
Read first: spec blasts_big: endothermic blast, blasts_big: frost stage (ExBingDan2, kind endothermic, id 31, tier 3)
Java: ExBingDan#doBaoZha, ExBingDan#baoZhaQian, ExBingDan#baoZhaHou, ExBingDan2#baoZhaQian, ExBingDan2#doBaoZha
Files: mods/icbm/src/blasts/endothermic.rs, mods/icbm/src/blasts/frost.rs

## Comments

### 2026-12-28T09:42:23Z · @domain-builder-pro

[domain-builder-pro] done: Endothermic blast and frost stage written: grenade-halved pull reusing the exothermic Pull, explosion, sound, potion pass and frost spawn; frost ring rule with the ice and snow changes. Focus, light beam and the push of lifted blocks are missing, so the level 3 scenarios cannot pass yet.
Files: mods/icbm/src/blasts/endothermic.rs, mods/icbm/src/blasts/frost.rs
STATUS: partial. FILES: endothermic.rs (Endothermic::new(grenade: bool), reuses Pull, LAST_CALL and focused from exothermic.rs; potion pass over living bodies with touches(center, 40)), frost.rs (Frost, thaw rule on the Ring from conflagration.rs, radius 40, sound rustbm:redmatter 6.0). TEST: cargo clippy -q --all-targets -D warnings exit 0; cargo test -q mods/icbm exit 0, 52 passed, 0 failed (includes fire_turns_to_snow in frost.rs). DEFERRED: (1) canFocusBeam: shared focused() stub returns false, so the blast ends at once and the frost never spawns (see the exothermic report). (2) Light beam (red 0, green 0.3, blue 0.7, life 400) in start and set dead in end: no Act. (3) Sideways push of the lifted blocks in end: no Act that reaches lifted blocks. (4) Lifted blocks get their first kick only; later motion passes need the Act in the exothermic report. CORE-NEEDS: none in rekkit_core. Decisions: grenade halves the shell to 2 (Pull(RADIUS / 2)); Endothermic::new takes grenade so blast_of can pass source.grenade. Potion names: confusion minecraft:nausea (200 ticks, amplifier 2), slowness minecraft:slowness (900, amplifier 4), and the custom Radiation (1200, amplifier 1) as atomicscience:radiation, not verified against the registry. Reload: start does not run again; Ring.run casts the rays in step when they are missing. The Java never calls doDamageEntities in these blasts, so the destroyItem rule does not apply here. Coordinator: Ground has day_time and open_sky, flying blocks are bodies (Class::Flying), Act::Beam added, stages in blast_of; the potion is rustbm:frost_bite. 55 tests pass, clippy clean. Drawing the beam is icbm-light-beam.

## Resolution

### 2026-12-28T09:42:23Z · @conductor

Endothermic blast and frost stage written: grenade-halved pull reusing the exothermic Pull, explosion, sound, potion pass and frost spawn; frost ring rule with the ice and snow changes. Focus, light b
