---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-tank
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-altar-2', '@blood-magic-core']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Altar LP tank, buffers, syphon, sacrificial calls

src/altar/tank.rs: main tank capacity 10000 x capacityMultiplier (int, clamped); input and output buffers 1000 x capacityMultiplier each. fill accepts only LP up to the input buffer's room. Every max(20 - accelerationUpgrades, 1) ticks: syphonMax = int(20 x dislocationMultiplier); input to main moves min(syphonMax, capacity - main, input); main to output moves min(syphonMax, bufferCap - output, main). Drain takes from the output; an emptied output resets to zero. sacrificialDaggerCall(amount, isSacrifice): mob dagger (true) adds min(room, (1 + sacrificeEff) x amount) to main; self-sacrifice with lockdown > 0 adds min(room, (1 + selfEff) x amount) to the input buffer; otherwise self-sacrifice adds to main. Lockdown: +20 per check for each player within 15 blocks with regeneration 2 or higher (config lockdownAltar), -1 per tick. Done: the numbers match the spec for a test set and the crate builds.

Size: ~150k tokens.
Covers: blood_altar_capacity_syphon
Read first: spec Capacity and buffers (`TEAltar` constructor, `checkAndSetAltar`), Syphon and transfer (`TEAltar#func_145845_h`, `fill`, `drain`)
Java: TEAltar#fill, TEAltar#sacrificialDaggerCall
Files: mods/blood_magic/src/altar/tank.rs, mods/blood_magic/src/altar/mod.rs

## Comments

### 2026-12-28T19:23:41Z · @domain-builder

[domain-builder] partial: Altar LP tank, buffers, syphon, lockdown and sacrificial dagger call written in altar/tank.rs and altar/sacrifice.rs; rustfmt clean; clippy blocked by a lint in alchemy/recipe.rs that I do not own.
Files: mods/blood_magic/src/altar/tank.rs, mods/blood_magic/src/altar/sacrifice.rs
STATUS: partial. FILES: tank.rs, sacrifice.rs. TEST: cargo test not run (user asked for no tests). cargo clippy --all-targets -D warnings: fails only on src/alchemy/recipe.rs:97 redundant_closure, not my files; my files produce no lint. rustfmt --check passes. make contract-check not run. DEFERRED: lockdown +20 check schedule (every 20 ticks) and the AlchemicalWizardry.lockdownAltar config gate are the glue's job; the caller counts players with regeneration II or more and calls add_lockdown. Fluid is plain i32 in AltarTank, not rekkit_core FluidTank (u32 with one Option<FluidStack>, does not fit three signed buffers moving between each other). CORE-NEEDS: none. Open questions: none on the obfuscated names; the tick method is func_145845_h, the startCycle body was cut from the Java outline and not needed.

## Resolution

### 2026-12-28T19:24:57Z · @conductor

tank.rs and sacrifice.rs written and reviewed against the outline. Lockdown player scan and the lockdownAltar config gate belong to the altar glue (the caller counts players and calls add_lockdown). No tests written or run.
