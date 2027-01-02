---
created: 2026-12-28
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: hand mirrors do not reach a magic mirror in another region or dimension while the level is split

use_items::open_mirror and magic_mirror_transport::send_by_hand treat Found::Unreachable as nothing to do, so the screen does not open and items stay. Nothing is lost. They could use magic_mirror_errands; the end of the hand mirror's link then needs an answer to the player. Read from the code, not tried.

## Resolution

### 2026-12-29T06:55:13Z · @conductor

Played: a hand mirror linked in the nether sends 16 cobblestone there from the overworld and says Link broken once the mirror is gone (contract magic_hand_mirror).
