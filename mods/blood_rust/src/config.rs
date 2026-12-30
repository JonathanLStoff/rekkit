use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DEFAULT_COLOR_LIST: &str = "100,f; 80,7; 60,e; 40,6; 25,c; 10,4";

pub const LOCKDOWN_ALTAR: bool = false;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub color_list: String,

    pub standard_binding_agent_chance: i32,
    pub mundane_power_catalyst_chance: i32,
    pub average_power_catalyst_chance: i32,
    pub greater_power_catalyst_chance: i32,
    pub mundane_lengthening_catalyst_chance: i32,
    pub average_lengthening_catalyst_chance: i32,
    pub greater_lengthening_catalyst_chance: i32,

    pub potion_id_drowning: i32,
    pub potion_id_boost: i32,
    pub potion_id_proj_prot: i32,
    pub potion_id_inhibit: i32,
    pub potion_id_flight: i32,
    pub potion_id_reciprocation: i32,
    pub potion_id_flame_cloak: i32,
    pub potion_id_ice_cloak: i32,
    pub potion_id_heavy_heart: i32,
    pub potion_id_fire_fuse: i32,
    pub potion_id_planar_binding: i32,
    pub potion_id_soul_fray: i32,
    pub potion_id_soul_harden: i32,
    pub potion_id_deaf: i32,
    pub potion_id_feather_fall: i32,
    pub potion_id_demon_cloak: i32,
    pub potion_id_amphibian: i32,

    pub meteor_max_chance: i32,
    pub do_meteors_destroy_blocks: bool,
    pub diamond_meteor: Vec<String>,
    pub diamond_meteor_radius: i32,
    pub stone_block_meteor: Vec<String>,
    pub stone_meteor_radius: i32,
    pub iron_block_meteor: Vec<String>,
    pub iron_block_meteor_radius: i32,
    pub nether_star_meteor: Vec<String>,
    pub nether_star_meteor_radius: i32,

    pub allowed_crushed_ores: Vec<String>,

    pub i_dont_like_fun: bool,
    pub respawn_with_debuff: bool,
    pub cause_hunger_with_regen: bool,
    pub cause_hunger_chat_message: bool,
    pub disable_bound_tools_right_click: bool,

    pub use_fancy_bound_armour: bool,

    pub ritual_blacklist: BTreeMap<String, bool>,

    pub weak_ritual_blacklist: BTreeMap<String, bool>,

    pub alchemy_potion_blacklist: BTreeMap<String, bool>,
    pub teleposer_blacklist: TeleposerBlacklist,

    pub building_grid_delay: i32,
    pub road_grid_delay: i32,
    pub demon_hoard_delay: i32,
    pub demon_road_chance: f32,
    pub demon_house_chance: f32,
    pub demon_portal_chance: f32,
    pub demon_hoard_chance: f32,
    pub portal_tick_rate: f32,
    pub can_road_go_down: bool,
    pub tunnel_if_obstructed: bool,
    pub create_bridge_in_air_if_obstructed: bool,
    pub demon_grid_space_limit: i32,
    pub demon_hoard_limit: i32,
    pub is_demon_ritual_creative_only: bool,

    pub sigil_air_cost: i32,
    pub sigil_blood_light_cost: i32,
    pub sigil_harvest_cost: i32,
    pub sigil_lava_cost: i32,
    pub sigil_elemental_affinity_cost: i32,
    pub sigil_ender_severance_cost: i32,
    pub sigil_growth_cost: i32,
    pub sigil_haste_cost: i32,
    pub sigil_magnetism_cost: i32,
    pub sigil_suppression_cost: i32,
    pub sigil_bridge_cost: i32,
    pub sigil_fast_miner_cost: i32,
    pub sigil_whirlwind_cost: i32,
    pub sigil_compress_cost: i32,
    pub sigil_void_cost: i32,
    pub sigil_water_cost: i32,

    pub weak_ritual_cost_night: i32,
    pub weak_ritual_cost_resistance: i32,
    pub weak_ritual_cost_thunderstorm: i32,
    pub weak_ritual_cost_zombie: i32,

    pub alchemy_hud_x_offset: i32,
    pub alchemy_hud_y_offset: i32,
    pub lp_hud_x_offset: i32,
    pub lp_hud_y_offset: i32,
    pub display_ritual_animation: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeleposerBlacklist {
    pub blacklist: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        let meteor = |pairs: &[(&str, &str)]| -> Vec<String> {
            pairs
                .iter()
                .flat_map(|(ore, w)| [ore.to_string(), w.to_string()])
                .collect()
        };
        Self {
            color_list: DEFAULT_COLOR_LIST.into(),
            standard_binding_agent_chance: 30,
            mundane_power_catalyst_chance: 20,
            average_power_catalyst_chance: 10,
            greater_power_catalyst_chance: 5,
            mundane_lengthening_catalyst_chance: 20,
            average_lengthening_catalyst_chance: 10,
            greater_lengthening_catalyst_chance: 5,
            potion_id_drowning: 100,
            potion_id_boost: 101,
            potion_id_proj_prot: 102,
            potion_id_inhibit: 103,
            potion_id_flight: 104,
            potion_id_reciprocation: 105,
            potion_id_flame_cloak: 106,
            potion_id_ice_cloak: 107,
            potion_id_heavy_heart: 108,
            potion_id_fire_fuse: 109,
            potion_id_planar_binding: 110,
            potion_id_soul_fray: 111,
            potion_id_soul_harden: 112,
            potion_id_deaf: 113,
            potion_id_feather_fall: 114,
            potion_id_demon_cloak: 115,
            potion_id_amphibian: 116,
            meteor_max_chance: 1000,
            do_meteors_destroy_blocks: true,
            diamond_meteor: meteor(&[
                ("oreDiamond", "100"),
                ("oreEmerald", "75"),
                ("oreCinnabar", "200"),
                ("oreAmber", "200"),
            ]),
            diamond_meteor_radius: 5,
            stone_block_meteor: meteor(&[
                ("oreCoal", "150"),
                ("oreApatite", "50"),
                ("oreIron", "50"),
            ]),
            stone_meteor_radius: 16,
            iron_block_meteor: meteor(&[
                ("oreIron", "400"),
                ("oreGold", "30"),
                ("oreCopper", "200"),
                ("oreTin", "140"),
                ("oreSilver", "70"),
                ("oreLead", "80"),
                ("oreLapis", "60"),
                ("oreRedstone", "100"),
            ]),
            iron_block_meteor_radius: 7,
            nether_star_meteor: meteor(&[
                ("oreDiamond", "150"),
                ("oreEmerald", "100"),
                ("oreQuartz", "250"),
                ("oreSunstone", "5"),
                ("oreMoonstone", "50"),
                ("oreIridium", "5"),
                ("oreCertusQuartz", "150"),
            ]),
            nether_star_meteor_radius: 3,
            allowed_crushed_ores: ["iron", "gold", "copper", "tin", "lead", "silver", "osmium"]
                .map(String::from)
                .into(),
            i_dont_like_fun: false,
            respawn_with_debuff: true,
            cause_hunger_with_regen: true,
            cause_hunger_chat_message: true,
            disable_bound_tools_right_click: false,
            use_fancy_bound_armour: true,
            ritual_blacklist: crate::ritual::REGISTRY
                .iter()
                .map(|e| (crate::ritual::ritual_name(e.key).to_owned(), false))
                .collect(),
            weak_ritual_blacklist: ["Night", "Resistance", "Thunderstorm", "Zombie"]
                .map(|name| (name.to_owned(), false))
                .into(),
            alchemy_potion_blacklist: BTreeMap::new(),
            teleposer_blacklist: TeleposerBlacklist::default(),
            building_grid_delay: 25,
            road_grid_delay: 10,
            demon_hoard_delay: 40,
            demon_road_chance: 0.3,
            demon_house_chance: 0.6,
            demon_portal_chance: 0.5,
            demon_hoard_chance: 0.8,
            portal_tick_rate: 0.1,
            can_road_go_down: true,
            tunnel_if_obstructed: false,
            create_bridge_in_air_if_obstructed: false,
            demon_grid_space_limit: 100,
            demon_hoard_limit: 100,
            is_demon_ritual_creative_only: false,
            sigil_air_cost: 50,
            sigil_blood_light_cost: 10,
            sigil_harvest_cost: 500,
            sigil_lava_cost: 1000,
            sigil_elemental_affinity_cost: 200,
            sigil_ender_severance_cost: 200,
            sigil_growth_cost: 150,
            sigil_haste_cost: 250,
            sigil_magnetism_cost: 50,
            sigil_suppression_cost: 400,
            sigil_bridge_cost: 100,
            sigil_fast_miner_cost: 100,
            sigil_whirlwind_cost: 250,
            sigil_compress_cost: 200,
            sigil_void_cost: 50,
            sigil_water_cost: 100,
            weak_ritual_cost_night: 5000,
            weak_ritual_cost_resistance: 5000,
            weak_ritual_cost_thunderstorm: 5000,
            weak_ritual_cost_zombie: 5000,
            alchemy_hud_x_offset: 50,
            alchemy_hud_y_offset: 2,
            lp_hud_x_offset: 12,
            lp_hud_y_offset: 75,
            display_ritual_animation: true,
        }
    }
}

impl Config {
    pub fn default_text() -> String {
        let options = toml::to_string(&Self::default()).expect("the default options are TOML");
        format!(
            "# Blood Rust's options. A saved change counts within a second or two.\n\n{options}"
        )
    }

    pub fn parse(text: &str) -> Result<(Self, Vec<String>), Box<dyn std::error::Error>> {
        let file: serde_json::Map<String, serde_json::Value> = toml::from_str(text)?;
        let mut merged = serde_json::to_value(Self::default())?
            .as_object()
            .cloned()
            .unwrap_or_default();
        let mut rejected = Vec::new();
        for (key, value) in file {
            let mut trial = merged.clone();
            trial.insert(key.clone(), value);
            if serde_json::from_value::<Self>(serde_json::Value::Object(trial.clone())).is_ok() {
                merged = trial;
            } else {
                rejected.push(key);
            }
        }
        let options = serde_json::from_value(serde_json::Value::Object(merged))?;
        Ok((options, rejected))
    }
}
