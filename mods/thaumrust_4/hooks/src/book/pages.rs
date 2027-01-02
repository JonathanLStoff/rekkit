use crate::index::{ARCANE, CRAFTING, CRUCIBLE, INFUSION, INFUSION_ENCHANTMENT};
use mod_api::*;
use rekkit_hooks::page::Page as Canvas;
use std::collections::BTreeMap;
use std::sync::LazyLock;
use tc::research::{Entry, Page};

const TEXTURE: &str = "thaumrust_4:gui/book_pages";
const SIZE: [f32; 2] = [256.0, 181.0];
const COLUMN: [f32; 2] = [17.0, 137.0];
const WIDTH: f32 = 102.0;
const LINE: f32 = 9.0;
const LINES: usize = 16;
const TITLE_LINES: usize = 2;
const SLOT: f32 = 16.0;
const INK: u32 = 0x2B_1B0E;
const DARK: u32 = 0x50_5050;

pub enum Hover {
    Item(String),
    Research(String),
}

static RECIPES: LazyLock<BTreeMap<String, ::serde_json::Value>> = LazyLock::new(|| {
    [
        ("arcane", ARCANE),
        ("crafting", CRAFTING),
        ("crucible", CRUCIBLE),
        ("infusion", INFUSION),
        ("infusion_enchantment", INFUSION_ENCHANTMENT),
    ]
    .into_iter()
    .flat_map(|(kind, list)| {
        list.iter()
            .map(move |(name, json)| (format!("{kind}:{name}"), *json))
    })
    .filter_map(|(key, json)| Some((key, ::serde_json::from_str(json).ok()?)))
    .collect()
});

enum Sheet {
    Text(Vec<String>),
    Recipe(String),
}

fn sheets(ctx: &mut Ctx, entry: &Entry) -> Vec<Sheet> {
    let mut out = Vec::new();
    for page in &entry.pages {
        match page {
            Page::Recipe { recipe } => out.push(Sheet::Recipe(recipe.clone())),
            Page::Text { text } => {
                let body = ctx.lang(text);
                let mut lines = ctx.wrapped(&body);
                while !lines.is_empty() {
                    let room = if out.is_empty() {
                        LINES - TITLE_LINES
                    } else {
                        LINES
                    };
                    let rest = lines.split_off(room.min(lines.len()));
                    out.push(Sheet::Text(lines));
                    lines = rest;
                }
            }
        }
    }
    out
}

fn example(tag: &str) -> String {
    const SHARDS: [&str; 6] = ["air", "fire", "water", "earth", "order", "entropy"];
    let at = crate::book::ticks() as usize / 20;
    match tag {
        "thaumrust_4:shards" => format!("thaumrust_4:{}_shard", SHARDS[at % SHARDS.len()]),
        "c:dusts" => ["minecraft:redstone", "minecraft:glowstone_dust"][at % 2].to_owned(),
        "c:dusts/glowstone" => "minecraft:glowstone_dust".to_owned(),
        "minecraft:planks" => "minecraft:oak_planks".to_owned(),
        "minecraft:wooden_slabs" => "minecraft:oak_slab".to_owned(),
        "minecraft:trapdoors" => "minecraft:oak_trapdoor".to_owned(),
        "minecraft:wool" => "minecraft:white_wool".to_owned(),
        _ => {
            let (kind, name) = tag.split_once('/').unwrap_or((tag, ""));
            let kind = kind.trim_start_matches("c:").trim_end_matches('s');
            let vanilla = matches!(name, "gold" | "iron" | "copper" | "blue" | "emerald");
            let space = if vanilla { "minecraft" } else { "thaumrust_4" };
            match kind {
                "gem" => format!("{space}:{name}"),
                "dye" | "ingot" | "nugget" | "ore" => format!("{space}:{name}_{kind}"),
                _ => String::new(),
            }
        }
    }
}

struct Ctx<'a> {
    draw: &'a mut dyn DrawContext,
    host: &'a dyn ClientHost,
    origin: [f32; 2],
    mouse: [f32; 2],
    hover: Option<Hover>,
}

