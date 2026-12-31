#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cell {
    Pencil,
    Crayon { colour: i32, uses: f32 },
    Paper,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glasses {
    Pencil,
    Crayon(i32),
}

pub fn glasses(cells: impl IntoIterator<Item = Cell>) -> Option<Glasses> {
    let (mut paper, mut made) = (false, None);
    for cell in cells {
        let kind = match cell {
            Cell::Paper if !paper => {
                paper = true;
                continue;
            }
            Cell::Pencil => Glasses::Pencil,
            Cell::Crayon { colour, uses } if uses >= 1.0 => Glasses::Crayon(colour),
            _ => return None,
        };
        if made.replace(kind).is_some() {
            return None;
        }
    }
    made.filter(|_| paper)
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Cell = Cell::Crayon {
        colour: 7,
        uses: 1.0,
    };

    #[test]
    fn paper_and_one_to_draw_with() {
        assert_eq!(glasses([Cell::Paper, Cell::Pencil]), Some(Glasses::Pencil));
        assert_eq!(glasses([RED, Cell::Paper]), Some(Glasses::Crayon(7)));
    }

    #[test]
    fn nothing_more_and_nothing_less() {
        for cells in [
            vec![],
            vec![Cell::Paper],
            vec![RED],
            vec![Cell::Paper, Cell::Paper, RED],
            vec![Cell::Paper, RED, RED],
            vec![Cell::Paper, RED, Cell::Pencil],
            vec![Cell::Paper, RED, Cell::Other],
        ] {
            assert_eq!(glasses(cells.clone()), None, "{cells:?}");
        }
    }

    #[test]
    fn a_used_up_crayon_makes_none() {
        let stub = Cell::Crayon {
            colour: 7,
            uses: 0.75,
        };
        assert_eq!(glasses([Cell::Paper, stub]), None);
    }
}
