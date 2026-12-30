---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: open
priority: normal
epic: icbm-2-scaffold
---

# rustbm: railgun fires after a reload in mid-charge

Game run senE: pulse on 2 ticks, chunk reload, pulse off, 100 ticks: the target at AIM was destroyed and the bullet was spent. The Java keeps the charge out of NBT (gunChargingTicks), so no shot should follow the reload. Check the railgun's charge and redstone edge handling in the glue (sentry/railgun.rs) against the Java. Scenario: 'railgun: a reload in mid-charge loses the charge...'.
