fn tooltip(stack: &ItemStack, lines: &mut Vec<(Text, u32)>) {
    if !stack.item.starts_with("rustpower_2:") {
        return;
    }
    match stack.item.as_ref() {
        "rustpower_2:voltmeter" => {
            lines.push((
                Text::literal("Measures Blutricity voltage and charge"),
                0xAAAAAA,
            ));
        }
        "rustpower_2:canvas_bag" => {
            lines.push((
                Text::literal("27-slot portable canvas storage bag"),
                0xAAAAAA,
            ));
        }
        "rustpower_2:battery_powered" => {
            lines.push((
                Text::literal("Stored Energy: 1000 / 1000 EU (100V)"),
                0x55FF55,
            ));
        }
        "rustpower_2:battery_empty" => {
            lines.push((Text::literal("Stored Energy: 0 / 1000 EU"), 0x888888));
        }
        "rustpower_2:wood_sickle"
        | "rustpower_2:stone_sickle"
        | "rustpower_2:iron_sickle"
        | "rustpower_2:diamond_sickle"
        | "rustpower_2:gold_sickle"
        | "rustpower_2:ruby_sickle"
        | "rustpower_2:green_sapphire_sickle"
        | "rustpower_2:sapphire_sickle" => {
            lines.push((
                Text::literal("Reaps crops and leaves in a 3x3x3 area"),
                0xAAAAAA,
            ));
        }
        "rustpower_2:athame" => {
            lines.push((Text::literal("+25 Damage vs Endermen"), 0xFFAA00));
        }
        "rustpower_2:plan" => {
            for line in rekkit_rustpower_2::table::lines(stack) {
                lines.push((Text::literal(line), 0xAAAAAA));
            }
        }
        _ => {}
    }
}
