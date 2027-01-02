use crate::aspect::AspectList;

pub const WILDCARD: u16 = 32767;
pub const CAP: i32 = 64;
pub const DEPTH: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecipeKind {
    Crucible,
    Arcane,
    Infusion,
    Crafting,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ingredient {
    pub id: String,
    pub meta: u16,
    pub container: Option<(String, u16)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recipe {
    pub kind: RecipeKind,
    pub output: i32,
    pub ingredients: Vec<Ingredient>,
    pub aspects: AspectList,
}

pub trait TagSource {
    fn exact(&self, id: &str, meta: u16) -> Option<AspectList>;
    fn ranged(&self, id: &str, meta: u16) -> Option<AspectList>;
    fn recipes(&self, id: &str, meta: u16) -> Vec<Recipe>;
}

pub fn object_tags<S: TagSource + ?Sized>(src: &S, id: &str, meta: u16) -> Option<AspectList> {
    tags_in(src, id, meta, &mut Vec::new())
}

fn tags_in<S: TagSource + ?Sized>(
    src: &S,
    id: &str,
    meta: u16,
    history: &mut Vec<(String, u16)>,
) -> Option<AspectList> {
    registered(src, id, meta)
        .or_else(|| derive(src, id, meta, history))
        .map(|list| list.capped(CAP))
}

fn registered<S: TagSource + ?Sized>(src: &S, id: &str, meta: u16) -> Option<AspectList> {
    src.exact(id, meta)
        .or_else(|| src.ranged(id, meta))
        .or_else(|| src.exact(id, WILDCARD))
        .or_else(|| {
            if meta == WILDCARD {
                (0u16..16).find_map(|m| src.exact(id, m))
            } else {
                None
            }
        })
}

fn derive<S: TagSource + ?Sized>(
    src: &S,
    id: &str,
    meta: u16,
    history: &mut Vec<(String, u16)>,
) -> Option<AspectList> {
    if history.len() >= DEPTH || history.iter().any(|(i, m)| i.as_str() == id && *m == meta) {
        return None;
    }
    history.push((id.to_owned(), meta));
    let out = by_recipes(src, id, meta, history);
    history.pop();
    out
}

fn by_recipes<S: TagSource + ?Sized>(
    src: &S,
    id: &str,
    meta: u16,
    history: &mut Vec<(String, u16)>,
) -> Option<AspectList> {
    let recipes = src.recipes(id, meta);
    if let Some(r) = recipes.iter().find(|r| r.kind == RecipeKind::Crucible) {
        return Some(crucible(src, r, history));
    }
    if let Some(r) = recipes
        .iter()
        .find(|r| matches!(r.kind, RecipeKind::Arcane | RecipeKind::Infusion))
    {
        return Some(infusion(src, r, history));
    }
    let mut best: Option<AspectList> = None;
    for r in recipes.iter().filter(|r| r.kind == RecipeKind::Crafting) {
        let list = from_ingredients(src, &r.ingredients, r.output, history);
        let size = list.visible_size();
        if size <= 0 {
            continue;
        }
        if best.as_ref().is_none_or(|b| size < b.visible_size()) {
            best = Some(list);
        }
    }
    best
}

fn crucible<S: TagSource + ?Sized>(
    src: &S,
    r: &Recipe,
    history: &mut Vec<(String, u16)>,
) -> AspectList {
    let mut out = match r.ingredients.first() {
        Some(catalyst) => tags_in(src, &catalyst.id, catalyst.meta, history).unwrap_or_default(),
        None => AspectList::new(),
    };
    add_shares(&mut out, r);
    out.retain_positive();
    out
}

fn infusion<S: TagSource + ?Sized>(
    src: &S,
    r: &Recipe,
    history: &mut Vec<(String, u16)>,
) -> AspectList {
    let mut out = from_ingredients(src, &r.ingredients, r.output, history);
    add_shares(&mut out, r);
    out.retain_positive();
    out
}

fn from_ingredients<S: TagSource + ?Sized>(
    src: &S,
    ingredients: &[Ingredient],
    output: i32,
    history: &mut Vec<(String, u16)>,
) -> AspectList {
    let mut mid = AspectList::new();
    for ing in ingredients {
        if let Some(tags) = tags_in(src, &ing.id, ing.meta, history) {
            mid.merge(&tags);
        }
        if let Some((cid, cmeta)) = &ing.container {
            if let Some(tags) = tags_in(src, cid, *cmeta, history) {
                for (tag, amount) in tags.iter() {
                    mid.add(tag, -amount);
                }
            }
        }
    }
    let count = output.max(1);
    let mut out = AspectList::new();
    for (tag, amount) in mid.iter() {
        out.add(tag, ((amount as f32) * 0.75) as i32 / count);
    }
    out.retain_positive();
    out
}

fn add_shares(out: &mut AspectList, r: &Recipe) {
    let count = r.output.max(1) as f64;
    for (tag, amount) in r.aspects.iter() {
        out.add(tag, ((amount as f64).sqrt() / count).floor() as i32);
    }
}
