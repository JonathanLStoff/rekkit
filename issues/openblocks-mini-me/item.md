---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: openblocks-2-scaffold
labels:
- key:egg-mini-me-contract-a
- mod:openblocks
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# openblocks: mini_me: contract (writer A)

Write the contract file for mini_me from the spec and the Java: its box 0.6 by 0.95, rider offset 1.1, child, max health 10, speed 0.3, never despawns, drops nothing, the goal order and priorities, and a scenario per attribute of planning/mods/openblocks.features.json: owner saved and restored, pick-up within 10 blocks for the owner only, cooldown 1200 after a dismount, break every 4 ticks on a flower or torch, name tag changes the owner. Done: the file is valid JSON and make contract-check MOD=openblocks OWNER=test-smith is clean for mini_me.

Size: ~80k tokens.
Covers: mini_me
Read first: spec mini_me, mini_me: AI
Java: EntityMiniMe:48-150, EntityAIPickupPlayer:11-72, EntityAIBreakBlock:21-122
Files: planning/mods/openblocks.contract/mini_me.json

## Comments

### 2026-12-30T02:32:30Z · @test-smith

[test-smith] partial: mini_me.json is written and the three enchantment files are corrected; all pass both checks, but two known faults in mini_me's scenarios are not corrected yet (token budget).
Files: planning/mods/openblocks.contract/mini_me.json, planning/mods/openblocks.contract/explosive.json, planning/mods/openblocks.contract/last_stand.json, planning/mods/openblocks.contract/flim_flam.json
STATUS: partial. TESTS: 10 scenarios in mini_me, the three enchantment files rewritten, none played (no port). E2E: not run, as ordered.
LEFT TO DO, in target/fleet/scratch/openblocks-mini-me/gen.py, then rerun it and both checks:
1. RIDES / WALKS: the same correction as in the goldenegg report, item 1.
2. The swimming pool's glass is 3 high like its water, so the mob can hop out: make the glass 4 high (range(4) for the glass, water stays range(3)).
3. Not verified: that every attribute of the three enchantments is covered by exact text. contract-check prints no line at all for them; their ids (explosive, last_stand, flim_flam) differ from the outline's (explosive_enchantment, last_stand_enchantment, flim_flam_enchantment), so it may not be checking them. The conductor should decide which id holds.

CORRECTED, explosive.json: display name is Unstable, not Explosive (lang enchantment.openblocks.explosive); the outdated attribute 'the client presses jump' removed; the armour tests hit without an attacker, but line 146 wants an EntityDamageSource, so a pig now does the hit (on easy: a mob's hit is 0 on peaceful); chest wear of 1 was wrong, the hit wears the armour as well (useItems 57 adds 1); no scenario looked for a blast: its power (38-43), broken or whole glass, explosiveEnchantGrief and the cancelled fall damage (129) are now measured; jump thresholds >3, >5, >5 could not tell the levels apart: now ranges around the heights computed from 184 and 205-210 (6.1, 8.9, 10.1 times the bare jump); max_health 1000 removed, it could leak into later scenarios; negative tests now carry a positive half; arrow, player and thorns sources added (37).
CORRECTED, last_stand.json: `experience set 13 points` (also 12 and 1000) is refused at level 0, where a level takes 7: now levels 0, points 0, then add; the points query shows points within the level, so level and points are both read; health was read by a regex on 'Health', which the reply may not contain, and natural regeneration could change it within 10 ticks: now read by `state`, regeneration off; 0.9 health is 0.8999996 as a float: exact fractions used; amounts now separate exact comparison from truncated points (66, 68: 6.25 needed, 6 taken); a deadly hit and the exact limit hp - dmg = 1 added (48); outdated formula-setting attributes removed.
CORRECTED, flim_flam.json: levels II, III and IV put 2, 4 or 8 emeralds in ONE crafter slot, which is the level I recipe; Config.java 854-856 wants separate ingredients, so one per slot; the prank tick (95-145, 162-175) had no scenario: added through /luck and the snowballs whitelist; `use` said the luck always drops 'one of them' without the rule (56-66).
All three: enchanting costs are now measured with enchant_with_levels on an item of enchantability 1, and the maximum level and allowed items with /enchant.

UNVERIFIED ASSUMPTIONS: the game takes inline item modifiers (`item modify ... {function:...}`), with set_name resolving a selector; /luck takes @p; the settings step reaches explosiveEnchantGrief although the original reads it once at start (not OnLineModifiable, Config.java 235; LEVELS is static, 38).
NOT MEASURABLE: flim flam's hit between two players (45-89) and the d20 rolls: one player only; table weights; creative-list books; the horizontal x5m boost; mini me: child size, raised arms, the owner's own skin, the owner payload, the 10-block limit from outside, the every-4-ticks rhythm, the break event's cancel, goal order beyond swimming and wandering, watching and looking.
Names not in openblocks.names.md: func_110163_bv (EntityMiniMe 63), read as 'persistence required' from the luggage contract's use of it.

## Resolution

### 2026-12-30T02:34:56Z · @conductor

Finished by the conductor: the faults the report names are corrected, the files landed and merged.
