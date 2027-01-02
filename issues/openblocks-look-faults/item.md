---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
closed_by: conductor
---

# openblocks: possible faults named by main's new look checks (held item on a click, lit explosives, sky block, unused colours)

## Description

## Comments

### 2027-01-01T01:10:22Z · @domain-builder-pro

[domain-builder-pro] done: Two of the five points are changed in the mod (click guard added, two unused colour functions deleted); dev/null and wrench must act first, lit explosives and the sky block are false alarms of the check.
Files: mods/openblocks/hooks/src/lib.rs, mods/openblocks/src/paint/colours.rs, mods/openblocks/src/paint/mixer_screen.rs, planning/mods/openblocks.contract/zz_look.json
POINTS
1. Held item beside an opening screen: no fault a player can see with this mod alone. base/click.rs already ends the click on our ten screen blocks on the client, and a chest is ended by the game: 'lk a pedometer in the hand starts at none of the screens it opens' passes on the OLD build too. Added menu_opened (player_container_open) and block_goes_first (right_click_item) in lib.rs all the same; they guard our held items at the screen of another mod without a guard of its own. NO TRIAL FAILS BEFORE THIS CHANGE, and it was not played with another mod. Both fit together: click.rs answers on the client, the new guard only on the server within a tick of a screen opening.
2. devnull.rs, wrench.rs: stay first. /dev/null whose block has no room ends the click, so a chest stays shut (original: onItemUseFirst returns true only then); the wrench turns blocks that would open. Trials 'lk a chest clicked with /dev/null ...' and 'lk a plain wrench click turns a paint mixer and a dispenser ...' pass on both builds; the code is unchanged.
3. Lit explosives: false alarm, the mod lights no TNT.
4. Sky block: unchanged. The original was opaque too; 'lk an active sky block sunk in the ground shows the sky ...' passes on both builds, the hole has one even sky colour.
5. dye_number, of_block: deleted, their tests reworded.
TEST: domain cargo test (909 + 6), fmt, clippy; hooks fmt, clippy, test (49): all exit 0. Build 1 of 2: native-050b304-06f840b99642. Every run exits 1 because of engine warnings in the game log that the old build has as well; counted here are scenario failures.
Older scenarios replayed on the new build: paint mixer, paint brush, flag, trophy, /dev/null, wrench, pedometer, rope ladder, sky, cursor, pointer, info book, golden eye, hang glider, sleeping bag, luggage, imaginary, sponge on a stick, empty map, cartographer, crane control, filled bucket, stencil, squeegee; of flim-flam only the 7 with a window. All pass but four, each replayed 3 times on each build: golden eye rest after an empty search (then 3 of 3 on both), crane control from the left hand (then 3 of 3 on both), glider dive (0 of 3 on both), cartographer in another dimension (1 of 3 on both). None is tied to this change. Failures named sn... in the logs are another agent's trials in zz_seen.json.
DEFERRED: not played: 71 flim-flam scenarios without a window (menu_opened there is unchanged), scenarios of files not touched, and the guard together with another mod. The contract check still names devnull, wrench, lit explosives and sky until scripts/ is changed.
CORE-NEEDS: none.

## Resolution

### 2027-01-01T01:10:23Z · @conductor

Two of the five points are changed in the mod (click guard added, two unused colour functions deleted); dev/null and wrench must act first, lit explosives and the sky block are false alarms of the che
