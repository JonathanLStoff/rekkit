pub const MAX_RADIUS: i32 = 4;
pub const INERT: i32 = -1;
pub const DEFAULT_QUOTA: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anchor {
    pub owner: Option<u128>,
    pub owner_name: String,
    pub radius: i32,
    pub server_owned: bool,
}

impl Anchor {
    pub fn placed(owner: Option<(u128, String)>) -> Self {
        match owner {
            Some((id, name)) => Self {
                owner: Some(id),
                owner_name: name,
                radius: 0,
                server_owned: false,
            },
            None => Self {
                owner: None,
                owner_name: String::new(),
                radius: INERT,
                server_owned: false,
            },
        }
    }

    pub fn chunks(&self, center: [i32; 2]) -> Vec<[i32; 2]> {
        if self.radius < 0 {
            return Vec::new();
        }
        let r = self.radius;
        let mut out = Vec::with_capacity(area(r) as usize);
        for dx in -r..=r {
            for dz in -r..=r {
                out.push([center[0] + dx, center[1] + dz]);
            }
        }
        out
    }

    pub fn cost(&self) -> u32 {
        if self.server_owned || self.owner.is_none() {
            0
        } else {
            area(self.radius)
        }
    }

    pub fn can_edit(&self, viewer: u128, op: bool) -> bool {
        self.owner.is_some() && ((self.owner == Some(viewer) && !self.server_owned) || op)
    }
}

pub fn area(radius: i32) -> u32 {
    if radius < 0 {
        return 0;
    }
    let side = (2 * radius + 1) as u32;
    side * side
}

pub fn fitted(radius: i32, used_elsewhere: u32, limit: Option<u32>) -> i32 {
    let mut r = radius.min(MAX_RADIUS);
    while r > INERT {
        let fits = match limit {
            None => true,
            Some(l) => used_elsewhere + area(r) <= l,
        };
        if fits {
            return r;
        }
        r -= 1;
    }
    INERT
}

pub fn grown(anchor: &Anchor, used_total: u32, limit: Option<u32>) -> Option<i32> {
    if anchor.radius >= MAX_RADIUS {
        return None;
    }
    let next = anchor.radius + 1;
    let delta = area(next) - area(anchor.radius);
    let charge = if anchor.server_owned || anchor.owner.is_none() {
        0
    } else {
        delta
    };
    match limit {
        Some(l) if used_total + charge > l => None,
        _ => Some(next),
    }
}

pub fn shrunk(anchor: &Anchor) -> Option<i32> {
    if anchor.radius > 0 {
        Some(anchor.radius - 1)
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Less,
    More,
    Server,
}

impl Button {
    pub fn from_id(id: i32) -> Option<Self> {
        match id {
            3 => Some(Self::Less),
            4 => Some(Self::More),
            5 => Some(Self::Server),
            _ => None,
        }
    }
}

pub fn press(
    anchor: &mut Anchor,
    button: Button,
    viewer: (u128, &str),
    op: bool,
    used_total: u32,
    limit: Option<u32>,
) -> bool {
    if !anchor.can_edit(viewer.0, op) {
        return false;
    }
    match button {
        Button::Less => match shrunk(anchor) {
            Some(r) => {
                anchor.radius = r;
                true
            }
            None => false,
        },
        Button::More => match grown(anchor, used_total, limit) {
            Some(r) => {
                anchor.radius = r;
                true
            }
            None => false,
        },
        Button::Server => {
            if !op {
                return false;
            }
            if anchor.server_owned {
                anchor.server_owned = false;
                anchor.owner = Some(viewer.0);
                anchor.owner_name = viewer.1.to_string();
            } else {
                anchor.server_owned = true;
            }
            true
        }
    }
}
