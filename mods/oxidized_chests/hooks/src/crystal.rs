use mod_api::*;
use oxidized_chests::top;
use rekkit_hooks::Game;
use rekkit_hooks::game::{self, Stack};

const KEY: &str = "oxidized_chests:summary";
const EVERY: i64 = 4;
const PERIOD: f64 = 16.384;
const CORNERS_X: [f32; 4] = [0.3, 0.7, 0.3, 0.7];
const CORNERS_Z: [f32; 4] = [0.3, 0.3, 0.7, 0.7];

pub fn tick(host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
    let Some(mut game) = Game::new(host) else {
        return;
    };
    let [x, y, z] = event.pos.map(i64::from);
    if (game.game_time() + x + y + z).rem_euclid(EVERY) != 0 {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    }
    let stacks: Vec<Stack> = event
        .entity
        .items
        .iter()
        .flatten()
        .map(|s| game.stack(s))
        .collect();
    let text = top(stacks
        .into_iter()
        .map(|s| ((s.item, s.damage, s.extra), s.count)))
    .iter()
    .map(|((item, damage, extra), count)| {
        format!(
            "{count}\t{item}\t{damage}\t{}",
            extra.as_deref().unwrap_or("")
        )
    })
    .collect::<Vec<_>>()
    .join("\n");
    let text = Tag::String(text.as_str().into());
    if event.entity.nbt.get(&KEY.into()) == Some(&text) {
        *event.reply = BlockEntityTickReply::Unchanged;
        return;
    }
    event.entity.nbt.insert(KEY.into(), text);
    game.sync(event.pos);
}

pub fn update_tag(entity: &BlockEntityUpdateTagEvent<'_>) -> Option<Compound> {
    let mut tag = Compound::default();
    let summary = entity.entity.nbt.get(&KEY.into())?.clone();
    tag.insert(KEY.into(), summary);
    Some(tag)
}

fn parse(text: &str) -> Vec<Stack> {
    text.lines()
        .filter_map(|line| {
            let mut parts = line.splitn(4, '\t');
            let count: u32 = parts.next()?.parse().ok()?;
            let item = parts.next()?.to_string();
            let damage: u32 = parts.next()?.parse().ok()?;
            let extra = parts.next().filter(|e| !e.is_empty()).map(str::to_string);
            Some(Stack {
                item,
                count,
                damage,
                extra,
            })
        })
        .take(8)
        .collect()
}

pub fn draw(host: &dyn ClientHost, event: &mut BlockEntitySubmitEvent<'_>) {
    let Some(Tag::String(text)) = event.entity.nbt.get(&KEY.into()) else {
        return;
    };
    let text = text.to_string_lossy().to_string();
    let spin = (event.draw.animation_time() % PERIOD / PERIOD * 360.0) as f32;
    let shown: Vec<ItemStack> = parse(&text)
        .iter()
        .filter_map(|stack| {
            let id = Identifier::parse(&stack.item).ok()?;
            let key = host.item_key(&id)?;
            game::build(key, stack)
        })
        .collect();
    let single = shown.len() == 1;
    for (i, item) in shown.iter().enumerate() {
        let (at, scale) = if single {
            ([0.5, 0.32, 0.5], 0.85)
        } else {
            let y = if i < 4 { 0.45 } else { 0.1 };
            ([CORNERS_X[i % 4], y, CORNERS_Z[i % 4]], 0.7)
        };
        event.draw.push();
        event.draw.translate(at);
        event.draw.scale([scale; 3]);
        event.draw.rotate_about([0.0, 1.0, 0.0], spin, [0.0; 3]);
        event.draw.item(item, ItemDisplayContext::Fixed, None, 0);
        event.draw.pop();
    }
}
