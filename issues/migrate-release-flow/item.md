---
created: 2026-11-19
updated: 2026-11-19
type: task
status: open
priority: normal
epic: horizon-api-migration
---

# Rework the release and packaging flow to a single .hmod

## Description

Update .agents/release.md, release-clerk, .github/workflows/release-mods.yml, version-sync and the Makefile for one .hmod per mod with horizon-mod.toml as the only version source. Drop .hnmod and horizon-registry.toml if unused. No push or release (human).
