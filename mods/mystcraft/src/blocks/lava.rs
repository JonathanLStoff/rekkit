pub const BASALT_ROLL: u32 = 200;
pub const STILL: &str = "mystcraft:lavastill";
pub const FLOWING: &str = "mystcraft:lavaflow";
pub const BASALT: &str = "minecraft:basalt";

pub fn turns_to_basalt(roll: u32) -> bool {
    roll == 0
}
