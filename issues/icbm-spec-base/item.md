---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-3-code
---

# rustbm spec: base.md line 8 lacks the camouflage sneak-wrench exception

spec: planning/mods/icbm.parts/base.md:8 says sneaking changes nothing for the wrench, but BYinXing.java:85-92 overrides onSneakUseWrench to toggle isYing (collision). base.md:78 and contraption.md:171-202 already say so, so line 8 needs the BYinXing exception.
