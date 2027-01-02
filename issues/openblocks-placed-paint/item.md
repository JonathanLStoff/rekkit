---
created: 2026-12-31
updated: 2026-12-31
type: bug
status: open
priority: normal
epic: openblocks-4-check
---

# openblocks: a placed paint can's lid has the default colour until the server's data comes

paint/paintcan.rs Lid::color_in_world reads the block entity, which is the default one on the client at first. Repair needs the placed stack on the client, or a lid drawn apart from the block's model. Read in the code, not seen in the game.
