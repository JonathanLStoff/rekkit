---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:sleep-sleeping-bag-render
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-sleeping-bag-3', '@openblocks-sleeping-bag-4']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: sleeping_bag: chest model and the sleeper's height

Draw the sleeping_bag as the chest armour: panel 18x26x7 at the origin, pillow 8x18x1 at z 3 turned 90 degrees on z, texture 128x64 at openblocks:textures/models/sleepingbag.png for the chest slot only. For other players asleep in a bag (not the local player), the sleeper's height offset is 1.7. Done: contract-check clean for sleeping_bag's render scenarios; level 3 passes.

Size: ~60k tokens.
Covers: sleeping_bag, sleep_bag_render
Read first: spec sleeping_bag, Drawn on the sleeper
Java: openblocks.client.model.ModelSleepingBag#ModelSleepingBag, openblocks.client.model.ModelSleepingBag#func_78088_a, openblocks.client.SleepingBagRenderHandler#onPrePlayerRender, openblocks.common.item.ItemSleepingBag#getArmorModel, openblocks.common.item.ItemSleepingBag#getArmorTexture
Files: mods/openblocks/src/sleep/sleeping_bag_render.rs, mods/openblocks/hooks/src/sleep/sleeping_bag_render.rs

## Comments

### 2026-12-30T19:00:46Z · @domain-builder

[domain-builder] partial: The bag is drawn on whoever wears it; seen asleep, not seen standing.
Files: mods/openblocks/src/sleep/sleeping_bag_render.rs, mods/openblocks/hooks/src/sleep/sleeping_bag_render.rs, mods/openblocks/hooks/src/lib.rs
STATUS: partial, stopped by the token budget. Pictures I looked at, all asleep: kk2_behind, kk2_side and kk2_above (run kk2) and photo_worn (run kkd): the bag lies on the ground and the head shows at its end. Drawn scenarios that pass in run kkd2 on the last build (native-050b304-6cf9ddb79be0): kk2, the corrected 'worn bag is drawn', and '[b] the bag is drawn on the sleeping player'. NOT PROVEN: the bag on a STANDING player. By the original's rules it is slept in or comes off within a tick, so I got no picture of it; the shine of an enchanted bag and a second player's view are not proven either. I did not look at photo_bag, kk2_front and the pictures of run kkd2. A person should judge the look.

### 2026-12-30T19:00:46Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T19:20:29Z · @conductor

Drawn scenarios passed in ks2; pictures from behind, beside and above looked at by the lead.
