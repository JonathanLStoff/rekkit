use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use mod_api::*;
use rekkit_hooks::machine;
use tc::essentia::Tube;
use tc::node::Node;
use tc::wand::Wand;

use crate::essentia::{load_alembic, load_jar, to_pairs};
use crate::stack;

const NS: &str = "thaumrust_4:";
const GOGGLES: &str = "goggles_of_revealing";
const VOID_HOOD: &str = "void_robe_hood";
const THAUMOMETER: &str = "thaumometer";
const DIAL: &str = "thaumrust_4:gui/wand_dial";
const HARNESS: &str = "thaumostatic_harness";
const PRIMAL_COLOURS: [u32; 6] = [
    0xFFE0_E0FF,
    0xFF8B_5A2B,
    0xFFFF_6A1A,
    0xFF3C_9CFF,
    0xFFFF_FF80,
    0xFF9B_3CC8,
];

fn worn(host: &dyn ClientHost, slot: EquipmentSlot) -> Option<ItemStack> {
    let player = host.local_player()?;
    host.living(player.entity())?.equipment(host, slot)
}

fn named(host: &dyn ClientHost, item: Option<ItemStack>, id: &str) -> Option<ItemStack> {
    item.filter(|item| item.item().id(host).to_string().strip_prefix(NS) == Some(id))
}

pub fn revealing(host: &dyn ClientHost) -> bool {
    named(host, worn(host, EquipmentSlot::Head), GOGGLES).is_some()
        || named(host, worn(host, EquipmentSlot::Head), VOID_HOOD).is_some()
        || named(host, worn(host, EquipmentSlot::MainHand), THAUMOMETER).is_some()
}

pub fn draw(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    if event.gui_hidden {
        return;
    }
    let batch = &mut *event.batch;
    if let Some(wand) =
        worn(host, EquipmentSlot::MainHand).and_then(|item| stack::read::<Wand>(&item, "wand"))
    {
        dial(batch, &wand);
    }
    shield(batch);
    if let Some(item) = named(host, worn(host, EquipmentSlot::Chest), HARNESS) {
        let height = batch.size()[1];
        fuel(batch, &item, height);
    }
    if let Some(know) = crate::knowledge::mine() {
        sanity(batch, tc::warp::total(&know.warp));
    }
    looked(host, batch);
}

type Tags = Vec<(String, i32)>;

static SEEN: Mutex<BTreeMap<[i32; 3], Tags>> = Mutex::new(BTreeMap::new());

pub fn seen_block(pos: [i32; 3], nbt: &Compound) {
    let mut tags = aspects_in(nbt);
    tags.retain(|(_, amount)| *amount > 0);
    let mut seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    if seen.len() > 512 {
        seen.clear();
    }
    if tags.is_empty() {
        seen.remove(&pos);
    } else {
        seen.insert(pos, tags);
    }
}

fn looked(host: &dyn ClientHost, batch: &mut dyn DrawContext) {
    if !revealing(host) {
        return;
    }
    let Some(CrosshairTarget::Block { pos, .. }) = host.crosshair_target() else {
        return;
    };
    let seen = SEEN.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(tags) = seen.get(&[pos.x, pos.y, pos.z]) else {
        return;
    };
    let mut tags = tags.clone();
    drop(seen);
    tags.sort_by_key(|tag| std::cmp::Reverse(tag.1));
    let size = batch.size();
    let x = size[0] / 2.0 - 9.0 * tags.len() as f32;
    tag_row(batch, [x, size[1] / 2.0 + 14.0], &tags);
}

fn aspects_in(nbt: &Compound) -> Tags {
    let mut out = Vec::new();
    let jar = load_jar(nbt);
    if let Some(aspect) = jar.aspect {
        out.push((aspect, jar.amount));
    }
    let alembic = load_alembic(nbt);
    if let Some(aspect) = alembic.aspect {
        out.push((aspect, alembic.amount));
    }
    if let Some(Tube {
        aspect: Some(aspect),
        amount,
        ..
    }) = machine::get::<Tube>(nbt, "Tube")
    {
        out.push((aspect, amount));
    }
    if let Some(node) = machine::get::<Node>(nbt, "Node") {
        out.extend(to_pairs(&node.aspects));
    }
    out
}

