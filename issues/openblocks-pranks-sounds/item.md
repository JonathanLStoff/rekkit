---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-prank-sounds
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luck-rolls', '@openblocks-enchantment-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Pranks on sounds and effects: sound, effect, invisible-mobs

src/enchant/pranks/sounds.rs (pure): sound, one of the 12 sounds uniformly (the spec's Systems list; the four openblocks ids are base's sounds, the others vanilla); always true; silent. effect: two distinct effects from the six (blindness 15 amplifier 1 duration 300 to 1200; nausea 9 amplifier 1, 300 to 1200; mining fatigue 4 amplifier 50 to 100, 300 to 1200; jump boost 8 amplifier 30 to 50, 100 to 300; speed 1 amplifier 50 to 100, 100 to 300; slowness 2 amplifier 4 to 7, 100 to 300), each duration and amplifier uniform in its range; always true. invisible-mobs: every non-player living mob within 20 blocks each side, 30% chance of invisibility for 12000 ticks at amplifier 1; true when any mob is near, false when none. hooks/src/enchant/pranks/sounds.rs: the sound to the one player's connection at the player's position, volume 1.0, pitch 1.0 (player_play_sound); the effects and the invisibility (living_add_effect).  The prank's pure part is in its src file, its engine calls in its hooks file; the key, cost, weight, luck range, safe and silent flags are in src/enchant/choice.rs (enchant-luck-rolls): do not change them. The module lines of the enchant group's files are declared by the scaffold, not listed here. Done: cargo test passes for sounds.rs (the 12 entries, two distinct effects, the duration and amplifier ranges, the 0.3 chance with a fixed source, true and false when none is near); hook tests for one sound to one player and the effect add pass; the level-3 scenarios of the three pranks pass.

Size: ~110k tokens.
Covers: flim_flam_sound, flim_flam_effect, flim_flam_invisible_mobs
Read first: spec Prank: sound (SoundFlimFlam), Prank: effect (EffectFlimFlam), Prank: invisible-mobs (InvisibleMobsFlimFlam)
Java: SoundFlimFlam, EffectFlimFlam, InvisibleMobsFlimFlam
Files: mods/openblocks/src/enchant/pranks/sounds.rs, mods/openblocks/hooks/src/enchant/pranks/sounds.rs

## Comments

### 2026-12-31T02:00:46Z · @domain-builder

[domain-builder] partial: Code of sound, effect, invisible-mobs is written and built; its scenarios are being played, none seen to pass yet.
Files: mods/openblocks/src/enchant/pranks/sounds.rs, mods/openblocks/hooks/src/enchant/pranks/sounds.rs, planning/mods/openblocks.contract/zz_pranks.json
STATUS: partial. TEST: cargo test (domain, enchant: 74 passed), hooks-cargo test (34 passed, 1 ignored). Build native-050b304-a4a3d933fc6f holds the source. Run pr1 (undrawn trial scenarios) was still going when this was written: no result is claimed. DEFERRED: game proof. CORE-NEEDS: none.

### 2026-12-31T02:08:34Z · @domain-builder

[domain-builder] done: sound, effect and invisible-mobs work and are proven in the game
Files: mods/openblocks/src/enchant/pranks/sounds.rs, mods/openblocks/hooks/src/enchant/pranks/sounds.rs, planning/mods/openblocks.contract/zz_pranks.json
STATUS: done. TEST: cargo test domain 823 passed; hooks-cargo test 34 passed, 1 ignored; clippy names nothing in the pranks; game build native-050b304-8c9e089c8b35. Trial scenarios are in zz_pranks.json. PLAYED: sound pr1 (128 plays, all twelve heard, 128 in all); effect pr3; invisible-mobs pr3, pr1; by bad luck pr4, pr5. NOT PROVEN: that no other player hears the sound (one player only) and that no chat line comes with it. FOR A PERSON: how the sounds sound. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-31T02:08:35Z · @conductor

sound, effect and invisible-mobs work and are proven in the game
