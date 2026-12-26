fn draw_bounds(
    game: &Game<'_>,
    pos: [i32; 3],
    block: &str,
    entity: &ModBlockEntity,
    bounds: &mut [f32; 6],
) {
    if block.starts_with("rustpower_2:") {
        let front = game.native_block_property(pos, "facing");
        let front = front.as_deref().unwrap_or("up");
        if let Some(reach) = rekkit_rustpower_2::pipes::reach(entity, front) {
            *bounds = reach;
        }
    }
}
