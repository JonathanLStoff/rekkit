//! The trophy in the world and in an item (`BlockTrophy`, `TileEntityTrophy`, `ItemTrophyBlock`).
//! What a click does is in the five `trophy_behaviour_*`, how it looks in `trophy_draw`.

use mod_api::*;
use ox::base::facing::towards_player;
use ox::decor::trophy::{COOLDOWN, ENTITY, KIND, State};
use ox::decor::trophy_kinds::{Behaviour, Trophy};
use rekkit_hooks::game::Game;

use super::{
    trophy_behaviour_creeper_skeleton as creeper_skeleton, trophy_behaviour_drop as drop,
    trophy_behaviour_enderman as enderman, trophy_behaviour_fire_potions as fire_potions,
    trophy_behaviour_world_placement as world_placement,
};

pub const TROPHY: &str = "openblocks:trophy";

const FACING: &str = "facing";
const CUSTOM_DATA: &str = "minecraft:custom_data";

pub fn register(r: &mut dyn Registrar, _ctx: &RegistrationContext) {
    let item = r.item_key(TROPHY);
    r.item_part(item, Named);
    let entity = r.block_entity_type("trophy").blocks(&["trophy"]).build();
    if let Err(error) = r.block_entity_part(&entity, Block) {
        log::error!("{TROPHY}: {error:?}");
    }
}

/// The kind a stack is of; None for a plain one, which is no mob's.
pub fn kind_of(stack: &ItemStack) -> Option<Trophy> {
    Trophy::named(&entity(&item_data(stack)?)?)
}

fn entity(data: &Compound) -> Option<String> {
    match data.get(&ENTITY.into())? {
        Tag::String(name) => name.to_string().ok(),
        _ => None,
    }
}

/// A trophy of `kind`, with the cooldown of the block it was.
pub fn stack_of(host: &dyn Host, kind: Trophy, cooldown: Option<i32>) -> Option<ItemStack> {
    let item = host.item_key(&Identifier::parse(TROPHY).ok()?)?;
    let mut stack = ItemStack::new(item, 1)?;
    write_item(&mut stack, kind, cooldown);
    Some(stack)
}

fn item_data(stack: &ItemStack) -> Option<Compound> {
    match stack.components()?.as_nbt().get(&CUSTOM_DATA.into()) {
        Some(Tag::Compound(data)) => Some(data.clone()),
        _ => None,
    }
}

fn write_item(stack: &mut ItemStack, kind: Trophy, cooldown: Option<i32>) {
    let mut data = Compound::default();
    data.insert(ENTITY.into(), Tag::String(kind.name().into()));
    if let Some(cooldown) = cooldown {
        data.insert(COOLDOWN.into(), Tag::Int(cooldown));
    }
    let mut patch = Compound::default();
    patch.insert(CUSTOM_DATA.into(), Tag::Compound(data));
    if let Err(error) = stack.apply_components(&patch) {
        log::error!("a {} trophy could not be made: {error:?}", kind.name());
    }
}

fn number(data: &Compound, name: &str) -> Option<i32> {
    match data.get(&name.into())? {
        Tag::Byte(number) => Some((*number).into()),
        Tag::Short(number) => Some((*number).into()),
        Tag::Int(number) => Some(*number),
        _ => None,
    }
}

/// Whether a client has been told what it is.
pub fn is_known(data: &Compound) -> bool {
    data.contains_key(&KIND.into())
}

pub fn read(data: &Compound) -> State {
    State::read(number(data, KIND), number(data, COOLDOWN))
}

fn write(data: &mut Compound, state: State) {
    data.insert(KIND.into(), Tag::Int(state.kind.number()));
    data.insert(COOLDOWN.into(), Tag::Int(state.cooldown));
}

/// The loot table copies the block's own data; an item has the name of its kind instead.
pub fn block_drops(level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) {
    if level.state_block(event.state) != Some(TROPHY) {
        return;
    }
    for drop in event.drops.iter_mut() {
        let data = item_data(&drop.stack).filter(|data| data.contains_key(&KIND.into()));
        if let Some(data) = data {
            let State { kind, cooldown } = read(&data);
            write_item(&mut drop.stack, kind, Some(cooldown));
        }
    }
}

