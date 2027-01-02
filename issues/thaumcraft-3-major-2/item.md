---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the major Weather/Power flux event makes a thunderstorm, the original's Java ends in rain

Owner: hook-engineer. Severity: medium. Port: hooks/src/glue/flux_events.rs:360-374 (rain with thunder true) starts rain and thunder for 3600 to 15599 ticks. Java: AuraManager#spawnMajorFluxEvent:624-631 calls resetRainAndThunder, then world.y(), then worldInfo.f(1) and worldInfo.a(true), which I read as toggleRain, setThunderTime(1) and setThundering(true). In vanilla 1.4.7 a timer that runs from 1 to 0 flips its flag, so the next tick would start the rain and switch the thunder OFF again: plain rain of 12000 to 23999 ticks, with the thunder message. The vanilla part is from memory; confirm it on a 1.4.7 World#updateWeather before changing anything. Fix: in the thunder case start rain without thunder, 12000 + 0..11999 ticks, and keep the THUNDER message. The spec (Flux events, Major) says 'a thunderstorm', so either correct the spec too or record the thunderstorm there as a deliberate change.

## Resolution

### 2026-12-28T21:20:11Z · @conductor

Filed twice, or done by the conductor (contracts) or in tc3-review-altar / tc3-review-research.
