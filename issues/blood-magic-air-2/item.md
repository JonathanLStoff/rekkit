---
created: 2026-12-28
updated: 2026-12-29
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-movement
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@blood-magic-water-2', '@blood-magic-shared', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Air, fast miner, haste, whirlwind and phantom bridge sigils

Air sigil LP 50, fast miner LP 100, haste LP 250, whirlwind LP 250, phantom bridge LP 100. Haste applies its effect as Act::Effect. The fast miner's area break and the bridge's placed blocks are scans budgeted per tick (continue next tick, never one long loop), and every block change calls may_change(owner, pos) first. Done: make contract-check clean for the five; their level 1, 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: air_sigil, sigil_of_the_fast_miner, sigil_of_haste, sigil_of_the_whirlwind, sigil_of_the_phantom_bridge
Read first: spec Gap fill: config defaults (BloodMagicConfiguration#syncConfig, lines 50-298), blood_magic: item registry (slice: items)
Java: SigilAir, SigilOfTheFastMiner, SigilOfHaste, SigilOfWind, SigilOfTheBridge
Files: mods/blood_magic/src/sigil/movement.rs, mods/blood_magic/hooks/src/glue/sigil.rs

## Comments

### 2026-12-30T03:46:36Z · @domain-builder-pro

[domain-builder-pro] partial: The five sigils (air, fast miner, haste, whirlwind, phantom bridge) are written, compile, and were compared with the Java. Partial: Boost's step height is missing (blocked by scripts/pack_mod.py) and no scenario has been played.
Files: mods/blood_magic/hooks/src/glue/sigils_two.rs, mods/blood_magic/hooks/src/glue/spectral.rs, planning/mods/blood_magic.contract/air_sigil.json, planning/mods/blood_magic.contract/sigil_of_haste.json, planning/mods/blood_magic.contract/sigil_of_the_fast_miner.json, planning/mods/blood_magic.contract/sigil_of_the_whirlwind.json, planning/mods/blood_magic.contract/sigil_of_the_phantom_bridge.json
Matches the Java as read: tooltips, launch, toggles, payments, effect lengths and levels, bridge area, renewal and counter, spectral block content. Checked after the last edit: hooks-cargo check and clippy, contract-check, check-mods. Domain clippy ran clean earlier and the domain crate has not changed since; it has no tests. UNPLAYED: every scenario of the five sigils. Known differences: a turned projectile flies straight away from the holder, not at its shooter, and the holder's own projectiles are not exempt from turning, because the projectile's owner is not read; Boost does not raise the step height (the original gives players 1.0); Boost's speed goes to every direction and not to flight; the bridge charges half of a tick's new blocks, not a coin toss per block; the launch sound has a fixed pitch; the client's check of the air sigil's unusable flag is not ported. The step height was tried as attribute_modifiers in mob_effect/boost.json and reverted: check-mods refuses the key. The haste contract's note now names the step height, which the port does not do yet. The last contract-check run had 1 problem, in teleposer.json (an attribute with no scenario), which the blood-magic-teleposition worker owns; none in these five sigils.

### 2026-12-30T03:46:40Z · @domain-builder-pro

[domain-builder-pro] partial: The five sigils (air, fast miner, haste, whirlwind, phantom bridge) are written and compile, but the comparison with the Java is not finished: the leaf reading the Java facts was still running when this was written. This session changed no mod file; it checked the previous worker's edits.
Files: mods/blood_magic/hooks/src/glue/sigils_two.rs, mods/blood_magic/hooks/src/glue/spectral.rs, planning/mods/blood_magic.contract/air_sigil.json, planning/mods/blood_magic.contract/sigil_of_haste.json, planning/mods/blood_magic.contract/sigil_of_the_fast_miner.json, planning/mods/blood_magic.contract/sigil_of_the_whirlwind.json, planning/mods/blood_magic.contract/sigil_of_the_phantom_bridge.json
Checked: hooks-cargo check and clippy finish without errors; domain clippy with -D warnings is clean; contract-check matches; check-mods OK (one warning: the hooks do not register rekkit_hooks::logging). NOT verified against the Java: tooltips, the projectile protection rule, Boost's effect, the spectral block's properties, the bridge's counter and charge. UNPLAYED: every scenario of the five sigils (no game was run). Known approximations in the code: the bridge charges half of a tick's new blocks instead of a coin toss per block; projectile protection matches projectiles by name and does not read the thrower; Boost's step height is not applied and its speed goes to every direction.

### 2026-12-30T03:46:40Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