impl Ctx<'_> {
    fn text(&mut self, text: &str, at: [f32; 2], rgb: u32) {
        Canvas::new(&mut *self.draw, self.origin, TEXTURE, SIZE).text(text, at, rgb);
    }

    fn lang(&self, key: &str) -> String {
        self.host
            .text_string(&Text::translate(key, vec![]))
            .unwrap_or_else(|_| key.to_string())
    }

    fn width(&mut self, text: &str) -> f32 {
        self.draw.text_width(text)
    }

    fn centred(&mut self, text: &str, y: f32, rgb: u32) {
        let x = (WIDTH - self.width(text)) / 2.0;
        self.text(text, [x, y], rgb);
    }

    fn slot(&mut self, at: [f32; 2], id: &str) {
        if id.is_empty() {
            return;
        }
        let abs = [self.origin[0] + at[0], self.origin[1] + at[1]];
        let inside = self.mouse[0] >= abs[0]
            && self.mouse[0] < abs[0] + SLOT
            && self.mouse[1] >= abs[1]
            && self.mouse[1] < abs[1] + SLOT;
        let shown = id.strip_prefix('#').map_or_else(|| id.to_owned(), example);
        if let Some(stack) = stack_of(self.host, &shown) {
            self.draw.gui_draw_item_with(&stack, abs, None);
        }
        if inside {
            self.hover = Some(Hover::Item(shown));
        }
    }

    fn aspects(&mut self, value: Option<&::serde_json::Value>, top: f32) {
        let Some(map) = value.and_then(|v| v.as_object()) else {
            return;
        };
        for (i, (tag, amount)) in map.iter().enumerate() {
            let at = [4.0 + (i % 5) as f32 * 20.0, top + (i / 5) as f32 * 20.0];
            let texture = format!("thaumrust_4:aspect/{tag}");
            Canvas::new(&mut *self.draw, self.origin, TEXTURE, SIZE).sprite(
                &texture,
                [0.0, 0.0, SLOT, SLOT],
                at,
                None,
            );
            let number = amount.as_i64().unwrap_or(0).to_string();
            self.text(&number, [at[0] + 17.0, at[1] + 4.0], DARK);
        }
    }

    fn wrapped(&mut self, text: &str) -> Vec<String> {
        let mut line = String::new();
        let mut lines = Vec::new();
        for word in text.split_whitespace() {
            let next = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if !line.is_empty() && self.width(&next) > WIDTH {
                lines.push(std::mem::replace(&mut line, word.to_string()));
            } else {
                line = next;
            }
        }
        if !line.is_empty() {
            lines.push(line);
        }
        lines
    }
}

fn stack_of(host: &dyn ClientHost, id: &str) -> Option<ItemStack> {
    let key = host.item_key(&Identifier::parse(id).ok()?)?;
    Some(ItemStack::of(key))
}

fn str_of(value: &::serde_json::Value, field: &str) -> String {
    value
        .get(field)
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string()
}

fn result_of(value: &::serde_json::Value) -> String {
    match value.get("result") {
        Some(::serde_json::Value::String(id)) => id.clone(),
        Some(result) => str_of(result, "id"),
        None => String::new(),
    }
}

