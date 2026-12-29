---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-cycle
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-altar-3', '@blood-magic-soul-2']
closed: 2026-12-28
closed_by: conductor
---

# blood_magic: Altar crafting cycle and orb filling

src/altar/cycle.rs: startCycle runs every 100 ticks while active or cooldown <= 0, and on fill, right-click and sacrifice. With main >= 1 and a slot item matching a recipe at the altar tier, it becomes active and copies liquidRequired, canBeFilled, consumption and drain; else inactive. Crafting: per tick take min(consumption x (1 + consumptionMult) at tier 2 or more, else consumption, main), capped at liquidRequired x stack - progress. At progress >= liquidRequired x stack the slot becomes result x stack and progress resets: consume before produce, one slot for input and output. With no LP taken, progress drops by int(efficiency x drain). Orb fill: the slot orb needs an owner, else nothing; the LP goes to the owner's network with cap = orb max x orbCapacityMult via add_from_orb (a full network takes 0). cooldownAfterCrafting starts at 500 and falls by 1 per tick while inactive. Done: a test per branch (no LP, output full, store full, orb fill) matches the spec and the crate builds.

Size: ~170k tokens.
Covers: blood_altar_crafting
Read first: spec Crafting cycle (`TEAltar#startCycle`, `func_145845_h`), SOUL NETWORK (`api/soulNetwork/SoulNetworkHandler.java`, `api/soulNetwork/LifeEssenceNetwork.java`)
Java: TEAltar#startCycle
Files: mods/blood_magic/src/altar/cycle.rs, mods/blood_magic/src/altar/mod.rs

## Comments

### 2026-12-28T19:30:23Z · @domain-builder-pro

[domain-builder-pro] done: altar/cycle.rs: Cycle state with due/start/tick: crafting (consume before produce, drain only in the crafting branch) and orb filling via SoulNetwork::add_from_orb; clippy -D warnings and rustfmt --check pass.
Files: mods/blood_magic/src/altar/cycle.rs
STATUS: done. FILES: mods/blood_magic/src/altar/cycle.rs only (lib.rs and altar/mod.rs untouched). TEST: no tests written (user rule); cargo clippy -q --manifest-path mods/blood_magic/Cargo.toml -- -D warnings: pass; rustfmt --edition 2021 --check: pass. DEFERRED: the engine glue (checkAndSetAltar, the 20-tick syphon, particles, reading ownerName and orb tier from the item, calling due/start/tick each world tick) is not in cycle.rs; recipe lookup and output lookup are parameters because src/altar/recipes.rs is still a placeholder. CORE-NEEDS: none. Java (TEAltar.java:360-550, the per-tick method named func_145845_h, which is updateEntity; not startCycle): drain only in the !canBeFilled branch (when main < 1 and progress > 0), so the drain is implemented there, as the Java shows; the spec bullet reads as if it applied to both recipe kinds. Consumption x (1 + speed multiplier) at tier >= 2 is cut to int as the Java (int) cast. Quirk kept: the Java caps the take at liquidRequired x count - progress with no floor at 0, so a negative take (slot count dropped below progress) returns LP to the tank and moves progress down, as written. Cooldown: Java decrements only while > 0 (clamped at 0); the 500 start value is from the spec. Not read: checkAndSetAltar (TEAltar.java:650-708) and the body of the cooldown setter (requestPauseAfterCrafting); where the cooldown gets set after a craft is not in this method. Open question for the spec heading: it names func_145845_h for startCycle, but in that method's Java it is the per-tick update, and startCycle has its own name. Obfuscated names were not guessed.

## Resolution

### 2026-12-28T19:30:25Z · @conductor

altar/cycle.rs: Cycle state with due/start/tick: crafting (consume before produce, drain only in the crafting branch) and orb filling via SoulNetwork::add_from_orb; clippy -D warnings and rustfmt --ch
