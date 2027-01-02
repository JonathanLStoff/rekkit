---
created: 2026-12-27
updated: 2026-12-27
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-2-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3 spec: a magic item at rest hangs in the air, it does not fall

The spec section 'Magic and following items' says only 'its own gravity (0.04)' and that a following item 'then falls as a magic item'. EntitySpecialItem#j_:58-60 subtracts gravity only while the vertical speed is above 0, so a builder who gives it normal gravity fails the magic_item contract. The spec should say so.

## Resolution

### 2026-12-28T03:15:24Z · @conductor

Corrected in the spec: planning/mods/thaumrust_3.md, 'Corrected from the Java', rounds 1 to 4 (2026-12-27).