fn ring(ctx: &mut Ctx, value: &::serde_json::Value, centre: [f32; 2]) {
    let parts: Vec<String> = value
        .get("components")
        .and_then(|v| v.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let n = parts.len().max(1) as f32;
    for (i, id) in parts.iter().enumerate() {
        let angle = (-90.0 + 360.0 * i as f32 / n).to_radians();
        let at = [
            centre[0] + angle.cos() * 40.0 - SLOT / 2.0,
            centre[1] + angle.sin() * 40.0 - SLOT / 2.0,
        ];
        ctx.slot(at, id);
    }
}

fn instability(ctx: &mut Ctx, value: &::serde_json::Value, y: f32) {
    let n = value
        .get("instability")
        .and_then(|v| v.as_i64())
        .unwrap_or(0);
    let level = (n / 2).min(5);
    let line = format!(
        "{} {}",
        ctx.lang("thaumrust_4.instability"),
        ctx.lang(&format!("thaumrust_4.instability.{level}"))
    );
    ctx.centred(&line, y, DARK);
}

fn recipe_page(ctx: &mut Ctx, recipe: &str) -> Option<String> {
    let value = RECIPES.get(recipe)?;
    let kind = recipe.split_once(':').map_or(recipe, |(kind, _)| kind);
    let title = match kind {
        "arcane" => "thaumrust_4.recipe.arcane",
        "crafting" => "thaumrust_4.recipe.crafting",
        "crucible" => "thaumrust_4.recipe.crucible",
        "infusion" => "thaumrust_4.recipe.infusion",
        "infusion_enchantment" => "thaumrust_4.recipe.infusion_enchantment",
        _ => return None,
    };
    let heading = ctx.lang(title);
    ctx.centred(&heading, 0.0, DARK);
    match kind {
        "crafting" if value.get("ingredients").is_some() => {
            let parts = value.get("ingredients").and_then(|v| v.as_array());
            for (i, id) in parts
                .into_iter()
                .flatten()
                .filter_map(|v| v.as_str())
                .enumerate()
            {
                let at = [(i % 3) as f32, (i / 3) as f32];
                ctx.slot([8.0 + at[0] * 18.0, 22.0 + at[1] * 18.0], id);
            }
            ctx.slot([76.0, 40.0], &result_of(value));
            None
        }
        "arcane" | "crafting" => {
            let keys = value.get("key");
            let rows: Vec<String> = value
                .get("pattern")
                .and_then(|v| v.as_array())
                .map(|rows| {
                    rows.iter()
                        .filter_map(|r| r.as_str().map(str::to_string))
                        .collect()
                })
                .unwrap_or_default();
            for (r, row) in rows.iter().enumerate() {
                for (c, ch) in row.chars().take(3).enumerate() {
                    let id = keys
                        .and_then(|k| k.get(ch.to_string()))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    ctx.slot([8.0 + c as f32 * 18.0, 22.0 + r as f32 * 18.0], id);
                }
            }
            ctx.slot([76.0, 40.0], &result_of(value));
            ctx.aspects(value.get("vis"), 88.0);
            Some(str_of(value, "research")).filter(|key| !key.is_empty())
        }
        "crucible" => {
            ctx.slot([20.0, 24.0], &str_of(value, "catalyst"));
            ctx.slot([72.0, 24.0], &result_of(value));
            ctx.aspects(value.get("aspects"), 70.0);
            Some(str_of(value, "research"))
        }
        "infusion" => {
            ctx.slot([44.0, 124.0], &result_of(value));
            ctx.slot([44.0, 54.0], &str_of(value, "centre"));
            ring(ctx, value, [52.0, 62.0]);
            ctx.aspects(value.get("aspects"), 142.0);
            instability(ctx, value, 166.0);
            Some(str_of(value, "research"))
        }
        _ => {
            let id = str_of(value, "enchantment").replace(':', ".");
            let enchant = ctx.lang(&format!("enchantment.{id}"));
            ctx.centred(&enchant, 16.0, DARK);
            ring(ctx, value, [52.0, 62.0]);
            ctx.aspects(value.get("aspects"), 142.0);
            instability(ctx, value, 166.0);
            Some(str_of(value, "research"))
        }
    }
}

pub fn draw(
    draw: &mut dyn DrawContext,
    host: &dyn ClientHost,
    entry: &Entry,
    left: usize,
    origin: [f32; 2],
    mouse: [f32; 2],
) -> (Option<Hover>, usize) {
    let mut ctx = Ctx {
        draw,
        host,
        origin,
        mouse,
        hover: None,
    };
    let sheets = sheets(&mut ctx, entry);
    for (side, column) in COLUMN.into_iter().enumerate() {
        let Some(sheet) = sheets.get(left + side) else {
            continue;
        };
        ctx.origin = [origin[0] + column, origin[1] + 16.0];
        match sheet {
            Sheet::Text(lines) => {
                let mut y = 0.0;
                if left + side == 0 {
                    let title = ctx.lang(&format!("research.thaumrust_4.{}.title", entry.key));
                    ctx.centred(&title, 0.0, DARK);
                    y = LINE * TITLE_LINES as f32;
                }
                for line in lines {
                    ctx.text(line, [0.0, y], INK);
                    y += LINE;
                }
            }
            Sheet::Recipe(recipe) => {
                if let Some(key) = recipe_page(&mut ctx, recipe) {
                    let [x, y] = [mouse[0] - ctx.origin[0], mouse[1] - ctx.origin[1]];
                    if (0.0..WIDTH).contains(&x) && (0.0..14.0).contains(&y) && ctx.hover.is_none()
                    {
                        ctx.hover = Some(Hover::Research(key));
                    }
                }
            }
        }
    }
    (ctx.hover, sheets.len())
}
