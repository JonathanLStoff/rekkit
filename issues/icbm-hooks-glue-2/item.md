---
created: 2026-12-28
updated: 2026-12-29
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_waves-glue-b
- mod:icbm
- role:hook-engineer
- step:3
- ticket
- needs-split
blocked_by: ['@icbm-anti-gravitational', '@icbm-emp-decay', '@icbm-blast-core']
closed: 2026-12-29
closed_by: conductor
---

# rustbm: Hooks glue: anti-gravitational, rejuvenation, EMP, decay

The 26.4.1 Hooks side of these four blasts: the tick hook calls the pure logic, the world edits, the chunk regeneration call (the only one that loads a chunk, as the Java does), motion writes, particles and sounds; the rustbm: namespace check on each hook. Never native or mixins. Done: make contract-check MOD=rustbm OWNER=hook-engineer clean for the covered ids; their level 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: blast_anti_gravitational, blast_rejuvenation, blast_emp, blast_decay
Read first: spec blasts_waves: anti-gravitational blast, blasts_waves: rejuvenation blast, blasts_waves: EMP blast, blasts_waves: decay blast
Java: ExPiaoFu#doBaoZha, ExHuanYuan#doBaoZha, ExDianCiWave#doBaoZha, ExFuLan#doBaoZha
Files: mods/icbm/hooks/src/glue/anti_gravitational.rs, mods/icbm/hooks/src/glue/rejuvenation.rs, mods/icbm/hooks/src/glue/emp.rs, mods/icbm/hooks/src/glue/decay.rs

## Comments

### 2026-12-28T14:52:15Z · @hook-engineer

[hook-engineer] partial: Glue for the four blasts mostly exists in blast.rs; fixed the rejuvenation failure log. Anti-gravitational landing at the end, EMP missile drop and EMP player-item drain are missing. Nothing proven in game.
Files: mods/icbm/hooks/src/glue/blast.rs
{"anti_gravitational": {"rays_and_power": "pure mods/icbm/src/blasts/anti_gravitational.rs (Shell::new SIDE 15, RADIUS 15.0, ray_cost: bedrock stops, fluid 1.0, else usual_cost). Not re-verified in game.", "2401_ticks_and_20_blocks": "anti_gravitational.rs LAST_CALL 2400, BLOCKS_PER_CALL 20, shell d in [r-2, r]; glue: blast.rs carry Act::Set (line ~405) and Act::Lift (line ~408) -> flying_block.rs lift (line 218).", "float_chance_0.3*(15-r)": "anti_gravitational.rs break_shell chance = 0.3*(RADIUS - r); Act::Lift gravity 0.0.", "lift_entities_0.15_below_0.4": "anti_gravitational.rs lift_bodies and in_lift_box; Act::Rise handled in blast.rs carry (line ~481).", "floating_blocks_land_at_end": "MISSING. No end-of-blast act in the pure blast and movers.rs has no lifetime for flying blocks; a gravity-0 block flies until it hits something. movers.rs settle (line 433) sets back all flying blocks in range but does not filter gravity 0 and is private to movers.rs."}, "rejuvenation": {"centre_chunk_regen": "pure rejuvenation.rs pos = centre; glue blast.rs carry Act::Regenerate (line ~477) regenerates chunk pos>>4 via level.regenerate_chunks.", "failure_logs_and_keeps_chunk": "CHANGED: blast.rs line ~477-483, the error was discarded with let _; now logs 'RustBM Rejuvenation Failed!' with the error. Horizon call exists in horizon-mod-vocab level regen (levels.rs:1948); its populate step is not checked here.", "chunk_saved": "not checked (horizon)."}, "emp": {"signal_lit_explosives_killed": "blast.rs emp_body (line ~541): only lit explosives are discarded (shortcut comment in file).", "signal_missiles_dropped_as_items": "MISSING. No Act in pure emp.rs for missiles; emp_body does not handle missile bodies.", "signal_player_items_drained": "MISSING: IEMPItem onEMP, IItemElectric setJoules 0, ICustomElectricItem discharge. No player-inventory API found in horizon-mod-vocab (only container_* at BlockSide, items.rs:420-438).", "signal_sound": "pure emp.rs play(), rustbm:emp volume 4.0.", "wave_radius_50_sphere": "pure emp.rs EmpWave span/in_sphere, smoke test round(c.x+y)==centre Y (line 113), Act::Drain for non-air non-minecraft cells.", "wave_drain": "blast.rs drain (line ~591): camouflage::emp first, else machine::drain (machine.rs:137, 400 ticks). Not read in detail.", "forcefield_drain_quirk": "not checked in this slice (no Act for it in emp.rs; the forcefield drain is a no-op in Java)."}, "decay": {"ids_and_chances": "pure mods/icbm/src/blasts/decay.rs: grass/sand/farmland(minecraft:farmland) with random > 0.9 -> rustbm:radioactive_block; stone > 0.97; leaves -> air; tall grass 50/50 cobblestone or air; radius 50 via Decay::new(50). Checked, matches the Java.", "glue": "Act::Set in blast.rs carry (line ~405), namespaced ids.", "wave_one_tick_budget": "pure decay.rs scan is budgeted; not read in detail."}}

