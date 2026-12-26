fn list_mod(mods: &mut Vec<NativeMod>) {
    if mods.iter().any(|m| m.id == "rustpower_2") {
        return;
    }
    mods.push(NativeMod {
        id: "rustpower_2".into(),
        title: "RustPower 2 0.1.0".into(),
        description: "RustPower 2: wiring, logic gates, pneumatic tubes, frames, blutricity, microblocks, and 6502 control.".into(),
        keys: Vec::new(),
    });
}
