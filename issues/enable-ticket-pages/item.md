---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
---

# Get the ticket board deploying to GitHub Pages

## Description

The "Deploy ticket board (GitHub Pages)" workflow builds, then fails with a 404: "Ensure GitHub Pages has been enabled".

Human step: repo Settings > Pages > Source: GitHub Actions.

## Acceptance Criteria

- [ ] Pages is enabled with GitHub Actions as its source
- [ ] The deploy workflow passes on main
- [ ] The board opens at its public URL and holds nothing private
