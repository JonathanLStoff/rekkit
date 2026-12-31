---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: tooling-test-writers
---

# rekkit_hooks: Game::give_whole counts room on stacks whose custom_data differs

crates/rekkit_hooks/src/game.rs give_whole takes stacks as alike by item and damage only, not `extra`. With a full inventory holding a phial of another aspect it would find room that is not there. The phials do their own count; other callers that give stacks with custom_data are affected. Found by reading, not reproduced.
