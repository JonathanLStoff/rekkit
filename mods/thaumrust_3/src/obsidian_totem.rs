pub const BLOCK: &str = "thaumrust_3:obsidian_totem";
const PART: &str = "part";
const CARVING: &str = "carving";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Single,

    Body,

    Top(u8),
}

impl Look {
    pub fn of(totem_above: bool, totem_below: bool, pos: [i32; 3]) -> Self {
        match (totem_above, totem_below) {
            (true, _) => Self::Body,
            (false, true) => Self::Top(arrangement(pos)),
            (false, false) => Self::Single,
        }
    }

    pub fn state(self) -> String {
        let (part, carving) = match self {
            Self::Single => ("single", 0),
            Self::Body => ("body", 0),
            Self::Top(arrangement) => ("top", arrangement),
        };
        format!("{BLOCK}[{PART}={part},{CARVING}={carving}]")
    }
}

fn arrangement(pos: [i32; 3]) -> u8 {
    let north = 2 + pos.iter().map(|along| along % 4).sum::<i32>();
    match north {
        0.. => (north % 4) as u8,
        -1 => 4,
        -2 => 5,
        _ => [7, 8, 9, 6][(-north % 4) as usize],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MODELS: [[i32; 4]; 10] = [
        [0, 1, 2, 3],
        [1, 2, 3, 0],
        [2, 3, 0, 1],
        [3, 0, 1, 2],
        [1, 0, 1, 2],
        [2, 1, 0, 1],
        [3, 2, 1, 0],
        [0, 3, 2, 1],
        [1, 0, 3, 2],
        [2, 1, 0, 3],
    ];

    #[test]
    fn every_side_has_the_originals_carving() {
        let mut seen = [false; 10];
        for x in -5..=5 {
            for y in -5..=5 {
                for z in -5..=5 {
                    let number = usize::from(arrangement([x, y, z]));
                    let expected =
                        [2, 3, 4, 5].map(|side: i32| ((side + x % 4 + z % 4 + y % 4) % 4).abs());
                    assert_eq!(MODELS[number], expected, "at {x} {y} {z}");
                    seen[number] = true;
                }
            }
        }
        assert_eq!(seen, [true; 10]);
    }

    #[test]
    fn the_models_have_the_same_carvings() {
        for (number, carvings) in MODELS.iter().enumerate() {
            let path = format!(
                "{}/content/assets/thaumrust_3/models/block/obsidian_totem_carved_{number}.json",
                env!("CARGO_MANIFEST_DIR")
            );
            let model = std::fs::read_to_string(&path).expect(&path);
            for (side, carving) in ["north", "south", "west", "east"].iter().zip(carvings) {
                let face =
                    format!("\"{side}\": \"thaumrust_3:block/obsidian_totem_carving_{carving}\"");
                assert!(model.contains(&face), "{path}: {face}");
            }
        }
    }

    #[test]
    fn only_the_top_of_a_stack_is_carved() {
        let pos = [1, 64, 0];
        assert_eq!(Look::of(false, false, pos), Look::Single);
        assert_eq!(Look::of(true, false, pos), Look::Body);
        assert_eq!(Look::of(true, true, pos), Look::Body);
        assert_eq!(Look::of(false, true, pos), Look::Top(3));

        assert_eq!(Look::of(false, true, [2, 64, 0]), Look::Top(0));
    }

    #[test]
    fn states_have_names() {
        for (look, name) in [
            (Look::Single, "part=single,carving=0"),
            (Look::Body, "part=body,carving=0"),
            (Look::Top(7), "part=top,carving=7"),
        ] {
            assert_eq!(look.state(), format!("{BLOCK}[{name}]"));
        }
    }
}
