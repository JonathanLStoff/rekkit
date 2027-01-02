---
created: 2026-12-29
updated: 2026-12-29
type: feature
status: open
priority: normal
epic: acceptably-dirty-gold
---

# block_entities tickets need 'after' keys

make fleet-tickets CHECK=1: block_entities-state, -calls, -sensor-hooks, -controller-hooks and the screens and peripheral tickets edit lib.rs without order after blocks-scaffold. Each ticket building remote_sensor or sensor_controller needs after blocks-tests-blocks-a and -b. Their features (controller_peripheral, packets, block_screens, sensornet_screen, lua_files) need A and B contract tickets. block_entities-screen-art needs after blocks-scaffold. block_entities-state should be after items-cards-logic, whose card table it uses.
