---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-explosive
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-enchantment-data', '@openblocks-explosive-last', '@openblocks-explosive-last-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Explosive enchantment: boots, armour and jump

src/enchant/explosive.rs (pure): the LEVELS table (jump base 0.1, 0.75, 1.0; height cap 5.0, 7.5, 10.0; jump blast 5.0, 10.0, 5.0; armour blast 1.0, 2.0, 4.0; destructive at level 3 only when explosiveEnchantGrief, default true; gunpowder 1, 2, 4). The boot rule: fall over 4.0 blocks, not sneaking, gunpowder in the 36 main slots (the first such slot), one durability off the boots (not in creative), fall damage cancelled, a blast at the feet. The jump multiplier m = base + min(sqrt(fall), cap): horizontal x5m, vertical x m. The hit rule: a player victim, damage type arrow, player or mob (a blast's own damage type is never one of these, so no chain); pieces chestplate (2), helmet (3), leggings (1) in random order from an injected source; the first with the enchantment and enough gunpowder gives one durability, takes the gunpowder and one blast; at most one blast per hit; boots are not in the list. hooks/src/enchant/explosive.rs: the fall read and the fall-damage cancel (entity_fall_distance, living_incoming_damage), the blast (level_explode), the hit (living_incoming_damage, living_last_attacker, living_hurt_and_break), the jump boost applied by the side that runs the jump (living_jump, living_jump_velocity; entity_set_velocity on the server, push_player on the client) with the boost kept on the player until that jump; no key is pressed. Each hook checks its own namespace (openblocks:) before acting. Done: cargo test passes for explosive.rs (the table, the boot and hit rules, the random order); hook tests for the fall cancel, one blast per hit and the jump multiplier pass; the level-3 and level-4 scenarios of explosive_enchantment pass.

Size: ~180k tokens.
Covers: explosive_enchantment
Read first: spec Explosive enchantment (EnchantmentExplosive, ExplosiveEnchantmentsHandler), Hooks, Hazards
Java: EnchantmentExplosive, ExplosiveEnchantmentsHandler#onFall, ExplosiveEnchantmentsHandler#onJump, ExplosiveEnchantmentsHandler#onDamage
Files: mods/openblocks/src/enchant/explosive.rs, mods/openblocks/hooks/src/enchant/explosive.rs

## Comments

### 2026-12-30T19:00:15Z · @domain-builder-pro

[domain-builder-pro] partial: Explosive armour passes its contract scenarios (corrected where needed), but in the last picture run the wearer died and the cause is not known yet.
Files: mods/openblocks/src/enchant/explosive.rs, mods/openblocks/hooks/src/enchant/explosive.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial, stopped by the token budget. OPEN, LOOK HERE FIRST: my scenario kk13 'the wearer is not harmed' FAILED in run kkd2 on the last build (native-050b304-6cf9ddb79be0): health 17.54 after a plain hit, 0 five ticks after the hit on a level 2 chestplate. The same check passed in run kkd on an earlier build; there the player left the platform and drowned later. So it may be a fall and not the blast, but that is a guess: the budget ended before I could read target/e2e-report/part_kkd2/latest.log and photo_kk13_blast.png. Play kk13 again with knockback_resistance 1. No other scenario checks the wearer's health after an armour blast; for level 1 boots the contract does, and no health is lost. By the code the player is the source of the blast, which the game leaves out of its own blast. TEST: the unit tests (table, one stack of gunpowder, landing, boost, order, damage types) pass; clippy has no warning here. Played on the last build, run kka: falls of 3, 5 and 7 blocks for levels 1 to 3, sneaking, a deadly hit is answered and its gunpowder is gone (kk14), a level above 3 does nothing (kk15). Run kkb, corrected scenarios: explosiveEnchantGrief off, the three jumps, the three chestplate levels, two pieces, boots against leggings, arrow and player against thorns and magic. The picture of an armour blast is target/e2e-report/part_kkd/photo_kk13_blast.png; I looked at it. DIFFERENCES: the blast comes at the start of the player's next tick, so after the hit and not before it; by the hook's description a player in creative who is hit makes no blast, in the original they do; after a landing no jump key is pressed (settled), the boost waits for the next jump; its sideways part comes a tick late, reckoned to end at the same place, not measured; a piece that answers a deadly hit does not wear; blocks drop by the game's rule block_explosion_drop_decay. There are no hook tests, only unit tests and runs.

### 2026-12-30T19:00:16Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T19:20:29Z · @conductor

Compared with ExplosiveEnchantmentsHandler; falls, jumps, chestplates, damage types passed in ks1/ks4.
