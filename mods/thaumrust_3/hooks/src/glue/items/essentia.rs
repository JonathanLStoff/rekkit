use super::use_items::use_one;
use crate::glue::blocks::{alembic, warded_jar};
use crate::glue::tooltip::GREY;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::collections::HashMap;
use tc::alembic::BLOCK as ALEMBIC;
use tc::aspects::aspect::Aspect;
use tc::crucible::FILL_SOUND;
use tc::warded_jar::{ASPECT, BLOCK as JAR, CAPACITY};

const EMPTY: &str = "thaumrust_3:glass_phial";
const FILLED: &str = "thaumrust_3:essentia_phial";

const NAME: &str = "item.thaumrust_3.essentia_phial.of";

const DOSE: i32 = 8;
const VOLUME: f32 = 0.25;
const PITCH: f32 = 1.0;

const SLOTS: usize = 36;
const MAX_STACK: u32 = 64;

pub fn register(r: &mut dyn Registrar) {
    let empty = r.item_key(EMPTY);
    let filled = r.item_key(FILLED);
    r.item_part(empty, GlassPhial { filled });
    r.item_part(filled, EssentiaPhial);
}

fn aspect_in(data: &HashMap<String, String>) -> Option<Aspect> {
    Aspect::from_key(data.get(ASPECT)?)
}

fn data_of(aspect: Aspect) -> HashMap<String, String> {
    [(ASPECT.to_string(), aspect.key().to_string())].into()
}

fn phial(filled: ItemKey, aspect: Aspect) -> Option<ItemStack> {
    let mut stack = ItemStack::new(filled, 1)?;
    bridge::set_custom_data(&mut stack, &data_of(aspect), None);
    Some(stack)
}

fn dose(contents: Option<(Aspect, i32)>) -> Option<Aspect> {
    contents
        .filter(|(_, amount)| *amount >= DOSE)
        .map(|(aspect, _)| aspect)
}

fn has_room(contents: Option<(Aspect, i32)>, aspect: Aspect) -> bool {
    contents.is_none_or(|(inside, amount)| inside == aspect && amount <= CAPACITY - DOSE)
}

fn fits(used_slots: usize, mut alike: impl Iterator<Item = u32>) -> bool {
    used_slots < SLOTS || alike.any(|count| count < MAX_STACK)
}

fn has_space(host: &dyn Host, player: PlayerRef, stack: &ItemStack) -> bool {
    let Some(slots) = player.inventory_slots(host) else {
        return false;
    };
    let components = |s: &ItemStack| s.components().map(|c| c.as_nbt().clone());
    let wanted = components(stack);
    let main = || slots.iter().filter(|(slot, _)| (*slot as usize) < SLOTS);
    let alike = main()
        .filter(|(_, s)| s.item() == stack.item() && components(s) == wanted)
        .map(|(_, s)| s.count());
    fits(main().count(), alike)
}

fn hand_over(game: &mut Game, player: PlayerRef, pos: [i32; 3], stack: ItemStack) {
    let level = game.level;
    let done = if has_space(&*game.host, player, &stack) {
        player.give_stack(game.host, stack).is_ok()
    } else {
        level.pop_resource(game.host, pos, stack).is_ok()
    };
    if !done {
        log::error!("a filled phial was lost");
    }
}

fn swim_sound(game: &mut Game, player: PlayerRef) {
    let level = game.level;
    if let Some(at) = player.entity().position(&*game.host) {
        let source = SoundSource::Players;
        level.play_sound(game.host, FILL_SOUND, at, source, VOLUME, PITCH);
    }
}

fn clicked<'a>(host: &'a mut dyn ServerHost, click: &BlockClick) -> Option<(Game<'a>, PlayerRef)> {
    let level = host.level(click.dimension.key().id())?;
    let player = host.player(click.player)?;
    Some((Game::at(host, level), player))
}

fn fill(host: &mut dyn ServerHost, click: &BlockClick, filled: ItemKey) -> Option<()> {
    let (mut game, player) = clicked(host, click)?;
    let pos = click.pos;
    let block = game.native_block(pos);
    let contents = match block.as_str() {
        ALEMBIC => alembic::get(&mut game, pos)?.contents(),
        JAR => warded_jar::get(&mut game, pos)?.contents(),
        _ => return None,
    };
    let aspect = dose(contents)?;
    let stack = phial(filled, aspect)?;
    let taken = if block == ALEMBIC {
        alembic::take(&mut game, pos, aspect, DOSE)
    } else {
        warded_jar::take(&mut game, pos, aspect, DOSE)
    };
    if !taken {
        return None;
    }

    hand_over(&mut game, player, pos, stack);
    use_one(game.host, player, click.hand);
    swim_sound(&mut game, player);
    Some(())
}

fn pour(host: &mut dyn ServerHost, click: &BlockClick, aspect: Aspect) -> Option<()> {
    let (mut game, player) = clicked(host, click)?;
    let jar = warded_jar::get(&mut game, click.pos)?;
    if !has_room(jar.contents(), aspect) || warded_jar::add(&mut game, click.pos, aspect, DOSE) != 0
    {
        return None;
    }
    use_one(game.host, player, click.hand);
    swim_sound(&mut game, player);
    Some(())
}

