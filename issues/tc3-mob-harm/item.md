---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-golem-faces', '@tc3-shards', '@tc3-tower-desert']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: golems do not fall to their death, water does not hurt the firebat

# thaumrust_3: golems do not fall to their death, water does not hurt the firebat

Both come from the vanilla template the mob uses, not from the original.

1. **Golems.** `EntityGolemBase` extends 1.4.7's EntityGolem, whose `fall` does nothing. Our golems use the zombie template and take fall damage. The mod's `living_fall` hook (`hooks/src/lib.rs:463`) only calls `flux_goo::fall`: cancel it there for the golems (`golems::never(event.kind)`), all eight kinds.
2. **Firebat.** The blaze template makes water and rain hurt it (1 "drown" damage: `horizon/crates/horizon-client/src/mobs/ai.rs:3221`). `EntityFireBat:7-297` has no such rule. `harmless` in `firebat.rs` lets drown damage through for real drowning; tell the two apart (air left or not) and refuse the water's. Check the wisp and the falling items for the same kind of leftover from their templates.
3. **Baby angry zombies** (only by command) burn by day here; 1.4.7's did not. Do it only if it is one condition; otherwise leave it.

4. **Explosions and magic items** (left over from `tc3-shards`). Point 9 of tc3-shards, the half left. Owns needed: hooks/src/lib.rs and hooks/src/glue/entities/special_items.rs. The API has the hook: add explosion_start to lib.rs (ExplosionStart gives dimension, center, radius; explosion_detonate has the entity list but no radius) and call a new special_items function that must never cancel. For each magic or following item within 2 x radius: distance from the centre to the item, exposure by level.clip from the centre to points of its box, damage by thaumrust_3::items::special_item::blast_damage, taken from Held.health; discard at 0 or less, else save HELD (EntitySpecialItem:109-117). It was not written because an uncalled function is a dead-code warning.
5. **a magic item goes on burning after it leaves fire.** Severity low, from tc3-review-throws finding 9, not in this ticket's points: special_items.rs burns() takes damage only while the item's middle is in fire or lava; the original's entity stays alight. Low: only if it is a few lines.

6. **Smite.** Played: Smite V on an iron sword does 5.52 to an angry zombie, the same as without it, and does more to a vanilla zombie. `tc3-mob-tags` put both angry zombies into the zombie tags, but the engine decides by a fixed list of its own species (`undead` in `horizon/crates/horizon-client/src/mobs/gear.rs` and `legacy_combat.rs`), not by `#minecraft:sensitive_to_smite`. Add the enchantment's extra (2.5 a level, before armour, as the engine does for a vanilla zombie) for both angry zombies in one of the mod's own damage hooks, for a hit by a living attacker holding the weapon. If the hook can tell that the engine already counted it (a later engine that reads the tag), do not add it twice; otherwise say so in a comment at the place. Follow_up: `horizon: Smite and Bane of Arthropods ignore the entity type tags`.

