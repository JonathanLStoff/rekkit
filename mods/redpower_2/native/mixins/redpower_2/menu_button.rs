fn menu_button(pos: [i32; 3], entity: &mut ModBlockEntity, id: i32) {
    use rekkit_redpower_2::rp2::machine::project_table::{BLOCK_ID, pressed_by};
    let _ = pos;
    if entity.id == BLOCK_ID
        && let Some(player) = pressed_by(id)
    {
        rekkit_redpower_2::table::ask_many(entity, player);
    } else if entity.id.starts_with("redpower_2:") {
        rekkit_redpower_2::screens::button(entity, id);
    }
}
