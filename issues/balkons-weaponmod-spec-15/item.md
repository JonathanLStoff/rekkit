---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: balkons-weaponmod-2-2
---

# balkons_weaponmod: spec line 472 on the sprinting push

It says a sprinting player adds 0.25 * k up first. The Java then adds 0.4 and caps the total at 0.4, so the sprint adds no height. Correction: 'pushes it by k away from the attacker and 0.4 up, the upward speed capped at 0.4, so the sprint part's lift never shows'.
