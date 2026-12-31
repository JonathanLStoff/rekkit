---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: icbm-3-code
---

# rustbm: radar wrench message 'Radar redstone all side emission: <bool>' not sent

use_item_on has no acting player in this glue (Game::new has none); the message needs the player's uuid from the event and game.native_chat. Small, but the spec lists it.
