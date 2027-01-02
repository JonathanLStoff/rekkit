---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:enchant-prank-places
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-luck-rolls', '@openblocks-enchantment-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Pranks on places and projectiles: snowballs, teleport, encase, skyblock

src/enchant/pranks/places.rs (pure): snowballs, 200 at the player's x, feet y + 4, z; horizontal velocity Gaussian x 0.05 each, vertical 1.0 up. teleport: one ender pearl owned by the player at x, feet y + 1, z; velocity Gaussian x and z (sd 1.0), vertical 0.5. encase (only at luck at or below -300): the 3 by 3 ring around the column at the block under the feet and the two layers above (centre column open), and the 9 roof cells at y0 + 3; only air cells change, to dirt, at most 33; a torch at (x, y0 + 2, z) when that cell is air and a torch can stand there; always true. skyblock (only at luck at or below -400; false in the Nether and the End): H = min(feet block y + 150, build top - 6), the build top from level_height (lowest y + height); five ice cells (x, H-1, z), (x+1, H, z), (x-1, H, z), (x, H, z+1), (x, H, z-1), all air or false; the player set to (x + 0.5, H + 1, z + 0.5); a player above the cap is moved to build top - 5. hooks/src/enchant/pranks/places.rs: spawn_projectile_from_rotation or level_spawn_entity with projectile_set_owner (snowballs, pearl); ender_pearl_teleport (the landing); level_set_block (encase, skyblock); entity_teleport_to (skyblock).  The prank's pure part is in its src file, its engine calls in its hooks file; the key, cost, weight, luck range, safe and silent flags are in src/enchant/choice.rs (enchant-luck-rolls): do not change them. The module lines of the enchant group's files are declared by the scaffold, not listed here. Done: cargo test passes for places.rs (the snowball counts and velocity bounds, the encase cell list, the skyblock height at the cap and at the limit, the air check); hook tests for the pearl owner and the block writes pass; the level-3 and level-4 scenarios of the four pranks pass.

Size: ~140k tokens.
Covers: flim_flam_snowballs, flim_flam_teleport, flim_flam_encase, flim_flam_skyblock
Read first: spec Prank: snowballs (SnowballsFlimFlam), Prank: teleport (TeleportFlimFlam), Prank: encase (EncaseFlimFlam), Prank: skyblock (SkyblockFlimFlam)
Java: SnowballsFlimFlam, TeleportFlimFlam, EncaseFlimFlam, SkyblockFlimFlam
Files: mods/openblocks/src/enchant/pranks/places.rs, mods/openblocks/hooks/src/enchant/pranks/places.rs

## Comments

### 2026-12-31T02:00:42Z · @domain-builder

[domain-builder] partial: Code of snowballs, teleport, encase, skyblock is written and built; its scenarios are being played, none seen to pass yet.
Files: mods/openblocks/src/enchant/pranks/places.rs, mods/openblocks/hooks/src/enchant/pranks/places.rs, planning/mods/openblocks.contract/zz_pranks.json
STATUS: partial. TEST: cargo test (domain, enchant: 74 passed), hooks-cargo test (34 passed, 1 ignored). Build native-050b304-a4a3d933fc6f holds the source. Run pr1 (undrawn trial scenarios) was still going when this was written: no result is claimed. DEFERRED: game proof. CORE-NEEDS: none.

### 2026-12-31T02:08:31Z · @domain-builder

[domain-builder] done: snowballs, teleport, encase and skyblock work and are proven in the game
Files: mods/openblocks/src/enchant/pranks/places.rs, mods/openblocks/hooks/src/enchant/pranks/places.rs, planning/mods/openblocks.contract/zz_pranks.json
STATUS: done. TEST: cargo test domain 823 passed; hooks-cargo test 34 passed, 1 ignored; clippy names nothing in the pranks; game build native-050b304-8c9e089c8b35. Trial scenarios are in zz_pranks.json. PLAYED: snowballs pr3 (200, motion, no owner, health 20 after the fall); teleport pr5; encase pr1, pr5, pr2 (pictures); skyblock pr5, pr1 (over the limit, three of the five cells blocked one at a time, Nether, End), pr2 (pictures); by bad luck pr4 and pr5; the contract's two scenarios with luck -1000000 pr7. NOT PROVEN in the game: that encase stays away above luck -300 and skyblock above -400 (unit test of choice.rs only). DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-31T02:08:31Z · @conductor

snowballs, teleport, encase and skyblock work and are proven in the game
