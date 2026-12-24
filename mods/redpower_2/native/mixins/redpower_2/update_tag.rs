fn update_tag(entity: &ModBlockEntity, tag: &mut Option<Compound>) {
    if tag.is_none() && entity.id.starts_with("redpower_2:") {
        *tag = rekkit_redpower_2::pointers::sent(entity)
            .or_else(|| rekkit_redpower_2::tubes::sent(entity))
            .or_else(|| rekkit_redpower_2::pipes::sent(entity));
    }
}
