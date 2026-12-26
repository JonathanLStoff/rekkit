fn update_tag(entity: &ModBlockEntity, tag: &mut Option<Compound>) {
    if tag.is_none() && entity.id.starts_with("rustpower_2:") {
        *tag = rekkit_rustpower_2::pointers::sent(entity)
            .or_else(|| rekkit_rustpower_2::tubes::sent(entity))
            .or_else(|| rekkit_rustpower_2::pipes::sent(entity));
    }
}