fn ends_on(host: &HostSide<'_>, pos: [i32; 3], blocks: &[&str]) -> Option<InteractionResult> {
    let host: &dyn Host = match host {
        HostSide::Server(host) => &**host,
        HostSide::Client(host) => &**host,
    };
    let level = host.level(host.dimension())?;
    let block = level.block(host, pos)?.id(host);
    blocks
        .contains(&block.as_str())
        .then_some(InteractionResult::Consume)
}

struct GlassPhial {
    filled: ItemKey,
}

#[mod_api::horizon_part]
impl ItemPart for GlassPhial {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        fill(host, event.click, self.filled).map(|()| InteractionResult::SuccessServer)
    }

    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        ends_on(&host, event.pos, &[ALEMBIC, JAR])
    }
}

struct EssentiaPhial;

#[mod_api::horizon_part]
impl ItemPart for EssentiaPhial {
    fn on_item_use_first(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnItemUseFirstEvent<'_>,
    ) -> Option<InteractionResult> {
        let aspect = aspect_in(&bridge::custom_data(event.stack))?;
        pour(host, event.click, aspect).map(|()| InteractionResult::SuccessServer)
    }

    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        ends_on(&host, event.pos, &[JAR])
    }

    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        if let Some(aspect) = aspect_in(&bridge::custom_data(event.stack)) {
            *event.name = Some(Text::translate(NAME, vec![Text::literal(aspect.name())]));
        }
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(line) = tooltip_line(&bridge::custom_data(event.stack)) {
            event.lines.push((Text::literal(line), GREY));
        }
    }
}

fn tooltip_line(data: &HashMap<String, String>) -> Option<&'static str> {
    aspect_in(data).map(Aspect::meaning)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ::serde_json::Value;

    const MODEL: &str =
        include_str!("../../../../content/assets/thaumrust_3/items/essentia_phial.json");
    const TAB: &str =
        include_str!("../../../../content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json");
    const LANG: &str = include_str!("../../../../content/assets/thaumrust_3/lang/en_us.json");

    fn known() -> Vec<Aspect> {
        let all = Aspect::ALL.iter().copied();
        all.filter(|aspect| *aspect != Aspect::Unknown).collect()
    }

    fn json(text: &str) -> Value {
        ::serde_json::from_str(text).expect("valid JSON")
    }

    #[test]
    fn each_aspect_is_read_back_from_its_phial() {
        assert_eq!(known().len(), 48);
        for aspect in known() {
            assert_eq!(aspect_in(&data_of(aspect)), Some(aspect));
        }
        assert_eq!(aspect_in(&HashMap::new()), None);
    }

    #[test]
    fn the_tooltip_is_the_meaning_and_an_empty_phial_has_none() {
        let line = tooltip_line(&data_of(Aspect::Fire));
        assert_eq!(line, Some("Fire, Heat, Burn"));
        assert_eq!(tooltip_line(&HashMap::new()), None);
    }

    #[test]
    fn the_name_has_a_place_for_the_aspect() {
        assert_eq!(json(LANG)[NAME], "Essentia %s");
    }

    #[test]
    fn a_phial_is_filled_from_eight_on() {
        assert_eq!(dose(None), None);
        assert_eq!(dose(Some((Aspect::Fire, 7))), None);
        assert_eq!(dose(Some((Aspect::Fire, 8))), Some(Aspect::Fire));
        assert_eq!(dose(Some((Aspect::Rock, 64))), Some(Aspect::Rock));
    }

    #[test]
    fn a_jar_takes_a_whole_phial_of_its_own_aspect_only() {
        assert!(has_room(None, Aspect::Fire));
        assert!(has_room(Some((Aspect::Fire, 56)), Aspect::Fire));
        assert!(!has_room(Some((Aspect::Fire, 57)), Aspect::Fire));
        assert!(!has_room(Some((Aspect::Rock, 1)), Aspect::Fire));
    }

    #[test]
    fn a_full_inventory_still_takes_a_phial_onto_a_stack_of_its_kind() {
        assert!(fits(35, [].into_iter()));
        assert!(!fits(36, [].into_iter()));
        assert!(!fits(36, [64].into_iter()));
        assert!(fits(36, [64, 63].into_iter()));
    }

    #[test]
    fn it_sounds_like_swimming_softly() {
        assert_eq!(FILL_SOUND, "minecraft:entity.generic.swim");
        assert_eq!((VOLUME, PITCH), (0.25, 1.0));
    }

    #[test]
    fn the_picture_is_tinted_in_each_aspects_colour() {
        let model = json(MODEL);
        let cases = model["model"]["cases"].as_array().expect("cases");
        assert_eq!(cases.len(), 48);
        for aspect in known() {
            let case = cases.iter().find(|c| c["when"][ASPECT] == aspect.key());
            let tints = &case.expect("a case for each aspect")["model"]["tints"];
            let colour = (0xFF00_0000 | aspect.color()).cast_signed();
            assert_eq!(tints[0]["value"], -1, "{aspect:?}");
            assert_eq!(tints[1]["value"], colour, "{aspect:?}");
        }
    }

    #[test]
    fn the_creative_tab_has_one_phial_of_each_aspect() {
        let tab = json(TAB);
        let items = tab["items"].as_array().expect("items");
        let found: Vec<&str> = items
            .iter()
            .filter(|item| item["id"] == FILLED)
            .filter_map(|item| item["components"]["minecraft:custom_data"][ASPECT].as_str())
            .collect();
        let wanted: Vec<&str> = known().into_iter().map(Aspect::key).collect();
        assert_eq!(found, wanted);
    }
}
