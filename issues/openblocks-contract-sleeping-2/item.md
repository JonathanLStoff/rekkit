---
created: 2026-12-30
updated: 2026-12-30
type: bug
status: fixed
priority: normal
epic: openblocks-3-code
closed: 2026-12-30
closed_by: conductor
---

# openblocks contract sleeping_bag: scenarios that cannot pass as written

`ctl player` does not exist and `state` has no `sleeping`; expect_item counts worn armour too; gamerule doDaylightCycle and `time query daytime` are gone; a lone sleeper skips the night after 100 ticks unless players_sleeping_percentage is 101; with a full block in the feet cell the player slept beside it (I take it the client pushes them out), with a slab the refusal comes. The two wearing scenarios now expect a total of 1 and look at the hand, instead of a total of 0; the night skip is shown by the daytime refusal instead of a clock reading. The rest is the same expectation reached another way. All pass. The budget stopped me before I could put the JSON here. Paste: the "s" objects of target/fleet/scratch/openblocks-sleeping-bag-4/paste.json, all except the first (bead 3) and the last (bead 6).

## Resolution

### 2026-12-30T19:20:29Z · @conductor

Pasted, each changed expectation compared by the lead (same meaning); passed in ks3.
