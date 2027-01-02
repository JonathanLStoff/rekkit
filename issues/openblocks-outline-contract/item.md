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

# openblocks outline and contract: the variometer starts at volume 2048, not 2560

BeepGenerator's field starts at 2560, but Vario's constructor calls setVolume(varioVolume) with 8 (Vario.java 15-17 and 29-31), so before any key the volume is 8 << 8 = 2048. The outline (variometer section, decision 4) and the features file say 2560. The port follows the Java.

## Resolution

### 2026-12-30T15:28:13Z · @conductor

Outline corrected: starts at 2048 (Vario's constructor sets it).
