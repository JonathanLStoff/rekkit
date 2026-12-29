---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-flask
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-core', '@blood-magic-scaffold', '@blood-magic-contracts-9', '@blood-magic-contracts-10']
---

# blood_magic: Potion flask: effect maths, combine, ingredient recipes

AlchemyFlask keeps a list of potion helpers (potion id, tickDuration, concentration, durationFactor) in its NBT. Effect duration = tickDuration x 0.5^concentration x 2.6666667^durationFactor; amplifier = concentration; instant health and harm (vanilla 6 and 7) use duration 1. A combined flask takes the average duration and average concentration (CombinedPotionRegistry). Ingredient to potion mapping is initAlchemyPotionRecipes (AlchemicalWizardry:2571-2675). Flask + ingredient + power or lengthening catalyst (100 ticks) consumes the flask, ingredient and catalyst and sets concentration or duration factor by catalyst level. Blank slate + flask makes it throwable. Done: the duration and combine maths compile; L3 scenarios for each formula and the combination pass. Done: make contract-check MOD=blood_magic clean for the covered ids; their L3 scenarios pass. Hooks check the blood_magic: namespace first.

Size: ~150k tokens.
Covers: potion_flask, alchemy_potion_ingredients, potion_strength, combinational_catalyst
Read first: spec Alchemy potions (flask, agents, catalysts)
Java: AlchemyPotionHelper#getPotionEffect, CombinedPotionRegistry#getResultantPotion, AlchemicalPotionCreationHandler, AlchemyFlask, AlchemicalWizardry:2571-2675
Files: mods/blood_magic/src/alchemy/potion.rs, mods/blood_magic/hooks/src/glue/flask.rs

## Comments

### 2026-12-28T21:24:41Z · @domain-builder

[domain-builder] partial: Flask rules in mods/blood_magic/src/flask.rs: effect duration and amplifier, ingredient table, strengthen, lengthen, combine, make_throwable. Lint passes; not compiled or tested here (no tests added, by brief).
Files: mods/blood_magic/src/flask.rs, mods/blood_magic/src/lib.rs
STATUS: partial
FILES: mods/blood_magic/src/flask.rs (new), mods/blood_magic/src/lib.rs (one line: pub mod flask;)
TEST: bash scripts/qa/lint_hooks.sh blood_magic: exit 0. cargo test/clippy and make contract-check not run (brief limits the check to lint_hooks; no tests added).
PUBLIC API: FlaskEffect {effect, tick_duration, concentration, duration_factor} with duration(), amplifier(); Flask {effects, throwable} with add_ingredient(item), strengthen(effect, level), lengthen(effect, level), make_throwable(), combine(); free fns ingredient(item) -> Option<(&str, i32)> and combine_effects(a, b) -> Option<FlaskEffect>. All return Option<Flask> or Option<FlaskEffect>; no roll parameter (the Java read has no catalyst chance).
DEFERRED: ingredients with no confirmed 26.4.1 item id, left out of the table: slowness (Items field_151119_aD), mining fatigue (field_151137_ax), saturation 2 (field_151170_bI), deafness (field_151123_aH), drowning water bottle (field_151068_bn meta 0). Also the outline's 'L3 scenarios' and glue/flask.rs are out of scope (later ticket).
NO 26.4.1 COUNTERPART / UNVERIFIED: custom effects blood_magic:boost, flight, reciprocation, planar_binding, soul_fray (vanilla soul sand id guessed), soul_harden; blood_magic:flame_cloak (combined result); no mob_effect definitions exist in content/data, so these ids are not yet registered. blood_magic:base_item_16 is a placeholder for baseItems meta 16. Vanilla item ids other than ghast_tear, magma_cream, ender_pearl, fire_resistance, resistance, strength, diamond, glass_bottle are from memory, not checked against a 26.4.1 registry.
DIFFERENCES FROM THE JAVA: (1) getResultantPotion uses potE2.getdurationFactor() where it should use getTickDuration(); implemented as the spec says (both tick durations scaled by 2.6666667^durationFactor, averaged). (2) The Java stores the combined amplifier in durationFactor (the helper's 4th field) and tick = scaled duration; implemented as spec: concentration = average, duration_factor = 0, so duration() also applies 0.5^concentration. (3) Combined durations exclude concentration, as Java. (4) strengthen/lengthen return None when the flask lacks the effect (Java silently does nothing). (5) make_throwable returns None when already throwable (no refusal in the Java read). (6) Duration uses f64 with the 2.6666667 constant widened from f32, as Java's float literal.
CLIPPY (later): cargo clippy -D warnings fails in src/spell/impact/{earth_melee,fire_melee,ice_melee}.rs (unresolved super::centre, cells_round, melee_hits; private earth_self::smash). Those files are not mine; flask.rs and lib.rs add no errors of their own in the reported output, but the build is not clean.

### 2026-12-28T21:33:16Z · @subagent

[subagent] partial: Flask drink (on the last use tick), splash throw, wear and tooltip written in glue/flask.rs; not yet a game run.
Files: mods/blood_magic/hooks/src/glue/flask.rs, mods/blood_magic/src/flask.rs, mods/blood_magic/hooks/src/lib.rs, mods/blood_magic/hooks/src/glue/mod.rs
{"hooks": "ItemPart(blood_magic:potion_flask): use_duration -> 32 when drinkable; use_item -> splash potion summon when throwable; on_use_tick (remaining == 1, server) -> grants effects, damage +1; tooltip (Hooks::item_tooltip via lib.rs) -> swigs left, caution, effects.", "CHECK": "make check-mods MOD=blood_magic not run; bash scripts/qa/lint_hooks.sh blood_magic fails only in glue/acts.rs:418 (another lane), flask.rs compiles clean.", "result": "partial"}

### 2026-12-28T21:33:17Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
