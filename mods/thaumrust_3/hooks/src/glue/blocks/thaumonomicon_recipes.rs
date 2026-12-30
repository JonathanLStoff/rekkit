//! The Thaumonomicon's pages for the arcane worktable, the infusion altar, the crafting table and structures. Their
//! rules are in `tc::thaumonomicon_recipes`; the frame, the tooltips and the click on an ingredient are
//! `thaumonomicon_pages`'s. Client only, but for [`sync`].

use super::thaumonomicon_pages::{self as pages, PageDraw, recipe_stack};
use crate::glue::client::aspect_icon::AspectIcon;
use crate::glue::{net, recipe_types};
use mod_api::client::hud_layout::PoseOp;
use mod_api::*;
use tc::recipes::grid::Ingredient;
use tc::research::book::{Kind, structures};
use tc::thaumonomicon_recipes::structure::{self, Post};
use tc::thaumonomicon_recipes::{Shown, Workbench, aspects_at, stamp};

const OVERLAY: &str = "thaumrust_3:gui/gui_researchbook_overlay";

pub fn register(_r: &mut dyn Registrar) {
    pages::draw_recipes_with(draw);
}

/// For `datapack_sync`: without it a client does not see what a world's data packs change in crafting recipes.
pub fn sync(event: &mut DatapackSyncEvent<'_>) {
    event.recipe_types.push(Workbench::TYPE.to_owned());
}

fn draw(page: &mut PageDraw<'_>, kind: Kind, key: &str) {
    match kind {
        Kind::Arcane | Kind::Infusion => grid_page(page, kind, key),
        Kind::Crafting => workbench_page(page, key),
        Kind::Compound => structure_page(page, key),
        // Crucible pages are `thaumonomicon_pages`'s own.
        Kind::Crucible => {}
    }
}

fn grid_page(page: &mut PageDraw<'_>, kind: Kind, key: &str) {
    let book = recipe_types::client_book(page.host);
    let Some(shown) = Shown::find(&book, kind, key, page.cycle) else {
        return;
    };
    page.heading(kind.title());
    for picture in shown.layout.pictures {
        page.overlay(picture.part, picture.at);
    }
    if let Some(stack) = recipe_stack(page.host, shown.recipe.output()) {
        page.result(&stack, shown.layout.result_at);
    }
    page.line(&shown.cost_line(), shown.layout.cost_at);
    for (at, wanted) in shown.ingredients() {
        if let Some(stack) = ingredient_stack(page, wanted) {
            page.ingredient(&stack, at);
        }
    }
    if stamp::is_on(kind, key, net::client_config(page.host).allow_warded_stone) {
        draw_stamp(page);
    }
    let aspects = shown.aspects().map(|list| list.sorted_by_name());
    let aspects = aspects.unwrap_or_default();
    for (at, (aspect, amount)) in aspects_at(aspects.len()).zip(aspects) {
        let icon = AspectIcon {
            amount,
            grey: true,
            ..AspectIcon::new(aspect)
        };
        let to = page.place(at);
        icon.draw(page.draw, to);
        if page.is_pointed(at) {
            page.aspect_tip(aspect);
        }
    }
}

fn workbench_page(page: &mut PageDraw<'_>, key: &str) {
    let recipes = page.host.recipes_of_type(Workbench::TYPE);
    let by_id = |id: &str| recipes.iter().find(|recipe| recipe.id == id);
    let Some(recipe) = Workbench::find(key, page.cycle, by_id) else {
        return;
    };
    let Some(shown) = Workbench::read(&recipe.json) else {
        return;
    };
    page.heading(shown.title);
    for picture in Workbench::PICTURES {
        page.overlay(picture.part, picture.at);
    }
    if let Some(stack) = recipe.results.first() {
        page.result(stack, Workbench::RESULT_AT);
    }
    for (at, wanted) in shown.cells.into_iter().zip(&recipe.ingredients) {
        let item = page.cycle.shown(&wanted.order);
        if let Some(stack) = item.and_then(|item| plain_stack(page.host, item)) {
            page.ingredient(&stack, at);
        }
    }
}

fn structure_page(page: &mut PageDraw<'_>, key: &str) {
    let Some(built) = structures().get(key) else {
        return;
    };
    page.heading(Kind::Compound.title());
    let ground = structure::ground(built);
    page.overlay(ground.part, ground.at);
    if let Some((sign, line, at)) = structure::cost(built) {
        page.overlay(sign.part, sign.at);
        page.line(&line, at);
    }
    let posts = structure::posts(built);
    let (front, behind): (Vec<Post>, Vec<Post>) = posts.into_iter().partition(|post| post.in_front);
    draw_posts(page, &behind);
    let mut on_lava = false;
    for block in built.placed() {
        let at = [block.x, block.y];
        if let Some(stack) = plain_stack(page.host, block.block) {
            page.ingredient(&stack, at);
        } else if block.block == structure::LAVA {
            draw_lava(page, at);
            on_lava |= page.is_pointed(at);
        }
    }
    draw_posts(page, &front);
    if on_lava {
        let name = page.host.translate(structure::LAVA_NAME);
        page.name_tip(Text::literal(name.unwrap_or_else(|| "Lava".to_owned())));
    }
}

fn draw_posts(page: &mut PageDraw<'_>, posts: &[Post]) {
    // The picture has 2 pixels to a unit, and is drawn at double size.
    let from = structure::POST.map(|unit| (unit * 2) as f32);
    let [left, top] = page.place([0, 0]);
    for post in posts {
        let to = [left + post.at[0], top + post.at[1], from[2], from[3]];
        page.draw.sprite(OVERLAY, from, to, None);
    }
}

/// Lava has no item: its first picture, flat, as the original's icon of the block was.
fn draw_lava(page: &mut PageDraw<'_>, at: [i32; 2]) {
    let [x, y] = page.place(at);
    let first = [0.0, 0.0, 16.0, 16.0];
    let to = [x, y, 16.0, 16.0];
    if !page.draw.sprite(structure::LAVA_PICTURE, first, to, None) {
        page.draw.fluid(structure::LAVA, [x, y], 16.0);
    }
}

fn plain_stack(host: &dyn ClientHost, id: &str) -> Option<ItemStack> {
    ItemStack::new(host.item_key(&Identifier::parse(id).ok()?)?, 1)
}

/// What to show for an ingredient: of a tag the item whose turn it is.
fn ingredient_stack(page: &PageDraw<'_>, wanted: &Ingredient) -> Option<ItemStack> {
    let host = page.host;
    let item = match wanted.item.strip_prefix('#') {
        Some(tag) => {
            let tag = host.tags().key(&Identifier::parse(tag).ok()?)?;
            *page.cycle.shown(&host.tags().items(tag)?)?
        }
        None => host.item_key(&Identifier::parse(&wanted.item).ok()?)?,
    };
    ItemStack::new(item, 1)
}

fn draw_stamp(page: &mut PageDraw<'_>) {
    let [x, y] = page.place(stamp::AT);
    let turned = vec![
        PoseOp::Translate(x, y),
        PoseOp::Rotate(stamp::DEGREES.to_radians()),
        PoseOp::Scale(stamp::SCALE, stamp::SCALE),
    ];
    let draws = [
        GuiDraw::Push(turned),
        GuiDraw::Text {
            text: Text::literal(stamp::TEXT),
            x: 0,
            y: 0,
            color: stamp::COLOR,
            shadow: false,
        },
        GuiDraw::Pop,
    ];
    if let Err(error) = page.draw.gui_paint(&draws) {
        log::error!("the stamp of a Thaumonomicon page was not drawn: {error:?}");
    }
}
