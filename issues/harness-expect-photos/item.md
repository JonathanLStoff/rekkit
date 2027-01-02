---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: fixed
priority: normal
epic: openblocks-4-check
closed: 2026-12-31
---

# harness: expect_photo's key same_as is read by no script: such a check passes whatever the picture s

harness: expect_photo's key same_as is read by no script: such a check passes whatever the picture shows. Make photo_problem compare it (or contract_check refuse it), then replay: crane_control.json: crane control icon is idle, detected over a pig, locked while carrying (fx8_idle_worn, fx8_locked1, fx8_locked2, fx8_locked3); flim_flam.json: drawn: the tooltip tells of a history, shows it with Alt, always at 2, never at 0, and not beside a real lore (pr_t_hint2, pr_t_two2, pr_t_zero); golden_eye.json: the tooltip has the line Locked when a structure is learned, and none without (ee3_tip_plain2); goldenegg.json: a click and a redstone block do nothing to the egg, and it holds no items (after2); height_map.json: a map is drawn, taken back and the same after a relog (iib_again); height_map.json: numbers no map has do no harm (iic_neg); height_map.json: while it is drawn a client has the same map, and after a relog (ggb_again); height_map.json: a drawn map with a block at 310 and water is the same after a relog (iid_again); info_book.json: the info book's list leaves out what is off, and is as before when it is on again (sw_again); mini_me.json: a click does nothing: no screen, no ride, no harm (after2); projector.json: a number no map has shows nothing (kpn_9999); projector.json: the cone is there while a map is, by day and night, and follows its settings (kpo_off, kpo_gone); projector.json: the model rests without a map and moves with one (kpm_rest2, kpm_rest3); projector.json: in the screen the map is seen, turned, set back, and stays in its view (kps_rim_top, kps_rim_left, kps_rim_right, kps_back); sky.json: a ceiling of 64 x 64 active sky blocks under stone shows the sky to its far edge (fx8_ceiling64); sky.json: a ceiling of 200 x 200 active sky blocks under stone shows the sky to its far edge (fx8_ceiling200); sleeping_bag.json: a zombie and a skeleton that wear the bag show it (off); sprinkler.json: the spray is over and its drops are gone soon after the last of the water (spr_end_after); xpshower.json: the shower sprays while it makes orbs and stops when the tank is empty (empty2)

## Comments

### 2027-01-01T01:55:47Z · @lead

photo_problem now compares same_as (at most max_changed pixels off), contract_check refuses any expect_photo key no script reads, and planning/harness.md documents it. Ten small pictures tried both ways. The openblocks scenarios that use it are being replayed.
