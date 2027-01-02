use mod_api::*;

pub fn joined(host: &mut dyn ServerHost, event: &EntityJoinLevelEvent<'_>) {
    if event.loaded_from_disk
        || !matches!(event.kind, "minecraft:arrow" | "minecraft:spectral_arrow")
    {
        return;
    }
    let Some(arrow) = host.entity(event.entity) else {
        return;
    };
    let Some(nbt) = arrow.nbt(host) else {
        return;
    };
    let Some(Tag::Compound(weapon)) = nbt.get(&"weapon".into()) else {
        return;
    };
    let Some(Tag::String(id)) = weapon.get(&"id".into()) else {
        return;
    };
    let id = id.to_string_lossy();
    let damage = id
        .strip_prefix("thermal_foundation:")
        .and_then(|item| item.strip_suffix("_bow"))
        .and_then(tf::tools::arrow_damage);
    let Some(damage) = damage else {
        return;
    };
    let mut change = Compound::default();
    change.insert("damage".into(), Tag::Double(damage.to_bits()));
    if let Some(Tag::List(axes)) = nbt.get(&"Motion".into()) {
        let scaled = axes
            .iter()
            .map(|axis| match axis {
                Tag::Double(bits) => {
                    Tag::Double((f64::from_bits(*bits) * tf::tools::ARROW_SPEED).to_bits())
                }
                other => other.clone(),
            })
            .collect();
        change.insert("Motion".into(), Tag::List(scaled));
    }
    arrow.merge_nbt(host, change);
}
