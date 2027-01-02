---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-devnull-screen
- mod:openblocks
- role:domain-builder
- step:3
- ticket
- needs-split
blocked_by: ['@openblocks-devnull-code', '@openblocks-devnull-content', '@openblocks-scaffold-openblocks', '@openblocks-devnull-contract', '@openblocks-devnull-contract-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: devnull: screen and renderer

The devnull screen: one big slot, the container's slots (one slot at 80,22; player inventory from x 55; protected hotbar slot), and the renderer (cube, held stack, count, recursion stop at depth 5 with the overload icon). Done: make contract-check clean for devnull; its L3 and L4 renderer and screen scenarios pass.

Size: ~90k tokens.
Covers: devnull
Read first: spec devnull
Java: GuiDevNull#createRoot, ItemRendererDevNull#renderItem, ItemRendererDevNull#renderInHandStack, ItemRendererDevNull#renderInventoryStack, ItemRendererDevNull#renderOverload, ContainerDevNull#addPlayerInventorySlots, OpenBlocksGuiHandler#createDevNullContainer
Files: mods/openblocks/src/gadgets/devnull_screen.rs, mods/openblocks/hooks/src/gadgets/devnull_screen.rs

## Comments

### 2026-12-30T07:17:01Z · @domain-builder

[domain-builder] partial: Screen and pictures of /dev/null written and looked at in the game: big slot, nested icons, overload icon, the open box with its block. Partial only because the token budget ended the run.
Files: mods/openblocks/src/gadgets/devnull_screen.rs, mods/openblocks/hooks/src/gadgets/devnull_screen.rs, mods/openblocks/hooks/src/base/panel.rs, mods/openblocks/hooks/src/base/mod.rs, mods/openblocks/hooks/src/redstone/bigbutton_screen.rs, mods/openblocks/src/redstone/bigbutton_screen.rs, mods/openblocks/hooks/src/lib.rs
I did not run this bead's own brief: the work came with the devnull code. The big button's panel drawing moved to hooks/src/base/panel.rs and both screens use it. lib.rs, my line: devnull_screen::register_special_model_renderer. TEST: unit tests pass; hooks clippy was clean before the last fix here. Pictures looked at: the screen, slots with 1 to 5 nested, bricks and an apple in the hand, bricks on the ground. LEFT: look at the big button's screen once more, since its drawing moved and its scenarios were not replayed.

### 2026-12-30T07:17:02Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-30T07:39:21Z · @conductor

Opening, filling, protected slot pass (gd2); the big button's screen, which shares the panel, looked at again (bb3) and is right.
