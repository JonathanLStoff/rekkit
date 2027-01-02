---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: confirm what the major Weather event does to the sky in 1.4.7

AuraManager:624-630 calls resetRainAndThunder, world.y(), K().f(1) and K().a(true). If f sets the thunder time and a the thundering flag, the thunder would switch off on the next tick and only rain remain, while the spec says a thunderstorm. The obfuscated names are not confirmed; the contract accepts either and checks the message, the darker sky and the 50 flux.

## Resolution

### 2026-12-28T21:15:47Z · @conductor

Question goes to the review tc3-review-aura.
