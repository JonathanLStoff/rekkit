fn screen_tooltip(block: &str, data: &[i32], at: [f32; 2], lines: &mut Vec<String>) {
    if block != "rustpower_2:battery_box" {
        return;
    }
    if at[0] >= 60.0 && at[0] <= 114.0 && at[1] >= 20.0 && at[1] <= 73.0 {
        let charge = data.first().copied().unwrap_or(0);
        let stored = data.get(2).copied().unwrap_or(0);
        lines.push(format!("Stored: {stored} / 6000"));
        lines.push(format!("Voltage: {}.{} V", charge / 10, charge % 10));
    }
}
