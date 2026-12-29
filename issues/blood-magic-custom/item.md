---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:alchemy-effects
- mod:blood_magic
- role:domain-builder
- step:3
- ticket
blocked_by: ['@blood-magic-acts', '@blood-magic-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Custom potion effects: 17 potions and their event logic

The 17 custom potions. Ids come from the config defaults (Drowning 100, Flight 104, SoulFray 111; the rest are in BloodMagicConfiguration). The potion classes are empty beyond ctor and name, so the behaviour is in AlchemicalWizardryEventHooks: SoulFray clears curative items each tick and subtracts 0.25 x (1 + level) (line 156); Flight is checked at line 497 and applied by RitualEffectFlight for 600 ticks (with aether) or 20. Inhibit, Demon Cloak and Deaf are not read in the spec: read them. Effects are applied through Effect acts. The outline has no feature id for these potions: say so in follow_up. Done: L3 scenarios for SoulFray and Flight pass; the others are reported. Hooks check the blood_magic: namespace first.

Size: ~120k tokens.
Read first: spec Custom potion effects (common/potion), Gap fills (spec-writer, alchemy-gaps pass), Custom potion details (ids, colour, icon, bad flag)
Java: PotionSoulFray, AlchemicalWizardryEventHooks
Files: mods/blood_magic/src/alchemy/effects.rs, mods/blood_magic/hooks/src/glue/effects.rs

## Comments

### 2026-12-28T19:33:17Z · @domain-builder

[domain-builder] partial: effects.rs holds the 17 potion ids and pure rules returning Acts for drowning, flame cloak, ice cloak, heavy heart, fire fuse, boost jump, reciprocation, flame retaliation and the soul harden/fray regen cooldown; flight, feather fall, projectile protect, curative clear and the glue are not done.
Files: mods/blood_magic/src/alchemy/effects.rs
TEST: cargo clippy -q --manifest-path mods/blood_magic/Cargo.toml --all-targets -- -D warnings: pass. rustfmt --check: pass. No tests written (per instructions). contract-check not run. Glue file mods/blood_magic/hooks/src/glue/effects.rs left as placeholder. Removed the placeholder register() and its mod_api import: mod_api is not a dependency of this crate and nothing calls register. DEFERRED: Flight (needs an Act that sets the player's allow-flight ability; RitualEffectFlight not read), Feather Fall (needs fall distance, no Act), Projectile Protection (needs projectile motion, not on Body), SoulFray curative-item clear (no Act), drowning air clamp (no Act), Heavy Heart's jump zeroing done via Push(-vy) so it needs the glue to pass vy, Inhibit/Planar Binding/Deaf/Demon Cloak/Amphibian: no event logic found in the methods read, so no rule. Scan of ice cloak uses the shared Budget through cells_in and world.set. CORE-NEEDS: Body has no effects list; the rules take &[Active] from the glue.

## Resolution

### 2026-12-28T19:46:07Z · @conductor

Rules of all effects with event logic written; Body and Act extended (motion, fall, air, effects, flight). Inhibit, Deaf, Demon Cloak and Amphibian have no logic in the event handlers. The glue follows separately. Not run in game.
