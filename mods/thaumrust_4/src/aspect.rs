#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aspect {
    pub tag: &'static str,
    pub colour: u32,
    pub blend: u32,
    pub parts: Option<(&'static str, &'static str)>,
}

const fn prim(tag: &'static str, colour: u32, blend: u32) -> Aspect {
    Aspect {
        tag,
        colour,
        blend,
        parts: None,
    }
}

const fn comp(
    tag: &'static str,
    colour: u32,
    blend: u32,
    a: &'static str,
    b: &'static str,
) -> Aspect {
    Aspect {
        tag,
        colour,
        blend,
        parts: Some((a, b)),
    }
}

pub const ASPECTS: &[Aspect] = &[
    prim("aer", 0xFFFF7E, 1),
    prim("terra", 0x56C000, 1),
    prim("ignis", 0xFF5A01, 1),
    prim("aqua", 0x3CD4FC, 1),
    prim("ordo", 0xD5D4EC, 1),
    prim("perditio", 0x404040, 771),
    comp("vacuos", 0x888888, 771, "aer", "perditio"),
    comp("lux", 0xFFF663, 1, "aer", "ignis"),
    comp("tempestas", 0xFFFFFF, 1, "aer", "aqua"),
    comp("motus", 0xCDCCF4, 1, "aer", "ordo"),
    comp("gelum", 0xE1FFFF, 1, "ignis", "perditio"),
    comp("vitreus", 0x80FFFF, 1, "terra", "ordo"),
    comp("victus", 0xDE0005, 1, "aqua", "terra"),
    comp("venenum", 0x89F000, 1, "aqua", "perditio"),
    comp("potentia", 0xC0FFFF, 1, "ordo", "ignis"),
    comp("permutatio", 0x578357, 1, "perditio", "ordo"),
    comp("metallum", 0xB5B5CD, 1, "terra", "vitreus"),
    comp("mortuus", 0x887788, 1, "victus", "perditio"),
    comp("volatus", 0xE7E7D7, 1, "aer", "motus"),
    comp("tenebrae", 0x222222, 1, "vacuos", "lux"),
    comp("spiritus", 0xEBEBFB, 1, "victus", "mortuus"),
    comp("sano", 0xFF2F34, 1, "victus", "ordo"),
    comp("iter", 0xE0585B, 1, "motus", "terra"),
    comp("alienis", 0x805080, 1, "vacuos", "tenebrae"),
    comp("praecantatio", 0x9700C0, 1, "vacuos", "potentia"),
    comp("auram", 0xFFC0FF, 1, "praecantatio", "aer"),
    comp("vitium", 0x800080, 1, "praecantatio", "perditio"),
    comp("limus", 0x01F800, 1, "victus", "aqua"),
    comp("herba", 0x01AC00, 1, "victus", "terra"),
    comp("arbor", 0x876531, 1, "aer", "herba"),
    comp("bestia", 0x9F6409, 1, "motus", "victus"),
    comp("corpus", 0xEE478D, 1, "mortuus", "bestia"),
    comp("exanimis", 0x3A4000, 1, "motus", "mortuus"),
    comp("cognitio", 0xFFC2B3, 1, "ignis", "spiritus"),
    comp("sensus", 0x0FD9FF, 1, "aer", "spiritus"),
    comp("humanus", 0xFFD7C0, 1, "bestia", "cognitio"),
    comp("messis", 0xE1B371, 1, "herba", "humanus"),
    comp("perfodio", 0xDCD2D8, 1, "humanus", "terra"),
    comp("instrumentum", 0x4040EE, 1, "humanus", "ordo"),
    comp("meto", 0xEEAD82, 1, "messis", "instrumentum"),
    comp("telum", 0xC05050, 1, "instrumentum", "ignis"),
    comp("tutamen", 0x00C0C0, 1, "instrumentum", "terra"),
    comp("fames", 0x9A0305, 1, "victus", "vacuos"),
    comp("lucrum", 0xE6BE44, 1, "humanus", "fames"),
    comp("fabrico", 0x809D80, 1, "humanus", "instrumentum"),
    comp("pannus", 0xEAEAC2, 1, "instrumentum", "bestia"),
    comp("machina", 0x8080A0, 1, "motus", "instrumentum"),
    comp("vinculum", 0x9A8080, 1, "motus", "perditio"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AspectList {
    entries: Vec<(String, i32)>,
}

impl AspectList {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add(&mut self, tag: &str, amount: i32) {
        match self.entries.iter_mut().find(|(t, _)| t.as_str() == tag) {
            Some((_, n)) => *n += amount,
            None => self.entries.push((tag.to_owned(), amount)),
        }
    }

    pub fn merge(&mut self, other: &AspectList) {
        for (tag, amount) in other.iter() {
            self.add(tag, amount);
        }
    }

    pub fn remove(&mut self, tag: &str, amount: i32) -> bool {
        if self.amount(tag) < amount {
            return false;
        }
        self.add(tag, -amount);
        self.retain_positive();
        true
    }

    pub fn amount(&self, tag: &str) -> i32 {
        self.entries
            .iter()
            .find(|(t, _)| t.as_str() == tag)
            .map_or(0, |(_, n)| *n)
    }

    pub fn highest(&self) -> Option<(&str, i32)> {
        let mut best: Option<(&str, i32)> = None;
        for (tag, amount) in self.iter() {
            if best.is_none_or(|(_, b)| amount > b) {
                best = Some((tag, amount));
            }
        }
        best
    }

    pub fn visible_size(&self) -> i32 {
        self.entries.iter().map(|(_, n)| n).sum()
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, i32)> + '_ {
        self.entries.iter().map(|(t, n)| (t.as_str(), *n))
    }

    pub fn retain_positive(&mut self) {
        self.entries.retain(|(_, n)| *n > 0);
    }

    pub fn capped(mut self, max: i32) -> Self {
        for (_, n) in &mut self.entries {
            *n = (*n).min(max);
        }
        self
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

pub fn find(tag: &str) -> Option<&'static Aspect> {
    ASPECTS.iter().find(|a| a.tag == tag)
}

pub fn is_primal(tag: &str) -> bool {
    find(tag).is_some_and(|a| a.parts.is_none())
}

pub fn shown_name(tag: &str) -> String {
    let mut chars = tag.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

pub fn combine(a: &str, b: &str) -> Option<&'static str> {
    ASPECTS
        .iter()
        .find(|x| matches!(x.parts, Some((p, q)) if (p == a && q == b) || (p == b && q == a)))
        .map(|x| x.tag)
}

pub fn reduce(list: &AspectList) -> AspectList {
    let mut out = AspectList::new();
    for (tag, amount) in list.iter() {
        spread(tag, amount, &mut out);
    }
    out
}

fn spread(tag: &str, amount: i32, out: &mut AspectList) {
    match find(tag).and_then(|a| a.parts) {
        Some((p, q)) => {
            spread(p, amount, out);
            spread(q, amount, out);
        }
        None => out.add(tag, amount),
    }
}
