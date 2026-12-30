//! Who sees, touches and stands on an imaginary block (`TileEntityImaginary.is` and each pair of
//! glasses' `checkBlock`). Client and server ask the same function.

/// What the player wears on the head.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Helmet {
    /// Nothing, or anything that is none of the four glasses.
    Other,
    Pencil,
    /// Crayon glasses and their colour.
    Crayon(i32),
    Technicolor,
    Serious,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drawing {
    /// None is drawn with the pencil.
    pub colour: Option<i32>,
    pub inverted: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sense {
    pub visible: bool,
    pub selectable: bool,
    pub solid: bool,
}

impl Sense {
    /// Mobs and things: the block is not there.
    pub const NOTHING: Self = Self {
        visible: false,
        selectable: false,
        solid: false,
    };

    /// The state of the block a player's client is given.
    pub fn view(self) -> View {
        match (self.solid, self.selectable) {
            (true, true) => View::Normal,
            (true, false) => View::SolidOnly,
            (false, _) => View::Ghost,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Normal,
    SolidOnly,
    Ghost,
}

impl View {
    pub fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::SolidOnly => "solid_only",
            Self::Ghost => "ghost",
        }
    }
}

/// What the block is to an entity: `player` is the helmet of a player, None for all others.
pub fn sense(player: Option<Helmet>, block: Drawing) -> Sense {
    let Some(helmet) = player else {
        return Sense::NOTHING;
    };
    let pencil = block.colour.is_none();
    let inverted = block.inverted;
    let (visible, touched) = match helmet {
        Helmet::Other => (inverted, inverted),
        Helmet::Pencil => (pencil != inverted, pencil != inverted),
        Helmet::Crayon(colour) => {
            let shows = (block.colour == Some(colour)) != inverted;
            (shows, shows)
        }
        Helmet::Technicolor => (true, inverted),
        Helmet::Serious => (true, true),
    };
    Sense {
        visible,
        selectable: touched,
        // Everybody stands on what the pencil drew, seen or not.
        solid: touched || pencil,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: i32 = 2_437_522;
    const HELMETS: [Helmet; 5] = [
        Helmet::Other,
        Helmet::Pencil,
        Helmet::Crayon(G),
        Helmet::Technicolor,
        Helmet::Serious,
    ];

    fn block(colour: Option<i32>, inverted: bool) -> Drawing {
        Drawing { colour, inverted }
    }

    #[test]
    fn who_sees_what() {
        // Visible, selectable and solid, by helmet.
        let table = [
            (block(None, false), ["..x", "xxx", "..x", "x.x", "xxx"]),
            (block(None, true), ["xxx", "..x", "xxx", "xxx", "xxx"]),
            (block(Some(G), false), ["...", "...", "xxx", "x..", "xxx"]),
            (block(Some(5), false), ["...", "...", "...", "x..", "xxx"]),
            (block(Some(G), true), ["xxx", "xxx", "...", "xxx", "xxx"]),
            (block(Some(5), true), ["xxx", "xxx", "xxx", "xxx", "xxx"]),
        ];
        for (block, row) in table {
            for (helmet, expected) in HELMETS.into_iter().zip(row) {
                let Sense {
                    visible,
                    selectable,
                    solid,
                } = sense(Some(helmet), block);
                let got: String = [visible, selectable, solid]
                    .map(|yes| if yes { 'x' } else { '.' })
                    .iter()
                    .collect();
                assert_eq!(got, expected, "{helmet:?} on {block:?}");
            }
        }
    }

    #[test]
    fn mobs_and_things_meet_nothing() {
        for colour in [None, Some(G)] {
            for inverted in [false, true] {
                assert_eq!(sense(None, block(colour, inverted)), Sense::NOTHING);
            }
        }
    }

    #[test]
    fn black_glasses_do_not_show_the_pencil() {
        assert!(!sense(Some(Helmet::Crayon(0)), block(None, false)).visible);
        assert!(sense(Some(Helmet::Crayon(0)), block(Some(0), false)).visible);
    }

    #[test]
    fn the_view_of_each() {
        let view = |helmet, colour, inverted| sense(helmet, block(colour, inverted)).view();
        assert_eq!(view(Some(Helmet::Pencil), None, false), View::Normal);
        assert_eq!(view(Some(Helmet::Other), None, false), View::SolidOnly);
        assert_eq!(
            view(Some(Helmet::Technicolor), None, false),
            View::SolidOnly
        );
        assert_eq!(view(Some(Helmet::Other), Some(G), false), View::Ghost);
        assert_eq!(view(None, None, true), View::Ghost);
    }
}
