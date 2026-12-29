---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: soul-shards-7
---

# horizon: no host method for the computer's local date or time zone

The bat season (20 October to 3 November) goes by the computer's date in the original. std gives only UTC and a packaged mod may not use chrono, so hooks/src/cage.rs Spot::is_bat_season uses the UTC date and is off by the time zone's hours at the season's edges.
