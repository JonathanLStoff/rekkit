fn attack_entity(entity: i32, game: &mut Game<'_>) {
    if game.native_on("rustpower_2") {
        let athame = game
            .held()
            .is_some_and(|s| s.item.as_ref() == "rustpower_2:athame");
        rekkit_rustpower_2::tools::strike(athame.then_some(entity));
    }
}
