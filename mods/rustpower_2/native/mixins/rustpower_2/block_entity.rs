fn block_entity(block: &str, entity: &mut Option<(String, Compound)>) {
    if entity.is_some() || !block.starts_with("rustpower_2:") {
        return;
    }
    if matches!(
        block,
        "rustpower_2:ore_ruby"
            | "rustpower_2:ore_green_sapphire"
            | "rustpower_2:ore_sapphire"
            | "rustpower_2:ore_silver"
            | "rustpower_2:ore_tin"
            | "rustpower_2:ore_tungsten"
            | "rustpower_2:ore_nikolite"
            | "rustpower_2:block_ruby"
            | "rustpower_2:block_green_sapphire"
            | "rustpower_2:block_sapphire"
            | "rustpower_2:block_silver"
            | "rustpower_2:block_tin"
            | "rustpower_2:marble"
            | "rustpower_2:basalt"
            | "rustpower_2:marble_brick"
            | "rustpower_2:basalt_cobblestone"
            | "rustpower_2:basalt_brick"
            | "rustpower_2:basalt_chiseled"
            | "rustpower_2:basalt_paver"
            | "rustpower_2:indigo_flower"
            | "rustpower_2:rubber_leaves"
            | "rustpower_2:rubber_log"
            | "rustpower_2:lamp"
    ) {
        return;
    }
    let mut nbt = Compound::default();
    nbt.insert("facing".into(), horizon_world::nbt::Tag::String("2".into()));
    nbt.insert("charge".into(), horizon_world::nbt::Tag::Int(0));
    nbt.insert("voltage".into(), horizon_world::nbt::Tag::Int(0));
    nbt.insert("interval".into(), horizon_world::nbt::Tag::Int(40));
    nbt.insert("count".into(), horizon_world::nbt::Tag::Int(0));
    nbt.insert("max_count".into(), horizon_world::nbt::Tag::Int(10));
    *entity = Some((block.to_string(), nbt));
}
