---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: gravity-gun-2-2
---

# harness: a step that sends a player action to the server without the client's click handling

held_gun must be stopped on the server too, for a client that sends the action anyway. interact, interact_entity and mouse all go through the client's click, so removing the server hooks would not fail any scenario.
