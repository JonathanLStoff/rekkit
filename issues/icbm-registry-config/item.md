---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:registry-content-recipes
- mod:icbm
- role:content-author
- step:3
- ticket
blocked_by: ['@icbm-contracts-contraption', '@icbm-contracts-contraption-2']
---

# rustbm: Registry: config defaults and every crafting recipe

Write gen_registry.py and the content JSON: every row of the Recipes table with its id (rcp-...), oredict names mapped to c: tags, vanilla ingredients mapped to minecraft ids (the unsure ones resolved from their use), config keys with their defaults and the RecipeHelper toggles. Done: each recipe id present once; contract-check clean for the recipe outputs.

Size: ~180k tokens.
Covers: sulfur_ore, glass_pressure_plate, glass_button, camouflage, proximity_detector, spikes, poison_spikes, flammable_spikes, launcher_platform_t1, launcher_platform_t2, launcher_platform_t3, launcher_control_panel_t1, launcher_control_panel_t2, launcher_control_panel_t3, launcher_support_frame_t1, launcher_support_frame_t2, launcher_support_frame_t3, radar_station, emp_tower, cruise_launcher, missile_coordinator, condensed_explosives, shrapnel_explosives, incendiary_explosives, chemical_explosives, anvil_explosives, repulsive_explosives, attractive_explosives, fragmentation_explosives, contagious_explosives, sonic_explosives, breaching_explosives, rejuvenation_explosives, thermobaric_explosives, nuclear_explosives, emp_explosives, exothermic_explosives, endothermic_explosives, anti_gravitational_explosives, ender_explosives, hypersonic_explosives, antimatter_explosives, red_matter_explosives, gun_turret, railgun, turret_platform, sulfur, poison_powder, antidote, radar_gun, remote_detonator, defuser, laser_designator, tracker, signal_disrupter, rocket_launcher, bullet_shell, bullet, railgun_bullet, antimatter_bullet, condensed_missile, shrapnel_missile, incendiary_missile, chemical_missile, anvil_missile, repulsive_missile, attractive_missile, fragmentation_missile, contagious_missile, sonic_missile, breaching_missile, rejuvenation_missile, thermobaric_missile, nuclear_missile, emp_missile, exothermic_missile, endothermic_missile, anti_gravitational_missile, ender_missile, hypersonic_missile, antimatter_missile, red_matter_missile, missile_module, homing_missile, cluster_missile, nuclear_cluster_missile, anti_ballistic_missile, condensed_grenade, shrapnel_grenade, incendiary_grenade, chemical_grenade, anvil_grenade, repulsive_grenade, attractive_grenade, condensed_minecart, shrapnel_minecart, incendiary_minecart, chemical_minecart, anvil_minecart, repulsive_minecart, attractive_minecart, fragmentation_minecart, contagious_minecart, sonic_minecart, breaching_minecart, rejuvenation_minecart, thermobaric_minecart, config_keys
Read first: spec Registry: config keys, Registry: recipes, Registry: block ids and metas
Java: ZhuYao#init, ZhuYaoWanYi#load, ZhuYaoZhaPin#load, RustBMSentry#init
Files: mods/icbm/gen_registry.py, mods/icbm/content/registry_recipes.json, mods/icbm/content/registry_config.json
