---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: blood-magic-3
labels:
- key:altar-rune-tools
- mod:blood_magic
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@blood-magic-blood-2', '@blood-magic-contracts', '@blood-magic-contracts-2']
closed: 2026-12-28
---

# blood_magic: Speed, efficiency, sacrifice and self-sacrifice runes

hooks/src/glue/rune.rs (after the blood rune family ticket): speed_rune gives effect 1, efficiency_rune 2, rune_of_sacrifice 3, rune_of_self_sacrifice 4. They count as upgrade slots in the tier layout like blood runes; their multipliers come from altar-upgrades. Done: contract-check is clean for the four ids and their scenarios at their levels pass.

Size: ~90k tokens.
Covers: speed_rune, efficiency_rune, rune_of_sacrifice, rune_of_self_sacrifice
Read first: spec Runes (getRuneEffect)
Files: mods/blood_magic/hooks/src/glue/rune.rs