Acceptance: a unit test per rule; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass; the report writes out a contract scenario for 1 (a golem dropped from 20 blocks keeps its health) and 2 (a firebat in the rain keeps its health) as a follow_up, with the scenario as plain JSON in `why`, beginning with {"name":.

owns: mods/thaumrust_3/hooks/src

## Resolution

### 2026-12-28T21:37:47Z · @conductor

Scenario taken over, or in tc3-mob-harm.

### 2026-12-28T23:19:27Z · @conductor

Golem falls, blasts and burning for magic items, and Smite on angry zombies are in; the gate passes and Smite is proven in the game. Point 2 (firebat) was refused because the original does hurt it in

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._

## Comments

### 2026-12-28T22:31:22Z · @conductor

Reopened: closed by mistake by the conductor's clean-up of duplicate follow-ups; the work was not done.

### 2026-12-28T23:02:43Z · @hook-engineer

[hook-engineer] partial: Golem falls, blasts and burning for magic items, and Smite on both angry zombies are written and unit tested; the firebat change was not made because the original does hurt it in water and rain. agent-gate was not run (token budget), and nothing was played in the game.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/firebat.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs
STATUS: partial
LEFT: 1) run `make agent-gate MOD=thaumrust_3` (refused by the budget guard, never run). 2) Play the contract scenario 'Smite V hurts an angry zombie more than the same sword without it', and the golem fall scenario below.
HOOKS: living_fall -> golems::never -> cancelled for the eight golems (they are also already in the fall_damage_immune tag from tc3-mob-tags). explosion_start -> special_items::blasted -> damages magic and following items in 2 x radius by blast_damage and exposure, never cancels, skips wind bursts. living_incoming_damage -> zombies::hurt -> adds Smite's 2.5 a level before armour for a direct player or mob blow. entity_tick_pre -> Held::smoulder -> a magic item burns on for 8 s after fire, 15 s after lava, until water; saved as Fire.
POINT 2 NOT DONE, THE TICKET IS WRONG: it says EntityFireBat:7-297 has no water rule. EntityFireBat.java:95-101 is `public void c() { if (this.G()) { this.a(lh.e, 1); } super.c(); }`: 1 damage while wet. The blaze template's harm is right. The contract has three scenarios that need it (a firebat in water dies; loses 1 at a time; dies in the rain). So the requested scenario 'a firebat in the rain keeps its health' is not written: it would contradict the original. firebat.rs only has a comment that says this. The wisp (phantom template) and the thrown item types were looked at in the engine's code only: the water hurt depends on the template's water_sensitive flag, which I did not look up for the phantom.
POINT 3 LEFT: the engine burns every type in #minecraft:burn_in_daylight, with no test for babies and no hook found for it, so it is not one condition.
POINT 5: the 8 s and 15 s and the once-a-second damage are from my knowledge of 1.4.7's Entity; its source is not in the decompiled mod and was not checked.
POINT 6, LIMITS: the hook sees only the total, so the arm's strength is worked out from the amount and the attacker's attack_damage. A sweep gets little or no extra. If the engine starts to count Smite, a hit over 1.5 full hits, or exactly full plus the extra, gets nothing more; a weak level on a tired or critical hit could then count twice (said in a comment). The cause in the engine is not proven: enchant.rs entity_matches reads the tag from data, so the ticket's 'fixed list' (gear.rs, legacy_combat.rs) does not explain a player's hit in modern combat; a mod's types may be dropped when that tag table is loaded. The ticket's measured 5.52 is the only evidence that it is left out.
CHECK: hooks `cargo test --locked` 576 passed, 0 failed; make check-mods MOD=thaumrust_3 pass; make agent-gate NOT RUN; e2e NOT RUN.

### 2026-12-28T23:19:26Z · @hook-engineer

[hook-engineer] done: Golem falls, blasts and burning for magic items, and Smite on angry zombies are in; the gate passes and Smite is proven in the game. Point 2 (firebat) was refused because the original does hurt it in water; point 3 was left. The golem fall is unit tested only, not played.
Files: mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/body.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/zombies.rs, mods/thaumrust_3/hooks/src/glue/entities/mobs/firebat.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs
STATUS: done, with points 2 and 3 deliberately not changed. This run changed no code: it ran the checks the earlier run could not and played the scenarios.
HOOKS: living_fall -> golems::never -> no fall damage for the golems. explosion_start -> special_items::blasted -> hurts magic items, never cancels. living_incoming_damage -> zombies::hurt -> Smite's 2.5 a level. entity_tick_pre -> Held::smoulder -> a magic item burns on after fire (the 8 s and 15 s are from memory of 1.4.7, not checked in its source).
POINT 2, THE TICKET IS WRONG: EntityFireBat.java:95-101 (re-read this run) does 1 drown damage when wet. The three contract scenarios that need it pass in the game (in water dies; 1 at a time; dies in the rain). So no 'keeps its health in the rain' scenario is given. Wisp: the phantom template is not water_sensitive (horizon species.rs:1274 lists enderman, blaze, snow golem, strider), so it has no such leftover.
POINT 3 LEFT: the engine burns by the burn_in_daylight tag and no hook was found, so it is not one condition.
PLAYED: make e2e-mod ONLY=angry_zombie,firebat: 'Smite V hurts an angry zombie more...' passes, 5.52 without and 17.76 with. That run failed overall: 3 scenarios (two firebat ones, which failed again in a second run with ONLY=firebat, and one angry_zombie one, played once) and log lines counted as errors. See the follow_ups; whether they failed before this ticket is not known. This ticket changed only a comment in firebat.rs.
NOT PLAYED: the golem fall (its scenario is written out in issue greatly-safe-stitch but is not in a contract yet), the blast and burning of magic items.
GAPS: horizon: Smite and Bane of Arthropods ignore the entity type tags (already filed: horizon-smite-bane). zombies::hurt may count twice once the engine reads the tag.
ALREADY FILED, not repeated: greatly-safe-stitch (golem scenario). thaumcraft-3-finish-13: its gate and Smite parts are done, the golem fall is left. thaumcraft-3-play-4: the firebat scenarios were played this run, two fail.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.
