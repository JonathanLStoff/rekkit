---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: soul-shards-8
labels:
- ticket
- step:8
- mod:oxidized_shards
- role:test-smith
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: scenario mistakes the drawn run showed

What the drawn run showed (planning/mods/oxidized_shards.contract/*.json). The mod itself behaves; these are scenario mistakes.

1. shard_tiers: "the lines 'Tier: 1' to 'Tier: 5' are on the shards ..." and "the tab's untyped shards say 'Killed: 64' ...": the creative search finds nothing, because a colon splits the search into "mod id : text" (as in vanilla), so "Tier: 1" looks for a mod called "tier". Type "oxidized_shards:Tier: " and then the number (the text after the FIRST colon is searched in the tooltip lines), the same for "Killed: ". Mind that a search for "Tier: 1" must not also match another line of the same tooltip.
2. soul_cage: "a filled cage shows its mob inside ...": the game is frozen before the shard goes in. The mob's model is loaded in the cage's client tick, which does not run in a frozen game, so nothing is drawn, and photos in creative also keep the shard in the hand (that is right). Let the game run from the filling until the photo (at least 20 ticks), freeze only after the first photo or not at all. The mob turns about once in 8 ticks and smoke and flame appear at random places, so two photos never match: drop the "same picture" comparisons (cage_wither_same, cage_villager_same, cage_empty_again) and keep "a filled cage differs from the empty one"; the photos are for a person to look at (say so in the name: look: a skeleton, a zombie). Correct any other drawn cage scenario with the same mistake. The daylight cages may spawn; peaceful or the player far enough is not needed if the redstone signal rule allows it: use what the other scenarios use to keep a cage from spawning, but note whether that also stops the mob being drawn.
3. Photo comparisons must not have chat text in their region: chat lines fade out over seconds and change the picture (region [0.43,0.36,0.57,0.64] overlapped them). Put "gamerule send_command_feedback false" before drawn scenarios and true after, where an expectation does not read the command's answer, or keep the region above y 0.6 and right of x 0.7 of the screen.

Do not run make e2e-gen, do not start the game. Files: planning/mods/oxidized_shards.contract/{shard_tiers,soul_cage,soul_forge,soul_shard}.json. Done when: make contract-check MOD=oxidized_shards VERBOSE=1 has no notes, py -3 scripts/qa/lint_scenarios.py oxidized_shards prints 0. The run in the game is the conductor's; that does not make this ticket partial.

## Comments

### 2026-12-29T00:54:41Z · @test-smith

[test-smith] done: Corrected the creative searches, the drawn soul cage scenario and the chat behind photos in four contract files. File checks pass; not played in the game.
Files: planning/mods/oxidized_shards.contract/shard_tiers.json, planning/mods/oxidized_shards.contract/soul_cage.json, planning/mods/oxidized_shards.contract/soul_forge.json, planning/mods/oxidized_shards.contract/soul_shard.json
STATUS: done
TESTS: 0 added, 13 scenarios corrected; cargo test 66 passed, 0 failed
E2E: dry-run pass; contract-check VERBOSE=1 has no notes; lint_scenarios prints 0. make e2e-gen not run: the ticket forbids it, though the brief's general list names it.

1. shard_tiers: both searches type 'oxidized_shards:Tier: ' / 'oxidized_shards:Killed: ' and then the number. 32 backspaces first instead of 16, since the text is now longer. By the tooltip lines the contract gives (Soul Shard, Tier, Killed), no number matches another line.
2. soul_cage, the drawn scenario (index 19, the only drawn cage scenario): RENAMED to 'a filled cage shows its mob inside (look: ...)', so an --only with the old name finds nothing. The game is never frozen; 45 ticks pass between filling and photo. Shards are now tier 5 (damage=0) beside a redstone block at [1,0,0], because the signal stops only tier 5. That does NOT stop the mob being drawn: spec 'Soul cage look' says it is drawn when filled, whether or not a signal stops the cage. I took this from the spec, not from the Java. The three 'same picture' checks are gone; all four mobs are compared only with the empty cage. Smoke and flame alone might change the 100 pixels asked for, so a pass does not prove the mob is drawn: a person must look at cage_skeleton, cage_wither, cage_zombie, cage_villager.
3. Chat: send_command_feedback is false before and true after in all drawn scenarios. Where chat could reach the region there is also a wait of 220 ticks for old lines to fade. In soul_forge 'the front changes ...' the feedback is off only around the two photos, as the lit checks read the command's answer.

WATCH IN THE GAME RUN: (a) I could not confirm that the harness's setblock, use, give and remove steps work with feedback off; if one fails right after the gamerule, that is the first suspect. (b) A scenario that stops before its last steps may leave feedback off, and later scenarios that read a command's answer would then fail too.

UNTESTED: that the right mob is drawn in the cage has no automatic check (it spins, particles are random); a person looks at the photos.

## Resolution

### 2026-12-29T00:54:42Z · @conductor

Corrected the creative searches, the drawn soul cage scenario and the chat behind photos in four contract files. File checks pass; not played in the game.
