fn incoming_damage(entity: i32, kind: &str, damage_type: &str, amount: &mut f32) {
    // Only a blow `attack_entity` saw struck with a rustpower_2:athame.
    if damage_type == "minecraft:player_attack" && rekkit_rustpower_2::tools::struck(entity) {
        *amount = rekkit_rustpower_2::rp2::items::athame::against(kind, *amount);
    }
}
