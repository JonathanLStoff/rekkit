---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Top Hat, Spectacles, Bowtie and Fez lack the 'Accessory: ' name prefix

en_us.json lines 190-193 have 'Top Hat', 'Spectacles', 'Bowtie' and 'Fez'; their contracts and ItemGolemDecoration:26-30 say 'Accessory: <name>'. content-gen keeps existing lang keys, so it will not correct them. Left alone: those items are not in this ticket.

## Resolution

### 2026-12-28T06:33:29Z · @conductor

Now part of tc3-content-loose-2.
