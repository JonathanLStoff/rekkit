---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: blood-magic-3
labels:
- key:sigils-teleposer-screen
- mod:blood_magic
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@blood-magic-teleposer', '@blood-magic-contracts-11', '@blood-magic-contracts-12']
---

# blood_magic: Teleposition focus tiers and the teleposer screen

Four focus items, unstackable, storing level 1, 2, 3 and 4 (the 1x1x1 to 7x7x7 swap cubes). The teleposer screen (ContainerTeleposer, GuiTeleposer) has one focus slot (slot 0) and the target display; draw it as the original does, with the stored target shown from the focus. The screen is a photo scenario at level 4. Done: make contract-check clean for the four focus items and the teleposer's screen; the level 1 and 4 scenarios pass.

Size: ~170k tokens.
Covers: teleposition_focus, enhanced_teleposition_focus, reinforced_teleposition_focus, demonic_teleposition_focus
Read first: spec Gap fill: teleposition focus tiers, Teleposer (TETeleposer, BlockTeleposer)
Java: TelepositionFocus, EnhancedTelepositionFocus, ReinforcedTelepositionFocus, DemonicTelepositionFocus, GuiTeleposer, ContainerTeleposer
Files: mods/blood_magic/src/teleposer.rs, mods/blood_magic/hooks/src/glue/teleposer.rs
