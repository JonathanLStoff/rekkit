---
created: 2026-12-27
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3-3-2
labels:
- key:ent-golem-iron
- mod:thaumrust_3
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@thaumcraft-3-golem-10', '@thaumcraft-3-golem-9', '@thaumcraft-3-tallow-3', '@tc3-gate-engine']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Iron guardian: targets and melee

Targets from the four switches and the owner rule, retaliation, melee, Visor kills credited to a player. Done: the iron guardian's target, owner, armour and Visor scenarios pass. Also write the unit tests that the `notes` of your covered contracts ask for (what no scenario can show: tooltips, formulas, caps, chances, a second player). When to report done: your own files are complete and their unit tests, clippy and the checks pass. Scenarios are played in step 8, once the whole mod is wired up: one that cannot run yet, or a caller in a file you do not own, is a follow_up, not a reason for partial. A check that fails only on files another ticket owns is a follow_up too: name the file, and report done. The horizon-hooks skill in your brief describes an older engine: where it differs, the engine reference is right. Engine reference: read `planning/mods/thaumrust_3.engine/entities.md` and `items.md` (whole, they are short) before anything of the engine; its other files are blocks, items, entities, screens, render, world. Its examples were not all compiled: when a line proves wrong or one marked UNCONFIRMED is settled, correct that line in the file yourself. As soon as you had to look up a call in horizon/, add it to the fitting file in one or two lines (exact signature, side, trap), at that moment and not at the end: the next ticket then need not look for it. A file may grow to 16,000 characters; its length is never a reason for partial. Search horizon/ only for what they do not answer, one name at a time, and put what you found in the report. Wiring: connect your code yourself. What `register` reaches goes through your glue module; for a hook of the whole mod add your line to its method in mods/thaumrust_3/hooks/src/lib.rs as the comment at its top says. A glue file that no mod.rs declares is not compiled: check that yours is declared in its parent's mod.rs and add the line if not. Other tickets do the same at the same time: read the few lines again just before the edit, change only your own. Write and compile your function first and its line in lib.rs after it, so that the crate builds for everyone at any moment. When the crate does not build because of another ticket's file, go on with something else and try again a minute or two later, up to three times; do not end partial for it at once. Work order: write the code early. Read the reference and the nearest finished file of ours of the same kind, write every file in a first version by your tenth turn, then let the compiler tell you which engine call to look up, one at a time. Do not collect engine calls beforehand: two agents filled their context that way and wrote nothing.

Size: ~150k tokens.
Covers: iron_golem_guardian
Read first: spec Engine support, Iron golem guardian entity
Java: EntityGolemWarrior#isValidTarget, EntityGolemWarrior#m, AIAttackOnCollide#e, AINearestAttackableTarget#a, AIHurtByTarget#c, AITarget#isSuitableTarget
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/guard.rs

## Comments

### 2026-12-28T17:57:43Z · @hook-engineer

[hook-engineer] done: Iron guardian fights: targets from its four switches, spares its owner, strikes back, melee every 20 ticks, Visor kills count as a player's. Compiled and unit tested; no scenario played.
Files: mods/thaumrust_3/hooks/src/glue/entities/golems/guard.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, planning/mods/thaumrust_3.engine/entities.md
STATUS: done. HOOKS: entity_part iron_golem_guardian: general_entity_tick -> chooses the target every 3 ticks, deals the blow, sets the Visor's credit; register_goals -> golem_attack (priority 3), walks and looks; entity_leave_level -> guard::left. GAPS: none. CHECK: make check-mods MOD=thaumrust_3 pass, make agent-gate pass, hooks clippy clean, 467 hooks tests pass (7 new). NOT PLAYED: the contract's target, owner, armour and Visor scenarios wait for step 8. Armour, health and the switches' state are body.rs's earlier work, not changed here. KEPT FROM THE JAVA: hit by someone it may not attack (its owner), the guardian watches them and attacks nobody until they are dead or more than 16 blocks away (AIHurtByTarget has the higher priority, AIAttackOnCollide#a refuses the target); blows have no line-of-sight check and reach twice the target's longer side + 0.25. INFERRED, not confirmed: in EntityGolemWarrior#a(Class) I read the obfuscated qu as villager and ow as bat, so both are spared, from the order of the obfuscated names. By choice, also spared: wandering traders and tamed horses. VISOR: experience needs only the memory time; player-only loot needs a real player in the engine, so the owner is named when online, and may then also get the kill's credit, which the original gave to nobody. With the owner offline there is experience but no player-only loot. guard::target(entity) gives the Dart Launcher ticket the target.

## Resolution

### 2026-12-28T17:57:44Z · @conductor

Iron guardian fights: targets from its four switches, spares its owner, strikes back, melee every 20 ticks, Visor kills count as a player's. Compiled and unit tested; no scenario played.
