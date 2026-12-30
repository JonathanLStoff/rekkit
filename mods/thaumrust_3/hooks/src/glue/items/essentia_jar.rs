//! Glue for the jar of essentia (`ItemJarFilledItem`, `ItemJarFilledRenderer`), what a warded jar with something in
//! it becomes: its name and tooltip, how it is put down with its contents, and how it is drawn.
//!
//! Its `minecraft:custom_data` is written by `glue::blocks::warded_jar` and read by `tc::warded_jar::Jar::from_item`.

use super::use_items::use_one;
use crate::glue::blocks::warded_jar;
use crate::glue::tooltip::GREY;
use mod_api::*;
use rekkit_hooks::{Game, bridge};
use std::sync::Arc;
use tc::render::essentia::liquid;
use tc::warded_jar::{BLOCK, CAPACITY, FILLED, Jar};

/// "Jar of %s".
const NAME: &str = "item.thaumrust_3.jar_of_essentia.of";
/// "Holds %s essentia".
const HOLDS: &str = "item.thaumrust_3.jar_of_essentia.holds";
/// The type of its special item model, and the two models it is drawn from.
const LOOK: &str = "thaumrust_3:jar_of_essentia";
const JAR_MODEL: &str = "thaumrust_3:item/jar_of_essentia";
/// The essentia of a full jar, in grey.
const LIQUID_MODEL: &str = "thaumrust_3:item/jar_of_essentia_liquid";

pub fn register(r: &mut dyn Registrar) {
    let item = r.item_key(FILLED);
    r.item_part(item, JarOfEssentia);
}

fn held(stack: &ItemStack) -> Option<Jar> {
    Jar::from_item(&bridge::custom_data(stack))
}

/// Where a jar put against that side goes: in place of what gives way, else beside it. None if it does not fit.
fn target(host: &dyn Host, level: LevelRef, clicked: [i32; 3], face: [i32; 3]) -> Option<[i32; 3]> {
    let gives_way = |pos| {
        let state = level.block_state(host, pos)?;
        host.block_states().replaceable(state)
    };
    if gives_way(clicked)? {
        return Some(clicked);
    }
    let beside = std::array::from_fn(|axis| clicked[axis] + face[axis]);
    gives_way(beside)?.then_some(beside)
}

/// The volume and pitch a block is put down with, from those of its sounds.
fn placing(volume: f32, pitch: f32) -> (f32, f32) {
    (f32::midpoint(volume, 1.0), pitch * 0.8)
}

/// Puts the jar down with what is in it. None when it does not go there.
fn place(host: &mut dyn ServerHost, event: &UseOnEvent<'_>) -> Option<()> {
    let player = host.player(event.player)?;
    let level = player.entity().level(&*host)?;
    let pos = target(&*host, level, event.pos, event.face)?;
    let state = host.block_state_id(BLOCK)?;
    let allowed = player.may_interact(&*host, pos) == Some(true)
        && player.may_build(&*host) == Some(true)
        && level.is_unobstructed(&*host, pos, state) == Ok(true);
    if !allowed {
        return None;
    }
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    if level.set_block(host, pos, state, flags) != Ok(true) {
        return None;
    }
    let contents = held(event.stack).and_then(|jar| jar.contents());
    if let Some((aspect, amount)) = contents {
        let mut game = Game::at(host, level);
        if !warded_jar::set(&mut game, pos, aspect, amount) {
            log::error!("a placed jar lost {amount} {aspect:?}");
        }
    }
    if let Some(sound) = host.block_states().sound(state) {
        let at = pos.map(|at| f64::from(at) + 0.5);
        let (volume, pitch) = placing(sound.volume, sound.pitch);
        level.play_sound(host, &sound.place, at, SoundSource::Blocks, volume, pitch);
    }
    // The original's game gives a creative player the used one back.
    if player.is_creative(&*host) != Some(true) {
        use_one(host, player, event.hand);
    }
    Some(())
}

struct JarOfEssentia;

#[mod_api::horizon_part]
impl ItemPart for JarOfEssentia {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let placed = match host {
            HostSide::Server(host) => place(host, event).is_some(),
            // Whether something stands in the way only the server can tell.
            HostSide::Client(host) => {
                let host: &dyn Host = &*host;
                let level = host.level(host.dimension())?;
                target(host, level, event.pos, event.face).is_some()
            }
        };
        Some(if placed {
            InteractionResult::Success
        } else {
            InteractionResult::Fail
        })
    }

    fn item_name(&self, _: &dyn Host, event: &mut ItemNameEvent<'_>) {
        if let Some((aspect, _)) = held(event.stack).and_then(|jar| jar.contents()) {
            *event.name = Some(Text::translate(NAME, vec![Text::literal(aspect.name())]));
        }
    }

    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        for line in held(event.stack).map(lines).into_iter().flatten() {
            event.lines.push((line, GREY));
        }
    }
}

/// What the aspect stands for, then how much of it there is.
fn lines(jar: Jar) -> Vec<Text> {
    let Some((aspect, amount)) = jar.contents() else {
        return Vec::new();
    };
    let holds = Text::translate(HOLDS, vec![Text::literal(amount.to_string())]);
    vec![Text::literal(aspect.meaning()), holds]
}

pub fn special_models(event: &mut RegisterSpecialModelRendererEvent<'_>) {
    event.renderers.register(LOOK.into(), Arc::new(Look));
}

struct Look;

