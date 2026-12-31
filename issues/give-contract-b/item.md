---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: open
priority: normal
epic: thaumcraft-3-4
---

# Give contract_b files a format and covers check of their own

The checks a contract B writer is told to run (cargo test, e2e-gen, e2e dry-run) showed nothing about the new contract_b files, and contract_check.py --contract planning/mods/thaumrust_3.contract_b stops with 'the outline is missing'. A bad step or a wrong covers text would only show at the compare or in play.
