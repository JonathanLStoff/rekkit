---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: right-clicking a warded jar must not wobble or ring; hitting a jar must wobble it

Owner: hook-engineer. Severity: low. Port: mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs:72-93 tilts the warded jar and plays the jar sound on a right click. Java: BlockJar#a:136-185 does both only for a TileJarBrain; a warded jar just takes the click. The wobble of a warded jar comes from BlockJar#addBlockHitEffects:90-124: while a player hits (left-clicks) either kind of jar and it stands still (both wobbles 0), it tilts by 5 on the side hit, without a sound. The port has no such hook in warded_jar.rs or brain_jar.rs. Fix: drop the wobble and sound from the warded jar's right click but keep returning Success, and tilt both jars on a hit when they are still. The outline line 'Right-click with an empty hand only wobbles it' (spec section Warded Jar block entity) is not a port rule and contradicts the Java: correct it too.

## Resolution

### 2026-12-28T21:20:34Z · @conductor

In ticket tc3-jar-weather.