impl SpecialModelRenderer for Look {
    fn extract(
        &self,
        _: &dyn ClientHost,
        stack: &ItemStack,
        _: &Tag,
    ) -> Result<Vec<SpecialModelPart>, String> {
        Ok(parts(held(stack)))
    }
}

/// The essentia at its height and in its colour, then the glass one sees it through.
fn parts(jar: Option<Jar>) -> Vec<SpecialModelPart> {
    let essentia = jar.and_then(|jar| {
        let (_, amount) = jar.contents()?;
        let ([from, _], colour) = liquid(&jar)?;
        let share = amount as f32 / CAPACITY as f32;
        let mut pose = SpecialModelPart::IDENTITY;
        pose[5] = share;
        // Its foot stays where it is.
        pose[7] = from[1] / 16.0 * (1.0 - share);
        let part = SpecialModelPart::new(LIQUID_MODEL).with_transform(pose);
        Some(part.with_tints(vec![0xFF00_0000 | colour]))
    });
    let glass = SpecialModelPart::new(JAR_MODEL);
    essentia.into_iter().chain([glass]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use tc::aspects::aspect::Aspect;

    const ITEM: &str =
        include_str!("../../../../content/assets/thaumrust_3/items/jar_of_essentia.json");
    const LIQUID: &str = include_str!(
        "../../../../content/assets/thaumrust_3/models/item/jar_of_essentia_liquid.json"
    );
    const WISP: &str =
        include_str!("../../../../content/assets/thaumrust_3/items/wisp_essence.json");
    const TAB: &str =
        include_str!("../../../../content/data/thaumrust_3/horizon/creative_tab/thaumrust_3.json");
    const LANG: &str = include_str!("../../../../content/assets/thaumrust_3/lang/en_us.json");

    fn json(text: &str) -> Value {
        serde_json::from_str(text).expect("valid JSON")
    }

    fn known() -> Vec<Aspect> {
        let all = Aspect::ALL.iter().copied();
        all.filter(|aspect| *aspect != Aspect::Unknown).collect()
    }

    #[test]
    fn the_tooltip_is_the_meaning_and_then_the_amount() {
        let holds = Text::translate(HOLDS, vec![Text::literal("37")]);
        let wanted = vec![Text::literal("Fire, Heat, Burn"), holds];
        assert_eq!(lines(Jar::holding(Aspect::Fire, 37)), wanted);
        assert_eq!(lines(Jar::default()), Vec::new());
    }

    #[test]
    fn the_texts_have_a_place_for_aspect_and_amount() {
        let lang = json(LANG);
        assert_eq!(lang[NAME], "Jar of %s");
        assert_eq!(lang[HOLDS], "Holds %s essentia");
        assert_eq!(lang["item.thaumrust_3.jar_of_essentia"], "Jar of Essentia");
    }

    #[test]
    fn it_is_put_down_with_the_sound_of_a_block() {
        assert_eq!(placing(1.0, 1.0), (1.0, 0.8));
        assert_eq!(placing(0.5, 2.0), (0.75, 1.6));
    }

    #[test]
    fn without_essentia_only_the_glass_is_drawn() {
        assert_eq!(parts(None), [SpecialModelPart::new(JAR_MODEL)]);
        assert_eq!(parts(Some(Jar::default())).len(), 1);
    }

    #[test]
    fn the_essentia_stands_as_high_as_in_the_placed_jar() {
        let element = &json(LIQUID)["elements"][0];
        let edge = |of: &str| element[of][1].as_f64().expect("a height") as f32;
        for amount in [1, 24, 64] {
            let jar = Jar::holding(Aspect::Water, amount);
            let ([from, to], colour) = liquid(&jar).expect("essentia");
            let drawn = parts(Some(jar));
            assert_eq!(drawn.len(), 2);
            assert_eq!(drawn[0].tints, [0xFF00_0000 | colour]);
            let at = |y: f32| drawn[0].transform[5] * y + drawn[0].transform[7] * 16.0;
            assert!((at(edge("from")) - from[1]).abs() < 1e-4, "{amount}");
            assert!((at(edge("to")) - to[1]).abs() < 1e-4, "{amount}");
        }
    }

    #[test]
    fn the_item_model_asks_this_renderer() {
        let model = &json(ITEM)["model"];
        assert_eq!(model["type"], "minecraft:special");
        assert_eq!(model["base"], JAR_MODEL);
        assert_eq!(model["model"]["type"], LOOK);
    }

    // Wispy essence is all content: its tints and its place in the creative tab.

    #[test]
    fn wispy_essence_is_tinted_in_each_aspects_colour() {
        let model = json(WISP);
        let cases = model["model"]["cases"].as_array().expect("cases");
        assert_eq!(cases.len(), 48);
        for aspect in known() {
            let case = cases.iter().find(|c| c["when"]["aspect"] == aspect.key());
            let tints = &case.expect("a case for each aspect")["model"]["tints"];
            let colour = (0xFF00_0000 | aspect.color()).cast_signed();
            assert_eq!(tints[0]["value"], colour, "{aspect:?}");
        }
    }

    #[test]
    fn the_creative_tab_has_one_wispy_essence_of_each_aspect() {
        let tab = json(TAB);
        let items = tab["items"].as_array().expect("items");
        let found: Vec<&str> = items
            .iter()
            .filter(|item| item["id"] == "thaumrust_3:wisp_essence")
            .filter_map(|item| item["components"]["minecraft:custom_data"]["aspect"].as_str())
            .collect();
        let wanted: Vec<&str> = known().into_iter().map(Aspect::key).collect();
        assert_eq!(found, wanted);
    }
}
