fn screen_press(
    view: &NativeScreenView<'_>,
    button: i32,
    modifiers: u32,
    canceled: &mut bool,
    game: &Game<'_>,
) {
    // Guards on the open screen: only a rustpower_2 block's acts.
    let shift = modifiers & 1 != 0;
    rekkit_rustpower_2::screens::pressed(game, view.rect, view.mouse, button, shift, canceled);
}
