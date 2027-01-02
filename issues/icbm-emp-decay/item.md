---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_waves-emp-decay
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-explosive-registry', '@icbm-blast-core']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: EMP and decay blasts

Pure logic: the EMP signal (missiles to items, player item rules, explosive block kill) and wave (cube of radius 50 with the per-tick budget, forcefield, IEMPBlock, tile energy zeroing, IDisableable 400 ticks, the no-op drain kept), and the decay sphere of radius 50 (block mapping, random chances, spread over ticks under the budget). Done: make contract-check MOD=rustbm OWNER=domain-builder clean for blast_emp and blast_decay; their level 3 scenarios pass.

Size: ~150k tokens.
Covers: blast_emp, blast_decay
Read first: spec blasts_waves: EMP blast, blasts_waves: decay blast
Java: ExDianCi#doBaoZha, ExDianCiSignal#doBaoZha, ExDianCiWave#doBaoZha, ExFuLan#doBaoZha
Files: mods/icbm/src/blasts/emp.rs, mods/icbm/src/blasts/decay.rs

## Comments

### 2026-12-28T09:57:38Z · @domain-builder

[domain-builder] done: EMP (signal and wave) and decay (with mutation) written; contract-check clean, clippy clean, 59 tests pass. The EMP signal and several wave effects have no Act to carry them yet.
Files: mods/icbm/src/blasts/emp.rs, mods/icbm/src/blasts/decay.rs
STATUS: partial
FILES: mods/icbm/src/blasts/emp.rs, mods/icbm/src/blasts/decay.rs
TEST: cargo test -q --manifest-path mods/icbm/Cargo.toml: pass (59); cargo clippy -q --all-targets -- -D warnings: clean; make contract-check MOD=rustbm OWNER=domain-builder: matches its contract for domain-builder.
DEFERRED: EMP signal: missiles turned back into items (dropMissileAsItem), player inventory EMP/electric items, lit explosive entities killed: no Act exists and Body carries no inventory or explosive class. Wave: forcefield weaken, IEMPBlock onEMP and IDisableable onDisable(400) have no Act; Cell has no force-field or EMP flag. Wave drains machines with Act::Drain on every non-air cell in the sphere; the glue must treat a non-machine as a no-op. Decay: the decay block id is a guess (rustbm:decay_land), not named in the planning files; the tall grass id is minecraft:short_grass (1.2.5 tallGrass).
CORE-NEEDS: none in rekkit_core. Shared blasts/mod.rs needs Acts (see follow_ups).
NOTES: wave and decay spread over calls under the cell and block budgets, cursor kept; sphere is tested on integers (same result as the sqrt test). Smoke quirk (round(centre X + y) against centre Y) kept. Forcefield drain stays a no-op (not emitted). Mutation::new(radius) calls contagious::mutate in one call and returns Done. Coordinator: Act::EmpBody added: lit explosives die; dropping missiles comes with the missile entity. Only blocks outside minecraft: are drained. The decay block is rustbm:radioactive_block (BlockRadioactive), content in icbm-block-json.

## Resolution

### 2026-12-28T09:57:38Z · @conductor

EMP (signal and wave) and decay (with mutation) written; contract-check clean, clippy clean, 59 tests pass. The EMP signal and several wave effects have no Act to carry them yet.
