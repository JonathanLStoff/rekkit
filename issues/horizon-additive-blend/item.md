---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3-3-2
---

# horizon: additive blend in screens

GuiDraw::Blit with Blend::Nausea is skipped by the GUI painter (horizon-client-render/src/hud_layout.rs:1238), so the original's additive lines can only be approximated with a colour that assumes the backdrop.
