---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: advanced-machines-2-2
---

# package_hooks.py still writes horizon and mixins commit pins

The [native] table it generates in target/package/<id>/horizon-mod.toml has game = "26.4.1" and also horizon = and mixins = SHAs, which the lead's rule forbids. The committed manifest has none.