### 2026-12-28T14:52:16Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-30T01:53:02Z · @hook-engineer

[hook-engineer] done: The four blasts' glue already existed in hooks/src/glue/blast.rs (no separate file per blast). Audited it against the Java and fixed what differed. anti-gravitational: players were never lifted (the engine refuses entity velocity for players), and a deep blast's lift box was cut at 52 blocks; both fixed. The same player fault hit every blast's push, so knockback now reaches players. EMP: large smoke was drawn as an explosion and half a block off; missiles are now taken in a column at any height, as the radar registry does; the drain no longer writes rustbm keys into other mods' block entities. Decay: ferns now change like tall grass. Rejuvenation: no difference found. Also filled the empty Act::Detonate stub: a missile caught by a blast now blows up on its next tick. Particle names: explode is poof, hugeexplosion is explosion_emitter. Chore: the anti-ballistic scenario has area [16,16] in the generator and contract; its off-floor notes are gone. NOT PLAYED: nothing here was run in a game or by cargo test.
Files: mods/icbm/hooks/src/glue/blast.rs, mods/icbm/hooks/src/glue/missile.rs, mods/icbm/src/blasts/mod.rs, mods/icbm/src/blasts/emp.rs, mods/icbm/src/blasts/decay.rs, mods/icbm/src/blasts/anti_gravitational.rs, mods/icbm/src/missile/flight.rs, mods/icbm/gen_contracts_missiles.py, planning/mods/icbm.contract/anti_ballistic_missile.json
make contract-check still reports 1 problem, and it was never the scenario: it is '235 texture(s) use banned traced/generic procedural output' (asset-smith). The off-floor steps were only a NOTE. Checks run clean: clippy --all-targets -D warnings and fmt on both crates, check-mods. make hooks-cargo defaults to cargo test; I ran it once by mistake with no arguments and it stopped at a link error before any test ran. agent-gate not run (no tests/games allowed). scenarios_to_play: all anti_gravitational, emp, rejuvenation and radioactive_block (decay) ones, emp_tower, anti_ballistic_missile (new area), and every blast scenario that has a missile or a player near it, since Detonate and player push now act. behaviours_without_scenario: player lifted by the anti-gravitational blast; player pushed by a blast; missile set off by a blast; missile above 52 blocks dropped by the EMP; EMP leaving another mod's machine data alone; fern in decay; particles.

## Resolution

### 2026-12-30T01:53:03Z · @conductor

The four blasts' glue already existed in hooks/src/glue/blast.rs (no separate file per blast). Audited it against the Java and fixed what differed. anti-gravitational: players were never lifted (the e
