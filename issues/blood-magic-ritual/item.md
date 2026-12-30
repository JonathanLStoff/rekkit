---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:ritual_core-framework
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-core', '@blood-magic-soul-2', '@blood-magic-acts', '@blood-magic-soul-3', '@blood-magic-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Ritual framework: trait, registry, layout check, performRitual, costs, tanks, saved state

Framework in src/ritual/mod.rs: trait Ritual {id, layout() -> &[Rune{offset, kind}], activation, refresh, period, crystal_level, tick(&mut World)}; registry keyed by the original's AW0nn id, each module's register fn (scaffold declares them, the registry calls them). Layout check every 100 ticks (a broken layout deactivates the stone); performRitual every tick while active, per-ritual cooldown. Crystal levels from the activation crystal. Activation and refresh LP from the registration table (config defaults in the spec). Refresh is syphoned through the core network: LP only, never EU. Reagent tanks as rekkit_core fluid tanks with hooks in ritual.rs. One saved state per master stone keyed by dimension and coords. Area scans budgeted per tick and resumed next tick; may_change(owner, pos) before any block changes. Done: builds; the layout check and the tick path are the only tick hooks; contract-check clean once the master and ritual stone tickets land.

Size: ~190k tokens.
Read first: spec Blood Magic rituals A: framework, registration table, AW001-AW018, Framework, Registration table (`AlchemicalWizardry#initRituals`, costs from `BloodMagicConfiguration#syncConfig`)
Java: AlchemicalWizardry#initRituals, BloodMagicConfiguration#syncConfig
Files: mods/blood_magic/src/ritual/mod.rs, mods/blood_magic/hooks/src/glue/ritual.rs

## Comments

### 2026-12-28T19:39:34Z · @domain-builder-pro

[domain-builder-pro] partial: Ritual framework in ritual/mod.rs: Ritual trait, Rune/RuneKind, layout check in facings 1-4, registry (empty, one Entry line per lane), activate with the original's order of failures, run_stone tick path, Ctx, Stone/Stones saved state. Clippy clean, rustfmt clean. No effects, no glue wiring.
Files: mods/blood_magic/src/ritual/mod.rs
STATUS: partial. FILES: mods/blood_magic/src/ritual/mod.rs only (hooks glue/ritual.rs left as the placeholder: the Registrar API was not in the brief; network.rs and world.rs not edited). TEST: cargo clippy --manifest-path mods/blood_magic/Cargo.toml (CARGO_TARGET_DIR on X:) pass, 0 warnings; rustfmt --check pass; no tests run or written (per instructions). DEFERRED: (1) the 18 AW001-AW018 effects and the rows 019-036 are not written: each lane adds its struct and one REGISTRY line; (2) glue wiring of run_stone each tick, the activate call and its messages, the 12 particle bursts, and the RitualActivatedEvent/RitualRunEvent answers are for the glue lane; (3) redstone: run_stone takes powered and pauses, but the onRitualBroken(REDSTONE) transition needs a Running flag that the exact saved key list does not have; (4) onRitualBroken and its reasons are not on the trait (no lane needs them yet); (5) ITileRitualStone matching is not representable (View::block gives Cell with no block-entity interface), so only the stock stone matches; (6) var1 and LocalRitualStorage (AW006, AW007) have no saved field; (7) reagents: rekkit_core has no reagent or fluid tank type for these named reagents, so Stone.reagents is a Vec of {id, amount} drained by Ctx::drain_reagent; (8) the Java field_ block names (AW004 to AW008 use none here) are not read. DESIGN CHOICES: layout_check tries facings 1,2,3,4 (confirmed from Rituals#getDirectionOfRitual, lines 129-137); a facing with a wrong rune is out, Valid wins if any facing fully matches, Unknown if no facing matches and some needed cell is unloaded, Broken only when every facing is definitely wrong; a broken check stops the stone, Unknown skips the rest of that tick. Stone.facing is set at activation and kept (as the original's direction). Rune state names are lowercase blank/water/fire/earth/air/dusk/dawn: assumed, no contract names the rune state. Payment: activate and Ctx take &mut SoulNetwork and use lp, syphon (existing methods), so the network file is untouched. Registry entries are {id, key, ritual} lines, not a bare &dyn slice, so the AW0nn key sits beside the id. Crystal: crystal_power(meta) gives 1, 2, u8::MAX; the caller passes 0 for no crystal, which tier-1 rituals refuse as crystal vibrates. The Java for the no-crystal case was not read (open question). The brief was cut at about 12,000 tokens in the middle of the config; the conductor should split large tickets. Cursor for scans is serde-skipped, so a reload restarts a scan. Two Java methods were read: Rituals#getDirectionOfRitual and Rituals#checkDirectionOfRitualValid.

## Resolution

### 2026-12-28T19:41:24Z · @conductor

Trait, registry, layout check, activation, tick and saved state written and reviewed. Stone state lives in the block entity only. The effects, the glue, the redstone-broken event and var1/local storage go with the ritual lanes. No tests written or run.