pub fn tag_row(draw: &mut dyn DrawContext, at: [f32; 2], tags: &[(String, i32)]) {
    for (i, (tag, amount)) in tags.iter().enumerate() {
        let x = at[0] + 18.0 * i as f32;
        let y = at[1];
        draw.fill([x - 2.0, y - 2.0, 20.0, 20.0], 0x8000_0000);
        draw.sprite(
            &format!("thaumrust_4:aspect/{tag}"),
            [x, y, 16.0, 16.0],
            [0.0, 0.0, 16.0, 16.0],
            None,
        );
        draw.text_scaled(
            &amount.to_string(),
            [x + 9.0, y + 10.0],
            0xFFFF_FFFF,
            true,
            0.5,
        );
    }
}

fn sanity(batch: &mut dyn DrawContext, total: i32) {
    let fill = (total.clamp(0, 100) as f32 * 60.0 / 100.0).round();
    batch.fill([4.0, 4.0, 62.0, 6.0], 0x8000_0000);
    batch.fill([5.0, 5.0, fill, 4.0], 0xFF9B_3CC8);
}

fn shield(batch: &mut dyn DrawContext) {
    let Some((charge, max)) = crate::gear::runic::shown() else {
        return;
    };
    if max <= 0 {
        return;
    }
    let size = batch.size();
    let x0 = (size[0] / 2.0 - 91.0).round();
    let y = size[1] - 49.0;
    for i in 0..max {
        let x = x0 + 8.0 * i as f32;
        batch.fill([x, y, 7.0, 5.0], 0x8000_0000);
        if i < charge {
            batch.fill([x, y, 7.0, 5.0], 0xFF7F_B7FF);
        }
    }
}

fn dial(batch: &mut dyn DrawContext, wand: &Wand) {
    let cap = wand.capacity().max(1) as f32;
    batch.sprite(DIAL, [0.0, 0.0, 64.0, 64.0], [0.0, 0.0, 32.0, 32.0], None);
    if let Some(focus) = &wand.focus {
        batch.sprite(
            &format!("thaumrust_4:item/{}", focus.kind.id()),
            [8.0, 8.0, 16.0, 16.0],
            [0.0, 0.0, 16.0, 16.0],
            None,
        );
    }
    for (i, colour) in PRIMAL_COLOURS.iter().enumerate() {
        let theta = (-15.0 + 24.0 * i as f32 + 90.0).to_radians();
        let (sin, cos) = theta.sin_cos();
        let len = (wand.vis[i].max(0) as f32 * 9.0 / cap).min(9.0).round() as i32;
        for step in 0..len {
            let r = 11.0 - step as f32;
            let (x, y) = (16.0 + r * sin, 16.0 - r * cos);
            batch.fill([x - 1.0, y - 1.0, 2.0, 2.0], *colour);
        }
    }
}

fn fuel(batch: &mut dyn DrawContext, item: &ItemStack, height: f32) {
    let energy: i32 = stack::read(item, "energy").unwrap_or(0);
    let level = (energy.clamp(0, 64) as f32 * 48.0 / 64.0).round();
    batch.fill([5.0, height / 2.0 - 28.0, 10.0, 56.0], 0xFF10_1010);
    batch.fill([6.0, height / 2.0 + 24.0 - level, 8.0, level], 0xFF00_FFBF);
}

fn shift_down(host: &dyn ClientHost) -> bool {
    ["left", "right"]
        .iter()
        .any(|side| host.is_key_down(&format!("key.keyboard.{side}.shift")))
}

pub fn container_tags(host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
    if !shift_down(host) {
        return;
    }
    let Some(know) = crate::knowledge::mine() else {
        return;
    };
    let Some(menu) = host.screen_menu() else {
        return;
    };
    let Some(slot) = menu.hovered_slot(host) else {
        return;
    };
    let Some(Some(item)) = menu.slot(host, slot) else {
        return;
    };
    let stack = rekkit_hooks::game::seen(host, &item);
    if !know.scans.contains(&stack.item) {
        return;
    }
    let mut tags: Vec<(String, i32)> = crate::tags::of(&stack)
        .iter()
        .filter(|(_, amount)| *amount > 0)
        .map(|(tag, amount)| (tag.to_string(), amount))
        .collect();
    tags.sort_by_key(|tag| std::cmp::Reverse(tag.1));
    let mouse = event.screen.mouse;
    tag_row(&mut *event.draw, [mouse[0] + 9.0, mouse[1] - 34.0], &tags);
}
