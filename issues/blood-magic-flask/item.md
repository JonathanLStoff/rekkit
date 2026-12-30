---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: flask ingredients for Saturation and Deafness are missing

mods/blood_magic/src/flask.rs ingredient() has no "minecraft:poisonous_potato" => ("minecraft:saturation", 2) (AlchemicalWizardry.java:2637) and no "minecraft:slime_ball" => ("blood_magic:deaf", 1200) (AlchemicalWizardry.java:2673); the deaf effect is already registered. Both are guarded in the Java by potionDisable* options.
