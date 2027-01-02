---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_rust: compile, format and lint the hooks crate after the acts/potions edits

BLOCKS the mod's next build. Files: hooks/src/glue/{acts,effects,ritual,projectile,meteor}.rs, hooks/src/lib.rs. Run make hooks-cargo MOD=blood_rust CMD=fmt, then CMD="clippy --all-targets -- -D warnings", fix errors, then make contract-check and make check-mods MOD=blood_rust. No Java needed.
