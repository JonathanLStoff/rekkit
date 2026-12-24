fn attack_entity(entity: i32, game: &mut Game<'_>) {
    if game.native_on("redpower_2") {
        let athame = game
            .held()
            .is_some_and(|s| s.item.as_ref() == "redpower_2:athame");
        rekkit_redpower_2::tools::strike(athame.then_some(entity));
    }
}
