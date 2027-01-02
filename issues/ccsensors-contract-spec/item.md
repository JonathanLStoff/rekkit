---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: ccsensors-3-code
---

# ccrustsensors: contract and spec say a blank transmitter card goes into a sensor, the Java refuses it

BlockSensor:119 needs a damage above 0 before it puts a transmitter card into a sensor, and SlotComputerSensor:18 refuses the blank card in the screen too; spec 2.2.1 says 'never a blank one', while spec 3.2 and blank_transmitter_card.json say it goes in with 'Channel Frequency set to:0.0'. The code follows the Java, so the L4 scenario 'a blank card in a sensor says channel 0.0' will fail until the contract (its use text, attribute and scenario) and spec 3.2 are corrected. If a person wants the spec's version instead, drop `channel > 0 &&` from the sensor arm of click().