struct Block;

#[mod_api::horizon_part]
impl BlockPart for Block {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = towards_player(event.context.yaw);
        Some(event.state.with(&level.block_states(), FACING, facing).ok())
    }

    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        let data = event.stack.and_then(item_data).unwrap_or_default();
        let state = State::placed(entity(&data).as_deref(), number(&data, COOLDOWN));
        let mut game = Game::at(host, event.level);
        game.native_with_mod_block_entity(event.pos, |entity| write(&mut entity.nbt, state));
        game.sync(event.pos);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        // The original has no off hand.
        if event.click.hand != Hand::Main {
            return None;
        }
        let player = host.player(event.click.player)?;
        let mut game = Game::new(host)?.with_player(event.click.player, None);
        let pos = event.click.pos;
        let state = game.native_with_mod_block_entity(pos, |entity| read(&entity.nbt))?;
        speak(&mut game, state.kind, pos);
        if state.ready() {
            match state.kind.behaviour() {
                Behaviour::None => {}
                Behaviour::Drop => drop::act(&mut game, state.kind, player),
                Behaviour::CreeperSkeleton => {
                    creeper_skeleton::act(&mut game, state.kind, pos, player);
                }
                Behaviour::FirePotions => fire_potions::act(&mut game, state.kind, player),
                Behaviour::WorldPlacement => {
                    world_placement::act(&mut game, state.kind, pos, player);
                }
                Behaviour::Enderman => enderman::act(&mut game, pos, player),
            }
            let cooldown = state.kind.cooldown();
            game.native_with_mod_block_entity(pos, |entity| {
                write(&mut entity.nbt, State { cooldown, ..state });
            });
        }
        Some(InteractionResult::Success)
    }

    fn clone_item_stack(
        &self,
        host: &dyn Host,
        event: &mut CloneItemStackEvent<'_>,
    ) -> Option<ItemStack> {
        let BlockPos { x, y, z } = event.pos;
        let level = host.level(&event.dimension.key().to_string())?;
        let data = host.block_entity(level, [x, y, z])?.data(host)?;
        stack_of(host, read(&data).kind, None)
    }
}

/// `EntityLiving.playLivingSound`, at the block's corner as in the original.
fn speak(game: &mut Game, kind: Trophy, pos: [i32; 3]) {
    let Some(voice) = kind.voice() else {
        return;
    };
    let level = game.level;
    let drawn = level.with_random(game.host, |random| {
        let heard = random.next_int_bound(voice.one_in) == Ok(0);
        (heard, [random.next_float(), random.next_float()])
    });
    if let Some((true, rolls)) = drawn {
        let at = pos.map(f64::from);
        game.play_sound(voice.sound, at, voice.volume, kind.pitch(rolls));
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Block {
    fn block_entity(&self, side: LevelSide, _: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        // A client draws nothing until the server's data says what it is.
        if matches!(side, LevelSide::Client(_)) {
            return Some(Compound::default());
        }
        let mut data = Compound::default();
        write(&mut data, State::default());
        Some(data)
    }

    /// A client needs the kind only.
    fn block_entity_update_tag(
        &self,
        event: &mut BlockEntityUpdateTagEvent<'_>,
    ) -> Option<Compound> {
        let mut sent = Compound::default();
        let kind = read(&event.entity.nbt).kind;
        sent.insert(KIND.into(), Tag::Int(kind.number()));
        Some(sent)
    }

    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        match read(&event.entity.nbt).ticked() {
            Some(state) => write(&mut event.entity.nbt, state),
            None => *event.reply = BlockEntityTickReply::Unchanged,
        }
    }
}

struct Named;

#[mod_api::horizon_part]
impl ItemPart for Named {
    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        if let Some(kind) = kind_of(event.stack) {
            let mob = format!("entity.{}", kind.mob().replace(':', "."));
            let mob = Text::translate(mob, vec![]);
            *event.name = Some(Text::translate("block.openblocks.trophy.entity", vec![mob]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_client_knows_no_kind_before_the_server_told_it() {
        let mut data = Compound::default();
        assert!(!is_known(&data));
        // The server's own data and what it sends have a kind, the default one too.
        write(&mut data, State::default());
        assert!(is_known(&data));
    }
}
