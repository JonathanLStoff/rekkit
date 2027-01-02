---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: thaumcraft-3
---

# tooling: package_hooks.py treats --help as a mod id

scripts/package_hooks.py --help ends in a FileNotFoundError traceback for mods/--help/content, though agents are told to use <script> --help.
