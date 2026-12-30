fn list_mod(mods: &mut Vec<NativeMod>) {
    if mods.iter().any(|m| m.id == "thaumrust_3") {
        return;
    }
    mods.push(NativeMod {
        id: "thaumrust_3".into(),
        title: "ThaumRust 3 0.1.0".into(),
        description: "Aspects, wands, research, infusion and the aura.".into(),
        keys: Vec::new(),
    });
}
