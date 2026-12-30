use std::collections::HashMap;

use blood_magic::forge;
use mod_api::*;
use rekkit_hooks::Game;
use rekkit_hooks::bridge;
use rekkit_hooks::game::Stack;
use rekkit_hooks::machine;

use super::acts;

const FORGE: &str = "blood_magic:soul_armour_forge";

const FILLED: &str = "blood_magic:filled_socket";
const AIR: &str = "minecraft:air";
const LIGHTNING: &str = "minecraft:lightning_bolt";

const UPGRADES: [&str; 26] = [
    "blood_magic:weak_blood_shard",
    "blood_magic:demon_blood_shard",
    "blood_magic:weak_blood_orb",
    "blood_magic:apprentice_blood_orb",
    "blood_magic:magicians_blood_orb",
    "blood_magic:master_blood_orb",
    "blood_magic:archmages_blood_orb",
    "blood_magic:transcendent_blood_orb",
    "blood_magic:blood_letters_pack",
    "blood_magic:air_sigil",
    "blood_magic:sigil_of_the_blood_lamp",
    "blood_magic:divination_sigil",
    "blood_magic:harvest_goddess_sigil",
    "blood_magic:lava_sigil",
    "blood_magic:void_sigil",
    "blood_magic:water_sigil",
    "blood_magic:sigil_of_the_green_grove",
    "blood_magic:sigil_of_haste",
    "blood_magic:sigil_of_magnetism",
    "blood_magic:sigil_of_supression",
    "blood_magic:sigil_of_the_assassin",
    "blood_magic:sigil_of_the_phantom_bridge",
    "blood_magic:sigil_of_the_fast_miner",
    "blood_magic:sigil_of_the_whirlwind",
    "blood_magic:sigil_of_compression",
    "blood_magic:sigil_of_sight",
];

pub fn register(r: &mut dyn Registrar) {
    let block = r.block_key(FORGE);
    r.block_part(block, Forge);

    let socket = r.block_key(FILLED);
    let entity = r
        .block_entity_type("filled_socket")
        .blocks(&["filled_socket"])
        .build();
    if let Err(error) = r.block_entity_part(&entity, Socket) {
        log::error!("{FILLED}: {error:?}");
    }
    r.block_container(
        &socket,
        ModContainer {
            slots: 1,
            faces: std::array::from_fn(|_| Vec::new()),
            inputs: Vec::new(),
            outputs: Vec::new(),
            menu: None,
        },
    );
}

struct Forge;

#[mod_api::horizon_part]
impl BlockPart for Forge {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {

        event.click.stack.as_ref()?;
        forge_at(host, event.click.pos, event.click.player)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        forge_at(host, event.click.pos, event.click.player)
    }
}

struct Socket;

#[mod_api::horizon_part]
impl BlockPart for Socket {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let held = event.click.stack?;
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, Some(held));
        if game.is_sneaking() || game.item_slot(pos, 0).is_some() {
            return None;
        }
        let mut one = game.stack(held);
        if !UPGRADES.contains(&one.item.as_str()) {
            return None;
        }
        one.count = 1;
        let upgrade = game.engine(&one)?;
        if !game.set_item_slot(pos, 0, Some(upgrade)) {
            return None;
        }
        if !game.consume_held() {
            game.set_item_slot(pos, 0, None);
            return None;
        }
        Some(InteractionResult::Success)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.stack.is_some_and(|held| held.count() > 0) {
            return None;
        }
        let pos = event.click.pos;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        if game.is_sneaking() {
            return None;
        }
        let upgrade = game.item_slot(pos, 0)?;
        let stack = game.stack(&upgrade);
        if !game.set_item_slot(pos, 0, None) {
            return None;
        }
        game.give(&stack);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Socket {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity(&self, _: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        Some(Compound::default())
    }

    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        if machine::get::<i32>(&event.entity.nbt, "Sized").is_some() {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        machine::put(&mut event.entity.nbt, "Sized", &1i32);
        *event.reply = BlockEntityTickReply::Changed;
    }
}

fn forge_at(host: &mut dyn ServerHost, pos: [i32; 3], player: u128) -> Option<InteractionResult> {
    let mut game = Game::new(host)?.with_player(player, None);
    if game.native_block(pos) != FORGE {
        return None;
    }
    let (piece, dir) = forge::find(|rel| {
        let at = offset_by(pos, rel);
        game.native_block(at) == FILLED
    })?;
    let bound = Stack {
        item: piece.bound_id().to_owned(),
        count: 1,
        damage: 0,
        extra: None,
    };

    let mut item = game.engine(&bound)?;
    let mut upgrades = Vec::new();
    for rel in forge::sockets(piece, dir) {
        let at = offset_by(pos, rel);
        let held = game.item_slot(at, 0);
        game.set_item_slot(at, 0, None);
        game.set_block(at, AIR);
        if let Some(stack) = held {
            let id = game.item_id(stack.item());
            if UPGRADES.contains(&id.as_str()) {
                upgrades.push(id);
            }
        }
    }
    if !upgrades.is_empty() {
        let entries: HashMap<String, String> = upgrades
            .into_iter()
            .enumerate()
            .map(|(i, id)| (format!("upgrade{i}"), id))
            .collect();
        bridge::set_custom_data(&mut item, &entries, None);
    }

    let dimension = game.level.dimension_id();
    let at = [
        f64::from(pos[0]),
        f64::from(pos[1]) + 5.0,
        f64::from(pos[2]),
    ];
    let _ = game
        .host
        .summon(dimension, LIGHTNING, at, Compound::default());
    let stack = game.stack(&item);

    let [x, y, z] = pos.map(f64::from);
    acts::drop_stack(&mut game, &bridge::stack(&stack), [x, y + 1.0, z]);
    Some(InteractionResult::Success)
}

fn offset_by(pos: [i32; 3], rel: [i32; 3]) -> [i32; 3] {
    [pos[0] + rel[0], pos[1] + rel[1], pos[2] + rel[2]]
}
