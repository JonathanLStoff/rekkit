use blood_rust::flask::{Flask, FlaskEffect};
use mod_api::*;
use rekkit_hooks::game::seen;
use rekkit_hooks::{Game, bridge};

const ITEM: &str = "blood_rust:potion_flask";

const KEY: &str = "flask";

const USES: u32 = 8;

const DRINK_TICKS: i32 = 32;

const THROW_SPEED: f64 = 1.0;

const POTENCY: [&str; 5] = ["", "II", "III", "IV", "V"];

const BAD: [&str; 5] = [
    "minecraft:poison",
    "minecraft:slowness",
    "minecraft:weakness",
    "minecraft:blindness",
    "minecraft:instant_damage",
];

const GREY: u32 = 0xFFAA_AAAA;
const BLUE: u32 = 0xFFFF_5555;
const RED: u32 = 0xFF55_55FF;

struct FlaskPart;

pub(super) fn read(stack: &ItemStack) -> Flask {
    bridge::custom_data(stack)
        .get(KEY)
        .and_then(|json| ::serde_json::from_str(json).ok())
        .unwrap_or_default()
}

pub(super) fn write(stack: &mut ItemStack, flask: &Flask) {
    let Ok(json) = ::serde_json::to_string(flask) else {
        return;
    };
    bridge::set_custom_data(
        stack,
        &std::collections::HashMap::from([(KEY.to_owned(), json)]),
        None,
    );
}

fn drinkable(stack: &ItemStack) -> bool {
    !read(stack).throwable && stack.damage() < USES
}

fn grant(game: &mut Game<'_>, player: u128, effect: &FlaskEffect) {
    let Some(key) = game.host.effect_key(&effect.effect) else {
        return;
    };
    let Some(entity) = game.level.entity_by_uuid(&*game.host, EntityUuid(player)) else {
        return;
    };
    let Some(living) = game.host.living(entity) else {
        return;
    };
    let active = ActiveEffect::new(
        key,
        effect.duration(),
        effect.amplifier(),
        false,
        true,
        true,
    );
    living.add_effect(&mut *game.host, &active);
}

pub(crate) fn finish(host: HostSide, event: &mut LivingEntityUseItemFinishEvent<'_>) {
    let item = event.stack.item();
    let id = match &host {
        HostSide::Server(host) => item.id(&**host),
        HostSide::Client(host) => item.id(&**host),
    };
    if *id != *ITEM || !drinkable(event.stack) {
        return;
    }
    if let HostSide::Server(host) = host
        && let Some(player) = host.acting_player()
    {
        let uuid = player.uuid();
        let mut worn = event.stack.clone();
        if let Some(mut game) = Game::new(host).map(|g| g.with_player(uuid, Some(event.stack))) {
            if !game.is_creative() {
                worn.set_damage(worn.damage() + 1);
            }
            for effect in &read(&worn).effects {
                grant(&mut game, uuid, effect);
            }
        }
        *event.result = Some(worn);
    }
}

fn splash(flask: &Flask) -> Compound {
    let effects: Vec<Tag> = flask
        .effects
        .iter()
        .map(|e| {
            let mut effect = Compound::default();
            effect.insert("id".into(), Tag::String(e.effect.as_str().into()));
            effect.insert("amplifier".into(), Tag::Int(e.amplifier()));
            effect.insert("duration".into(), Tag::Int(e.duration()));
            effect.insert("ambient".into(), Tag::Byte(0));
            effect.insert("show_particles".into(), Tag::Byte(1));
            effect.insert("show_icon".into(), Tag::Byte(1));
            Tag::Compound(effect)
        })
        .collect();
    let mut contents = Compound::default();
    contents.insert("custom_effects".into(), Tag::List(effects));
    let mut components = Compound::default();
    components.insert("minecraft:potion_contents".into(), Tag::Compound(contents));
    let mut item = Compound::default();
    item.insert("id".into(), Tag::String("minecraft:splash_potion".into()));
    item.insert("count".into(), Tag::Int(1));
    item.insert("components".into(), Tag::Compound(components));
    let mut nbt = Compound::default();
    nbt.insert("Item".into(), Tag::Compound(item));
    nbt
}

fn name(effect: &str) -> String {
    let path = effect.rsplit(':').next().unwrap_or(effect);
    path.split('_')
        .map(|word| {
            let mut chars = word.chars();
            chars
                .next()
                .map(|first| first.to_uppercase().chain(chars).collect::<String>())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[mod_api::horizon_part]
impl ItemPart for FlaskPart {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        if drinkable(event.stack) {
            event.duration = DRINK_TICKS;
        }
    }

    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let flask = read(event.stack);
        if !flask.throwable || event.stack.damage() >= USES {
            return None;
        }
        let mut game = Game::new(host)?.with_player(event.player, Some(event.stack));
        let [eye, look] = game.sight()?;
        let dimension = game.level.dimension_id();
        let mut nbt = splash(&flask);
        let motion = look.map(|axis| axis * THROW_SPEED);
        nbt.insert(
            "Motion".into(),
            Tag::List(motion.iter().map(|v| Tag::Double(v.to_bits())).collect()),
        );
        let _ = game
            .host
            .summon(dimension, "minecraft:splash_potion", eye, nbt);
        let mut next = event.stack.clone();
        next.set_damage(next.damage() + 1);
        let held = game.stack(&next);
        game.set_held(&held);
        Some(InteractionResult::Success)
    }
}

pub(crate) fn tooltip(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    if seen(host, event.stack).item != ITEM {
        return;
    }
    let flask = read(event.stack);
    let left = USES.saturating_sub(event.stack.damage());
    event
        .lines
        .push((Text::literal(format!("Swigs left: {left}/{USES}")), BLUE));
    if flask.throwable {
        event
            .lines
            .push((Text::literal("Caution: will splash when thrown"), BLUE));
    }
    if flask.effects.is_empty() {
        event.lines.push((Text::literal("Empty"), GREY));
        return;
    }
    for effect in &flask.effects {
        let mut line = name(&effect.effect);
        if effect.amplifier() > 0
            && let Some(level) = POTENCY.get(effect.amplifier() as usize)
        {
            line = format!("{line} {level}");
        }
        let seconds = effect.duration() / 20;
        if effect.duration() > 20 {
            line = format!("{line} ({}:{:02})", seconds / 60, seconds % 60);
        }
        let colour = if BAD.contains(&effect.effect.as_str()) {
            RED
        } else {
            GREY
        };
        event.lines.push((Text::literal(line), colour));
    }
}

pub fn register(r: &mut dyn Registrar) {
    let key = r.item_key(ITEM);
    r.item_part(key, FlaskPart);
}
