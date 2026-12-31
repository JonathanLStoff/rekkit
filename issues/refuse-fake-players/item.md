---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# Refuse fake players wherever an item is bound

The original's checkAndSetItemOwner(player) refuses FakePlayer; use sigil::bind or the same host.player check. sacrifice.rs says there is no fake-player query, but host.player finds only real players and player_is_fake exists.
