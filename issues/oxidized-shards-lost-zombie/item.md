---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: low
epic: soul-shards
---

# A plain zombie sometimes vanishes in the noon scenario

"a zombie burns at noon, one with a helmet does not" (`planning/mods/oxidized_shards.contract/spawned_zombie.json`) lost its plain `minecraft:zombie` twice: after one `tick step 235` at noon `@e[tag=ss_wild]` found nothing, while both of the mod's zombies were there (`tmp/qa/trace_lg10.jsonl`, `trace_lgr3.jsonl`, build native-050b304-880085e60f3b). Cause unknown.

What was tried on that build:
- Lost: 2 of the 4 runs of that day's suite and first replays. Not lost: 36 runs of the unchanged scenario alone, 4 after eight other scenarios, and 18 sampled every 30 ticks. 12 vanilla zombies watched together all lived.
- Burning alone does not explain it: survivors end at 4 to 13 of 20 health.
- The mod's hooks remove and hurt no mob (searched for discard, kill, remove_entity, hurt, set_health); it only marks and spawns.
- Both losses came after other scenarios in the same game.

Next time it happens: read what is left on the plot right after the step (all entities, not only by tag), and the player's distance. Until then a lone failure of this scenario on `$wild` is this ticket, not the mod's zombie: `$bare` and `$helm` are the mod's part.
