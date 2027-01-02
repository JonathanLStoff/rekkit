---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:launchers-control-panel
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-launcher-support', '@icbm-contracts-launchers', '@icbm-contracts-launchers-2']
---

# rustbm: Launcher control panel: link, energy, redstone, packets, status

Build the control panel for three tiers: link to the platform, energy store 400000/60000/800000 J at 120/240/480 V (40 J per EU), redstone pulse launch, status texts, packets 0 to 3, the seven computer methods. Frequency storage uses the frequency slice API. Done: make contract-check clean for launcher_control_panel_t1..t3; levels 1, 3, 4 and 6 pass.

Size: ~180k tokens.
Covers: launcher_control_panel_t1, launcher_control_panel_t2, launcher_control_panel_t3, launcher_computer_peripheral
Read first: spec ### Launchers: control panel, ### Launchers: computer peripheral
Java: TFaSheShiMuo#g, TFaSheShiMuo#canLaunch, TFaSheShiMuo#launch, TFaSheShiMuo#getStatus, TFaSheShiMuo#getMaxJoules, TFaSheQi#callMethod
Files: mods/icbm/src/launcher.rs, mods/icbm/hooks/src/glue/launcher.rs
