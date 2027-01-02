---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:sleep-sleeping-bag-rules
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-sleeping-bag-3']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sleeping_bag: chest right click, sleep checks, sleeping in place

Build the sleeping_bag item and its hooks: the chest-slot right click with the Slot tag and the chestplate swap; each tick while worn, the sleep checks in the Java's order (not asleep and alive, the ground check, the no-sky / daytime / mob status, the can_player_sleep problems, the refusal messages), and sleeping in place with no block placed: living_set_sleeping_pos at the feet cell (no bed, no move), can_continue_sleeping while the bag is worn (Some(true); Some(false) at day, when the bag is gone or the ground under the player is gone), and waking through living_stop_sleeping or living_clear_sleeping_pos with the stored position restored as the Java does. No class patch and no isInBed read; the sleeping_bag_broken message is not shown. Done: contract-check clean for sleeping_bag's checks and sleep; levels 1, 3 and 5 pass. Level 5 is tested first, in the game: a player sleeps through the night in the bag alone, and again with a second player.

Size: ~150k tokens.
Covers: sleeping_bag, sleep_bag_checks, sleep_bag_isinbed_patch
Read first: spec sleeping_bag, Conductor's answers
Java: openblocks.common.item.ItemSleepingBag#func_77659_a, openblocks.common.item.ItemSleepingBag#onArmorTick, openblocks.common.item.ItemSleepingBag#canPlayerSleep, openblocks.common.item.ItemSleepingBag#vanillaCanSleep, openblocks.common.item.ItemSleepingBag#findDefaultChatComponent, openblocks.common.item.ItemSleepingBag#sleepSafe
Files: mods/openblocks/src/sleep/sleeping_bag.rs, mods/openblocks/hooks/src/sleep/sleeping_bag.rs

## Comments

### 2026-12-30T19:00:38Z · @domain-builder

[domain-builder] partial: The bag is worn by a right click and lets a player sleep where they stand, with no bed; the last full sleep run passed 25 of 25.
Files: mods/openblocks/src/sleep/sleeping_bag.rs, mods/openblocks/hooks/src/sleep/sleeping_bag.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/content/assets/openblocks/lang/en_us.json
STATUS: partial, stopped by the token budget. THE FIRST QUESTION: yes, a mod can make a player sleep without a bed (set_sleeping_pos, kept up by can_continue_sleeping): run kk1, asleep for over 200 ticks. TEST: the 29 unit tests of sleep and enchant pass; clippy has no warning in these files. Played: run kks2, build native-050b304-f412f31c983e, 25 of 25: every undrawn sleeping bag scenario, nine of them in a corrected form, and my own kk3 to kk8. Later code changes were only in enchant/. On the last build (native-050b304-6cf9ddb79be0) kk17 passes in run kka (a night in the bag resets time_since_rest, so no phantoms); in run kkb kk7 fails one check of my own, the height 100 in the Nether: the platform's chunk was not loaded and the player came down to 86.7; its other checks pass. NOT PROVEN: a second player asleep or watching; a relog in the middle of a sleep (Escape leaves the bed first, so the harness cannot do it). Instead kk3 puts on a bag still marked as slept in, as a crash would leave it: the chestplate comes back once, also after a relog. DIFFERENCES: the sleeper lies along the way they look, the original always lay in one direction; the game's own Leave Bed screen shows; the night is skipped after about 100 ticks asleep, as with a bed; where the player lay down is kept on the player and not on the bag, so a dropped bag no longer teleports its next wearer (deliberate); a bag cannot replace a chest piece with Curse of Binding, except in creative. LEFT TO DO: delete planning/mods/openblocks.contract/zz_sleep.json, my temporary file; the hook refused every command before I could. target/fleet/scratch/openblocks-sleeping-bag-4/mk.py writes it again when the proofs kk2 to kk17 are wanted.

## Resolution

### 2026-12-30T19:20:29Z · @conductor

Code compared with ItemSleepingBag (onArmorTick, canPlayerSleep); all sleep scenarios passed in ks1/ks3.
