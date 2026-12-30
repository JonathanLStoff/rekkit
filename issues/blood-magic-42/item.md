---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: open
priority: normal
epic: blood-magic-3
---

# blood_magic: 42 options in the config file are not read by any code

Config fields nothing reads: ritual_blacklist, weak_ritual_blacklist, alchemy_potion_blacklist, i_dont_like_fun, cause_hunger_with_regen, cause_hunger_chat_message, disable_bound_tools_right_click, use_fancy_bound_armour, color_list, the 7 dungeon loot chances, the 17 potion ids, tunnel_if_obstructed, create_bridge_in_air_if_obstructed, demon_hoard_limit, is_demon_ritual_creative_only, the 4 HUD offsets, display_ritual_animation. They were already unread; the written file now shows them to players.
