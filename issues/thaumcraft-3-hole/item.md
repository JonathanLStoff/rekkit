---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: Hole needs a public age

src/portable_hole.rs keeps Hole.countdown private; render_starfield.rs reads it from the serialized form to send it to clients. A `pub fn age(&self) -> u16` would replace that helper. A unit test guards the field's name until then.

## Resolution

### 2026-12-28T07:35:05Z · @conductor

In the ticket it-portable-hole.
