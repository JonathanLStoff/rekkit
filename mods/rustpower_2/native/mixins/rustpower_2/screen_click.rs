fn screen_click(block: &str, data: &[i32], at: [f32; 2], right: bool, button: &mut Option<i32>) {
    if button.is_none() && block.starts_with("rustpower_2:") {
        *button = rekkit_rustpower_2::rp2::gui::click(block, data, at, right);
    }
}
