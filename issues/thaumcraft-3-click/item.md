---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-4
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: does a click on a warded jar wobble it? Spec and contract say yes, the Java no

BlockJar#a:136-186: sound and wobble are inside `if (te instanceof TileJarBrain)`; for a TileJarFillable the click only returns true. The spec section 'Warded Jar block entity', the ticket and the notes of warded_jar.json say an empty hand wobbles it. Built as the ticket says. If the Java decides: remove WOBBLES and the sound from glue/blocks/warded_jar.rs (keep `clicked` answering true) and its tick line in lib.rs, and correct spec and notes.

## Resolution

### 2026-12-28T21:15:18Z · @conductor

In ticket tc3-java-screens.
