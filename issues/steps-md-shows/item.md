---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: normal
epic: openblocks-2-scaffold
closed: 2026-12-29
closed_by: conductor
---

# steps.md shows use_item true in the sneaking example, but harness.md line 87 says use_item takes seconds

planning/mods/openblocks.steps.md line 24 writes {use_item: true}; planning/harness.md line 87 says {use_item: seconds}. The contracts use 0.5 seconds; the sneaking example should show a number.

## Resolution

### 2026-12-30T01:14:15Z · @conductor

`true` is right: e2e_probes.py line 762 sends one click for it, and a number holds the button (repeated clicks). The steps page now says so; the sponge stick files were set back to true.
