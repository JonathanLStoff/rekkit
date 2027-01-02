---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
---

# All-repos Mission Control Sheet

## Description

Extend the existing rekkit webhook Sheet to cover rekkit, OrbitX, SharkOS, syrup, is-my-home-secure and JobApplier, using Apps Script, GitHub Actions and issuectl.

## Acceptance Criteria

- [ ] One row per repo: top open tickets, active agent runs, last main SHA and CI status
- [ ] Each repo updates its row through the webhook, and each row shows when it was last updated
- [ ] The webhook rejects requests without the shared secret
- [ ] The existing rekkit reporting keeps working
- [ ] The Sheet stays private, since it includes private repos
