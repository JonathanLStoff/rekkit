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

# thaumrust_3: hooks crate fails clippy -D warnings

cargo clippy --manifest-path mods/thaumrust_3/hooks/Cargo.toml --all-targets -- -D warnings reports 88 errors in the lib (65 in the lib test), none in render_flux_goo.rs or lib.rs. Seen among them: a collapsible if around self.glows and RAY_TEXTURE, AspectIcon::draw never used (glue/client/aspect_icon.rs:49), Side::tint_index never read (glue/client/particle_bore.rs:197).

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
