//! The crafting grid and the matching that arcane and infusion recipes share.

use std::collections::BTreeMap;

/// Columns, and rows, of the grid.
pub const GRID_SIZE: usize = 3;

/// NBT tags by name. A value is its text with the type suffix (`1b`, `1`), so
/// that equal text means equal type and value.
pub type Tags = BTreeMap<String, String>;

/// What lies in a grid cell. Matching never looks at the stack size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GridItem {
    pub item: String,
    pub damage: u16,
    pub tags: Tags,
}

impl GridItem {
    pub fn new(item: impl Into<String>, damage: u16) -> Self {
        Self {
            item: item.into(),
            damage,
            tags: Tags::new(),
        }
    }

    pub fn with_tag(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.insert(name.into(), value.into());
        self
    }
}

/// What a recipe asks for in one cell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ingredient {
    pub item: String,
    /// `None` takes any damage (-1 in the original).
    pub damage: Option<u16>,
    /// Tags the input must have; it may have others too.
    pub tags: Tags,
}

impl Ingredient {
    pub fn new(item: impl Into<String>, damage: u16) -> Self {
        Self {
            item: item.into(),
            damage: Some(damage),
            tags: Tags::new(),
        }
    }

    pub fn any_damage(item: impl Into<String>) -> Self {
        Self {
            item: item.into(),
            damage: None,
            tags: Tags::new(),
        }
    }

    pub fn with_tag(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.tags.insert(name.into(), value.into());
        self
    }

    pub fn matches(&self, input: &GridItem) -> bool {
        self.matches_item(input)
            && self
                .tags
                .iter()
                .all(|(name, value)| input.tags.get(name) == Some(value))
    }

    /// Item and damage only.
    fn matches_item(&self, input: &GridItem) -> bool {
        self.item == input.item && self.damage.is_none_or(|damage| damage == input.damage)
    }
}

/// The 3x3 grid, row by row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CraftGrid {
    pub cells: [Option<GridItem>; GRID_SIZE * GRID_SIZE],
}

impl CraftGrid {
    fn get(&self, column: usize, row: usize) -> Option<&GridItem> {
        self.cells[column + row * GRID_SIZE].as_ref()
    }
}

/// A shaped recipe's pattern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    width: usize,
    height: usize,
    /// `width * height` cells, row by row.
    cells: Vec<Option<Ingredient>>,
}

impl Pattern {
    /// Builds a pattern from rows of symbols. A symbol that is not in `symbols`
    /// is an empty cell, and short rows are filled up with empty cells.
    pub fn new(rows: &[&str], symbols: &[(char, Ingredient)]) -> Self {
        let width = rows
            .iter()
            .map(|row| row.chars().count())
            .max()
            .unwrap_or(0);
        let ingredient = |symbol: char| {
            symbols
                .iter()
                .find(|(known, _)| *known == symbol)
                .map(|(_, ingredient)| ingredient.clone())
        };
        let cells = rows
            .iter()
            .flat_map(|row| row.chars().chain(std::iter::repeat(' ')).take(width))
            .map(ingredient)
            .collect();
        Self {
            width,
            height: rows.len(),
            cells,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// The ingredients, row by row.
    pub fn cells(&self) -> &[Option<Ingredient>] {
        &self.cells
    }

    /// Whether the grid holds the pattern, as drawn or mirrored left to right,
    /// at any offset, with every other cell empty.
    pub fn matches(&self, grid: &CraftGrid) -> bool {
        if self.width > GRID_SIZE || self.height > GRID_SIZE {
            return false;
        }
        (0..=GRID_SIZE - self.width).any(|left| {
            (0..=GRID_SIZE - self.height).any(|top| {
                self.matches_at(grid, left, top, true) || self.matches_at(grid, left, top, false)
            })
        })
    }

    fn matches_at(&self, grid: &CraftGrid, left: usize, top: usize, mirrored: bool) -> bool {
        (0..GRID_SIZE).all(|row| {
            (0..GRID_SIZE).all(|column| {
                let wanted = self.wanted_at(column, row, left, top, mirrored);
                match (wanted, grid.get(column, row)) {
                    (None, None) => true,
                    (Some(ingredient), Some(input)) => ingredient.matches(input),
                    _ => false,
                }
            })
        })
    }

    /// The ingredient for a grid cell with the pattern's corner at `left`, `top`.
    fn wanted_at(
        &self,
        column: usize,
        row: usize,
        left: usize,
        top: usize,
        mirrored: bool,
    ) -> Option<&Ingredient> {
        let x = column.checked_sub(left).filter(|x| *x < self.width)?;
        let y = row.checked_sub(top).filter(|y| *y < self.height)?;
        let x = if mirrored { self.width - 1 - x } else { x };
        self.cells[x + y * self.width].as_ref()
    }
}

/// Whether each filled cell uses up one ingredient and none is left over.
pub fn matches_shapeless(ingredients: &[Ingredient], grid: &CraftGrid) -> bool {
    uses_up(ingredients, grid, Ingredient::matches)
}

/// Shapeless, but each input must carry at least one of `tags`. The tags of the
/// ingredients themselves are not looked at, as in the original.
pub fn matches_shapeless_with_tags(
    ingredients: &[Ingredient],
    tags: &[(String, String)],
    grid: &CraftGrid,
) -> bool {
    uses_up(ingredients, grid, |ingredient, input| {
        ingredient.matches_item(input)
            && tags
                .iter()
                .any(|(name, value)| input.tags.get(name) == Some(value))
    })
}

/// Each input takes the first ingredient left that fits it. As in the original
/// there is no second try, so an ingredient that takes any damage can use up the
/// input a later, stricter one needed.
fn uses_up(
    ingredients: &[Ingredient],
    grid: &CraftGrid,
    fits: impl Fn(&Ingredient, &GridItem) -> bool,
) -> bool {
    let mut left: Vec<&Ingredient> = ingredients.iter().collect();
    for input in grid.cells.iter().flatten() {
        let Some(found) = left.iter().position(|ingredient| fits(ingredient, input)) else {
            return false;
        };
        left.remove(found);
    }
    left.is_empty()
}

/// Whether a recipe's research is done. An empty key needs none.
pub fn is_unlocked(research: &str, is_complete: impl Fn(&str) -> bool) -> bool {
    research.is_empty() || is_complete(research)
}

#[cfg(test)]
pub(crate) mod test_grid {
    use super::*;

    /// A grid from three rows of three symbols; a space is an empty cell.
    pub fn grid(rows: [&str; 3], symbols: &[(char, GridItem)]) -> CraftGrid {
        let mut grid = CraftGrid::default();
        for (cell, symbol) in grid.cells.iter_mut().zip(rows.concat().chars()) {
            *cell = (symbol != ' ').then(|| {
                let (_, item) = symbols.iter().find(|(known, _)| *known == symbol).unwrap();
                item.clone()
            });
        }
        grid
    }
}

#[cfg(test)]
mod tests {
    use super::test_grid::grid;
    use super::*;

    fn key_pattern() -> Pattern {
        Pattern::new(
            &["NNI", "N"],
            &[
                ('N', Ingredient::new("nugget", 0)),
                ('I', Ingredient::new("ingot", 0)),
            ],
        )
    }

    fn key_grid(rows: [&str; 3]) -> CraftGrid {
        grid(
            rows,
            &[
                ('N', GridItem::new("nugget", 0)),
                ('I', GridItem::new("ingot", 0)),
            ],
        )
    }

    #[test]
    fn shaped_matches_in_both_rows_and_mirrored() {
        let pattern = key_pattern();
        assert_eq!((pattern.width(), pattern.height()), (3, 2));
        for rows in [
            ["NNI", "N  ", "   "],
            ["   ", "NNI", "N  "],
            ["INN", "  N", "   "],
            ["   ", "INN", "  N"],
        ] {
            assert!(pattern.matches(&key_grid(rows)), "{rows:?}");
        }
    }

    #[test]
    fn shaped_refuses_other_layouts_and_extra_items() {
        for rows in [
            ["N  ", "NNI", "   "],
            ["NNI", "   ", "N  "],
            ["NNI", "N  ", "  N"],
            ["NNI", "   ", "   "],
            ["   ", "   ", "   "],
        ] {
            assert!(!key_pattern().matches(&key_grid(rows)), "{rows:?}");
        }
    }

    #[test]
    fn a_small_pattern_matches_at_every_offset() {
        let pattern = Pattern::new(&["N"], &[('N', Ingredient::new("nugget", 0))]);
        for cell in 0..9 {
            let mut one = CraftGrid::default();
            one.cells[cell] = Some(GridItem::new("nugget", 0));
            assert!(pattern.matches(&one), "cell {cell}");
        }
    }

    #[test]
    fn a_pattern_larger_than_the_grid_never_matches() {
        let pattern = Pattern::new(&["NNNN"], &[('N', Ingredient::new("nugget", 0))]);
        assert!(!pattern.matches(&key_grid(["NNN", "N  ", "   "])));
    }

    #[test]
    fn damage_counts_unless_any_will_do() {
        assert!(Ingredient::new("dye", 14).matches(&GridItem::new("dye", 14)));
        assert!(!Ingredient::new("dye", 14).matches(&GridItem::new("dye", 1)));
        assert!(Ingredient::any_damage("dye").matches(&GridItem::new("dye", 1)));
        assert!(!Ingredient::any_damage("dye").matches(&GridItem::new("wool", 1)));
    }

    #[test]
    fn wanted_tags_must_be_equal_and_others_are_allowed() {
        let wanted = Ingredient::new("jar", 0).with_tag("tier", "1b");
        let jar = GridItem::new("jar", 0);
        assert!(!wanted.matches(&jar));
        assert!(!wanted.matches(&jar.clone().with_tag("tier", "2b")));
        assert!(!wanted.matches(&jar.clone().with_tag("tier", "1")));
        let tagged = jar.with_tag("tier", "1b").with_tag("name", "\"Jar\"");
        assert!(wanted.matches(&tagged));
        assert!(Ingredient::new("jar", 0).matches(&tagged));
    }

    #[test]
    fn shapeless_uses_every_ingredient_once() {
        let ingredients = [Ingredient::new("ingot", 0), Ingredient::new("nugget", 0)];
        let matches = |rows| matches_shapeless(&ingredients, &key_grid(rows));
        assert!(matches(["N  ", "   ", "  I"]));
        assert!(matches(["I  ", " N ", "   "]));
        assert!(!matches(["N  ", "   ", "   "]));
        assert!(!matches(["NN ", "   ", "  I"]));
        assert!(!matches(["NN ", "   ", "   "]));
    }

    #[test]
    fn shapeless_takes_the_first_ingredient_that_fits() {
        let dyes = [
            ('a', GridItem::new("dye", 1)),
            ('b', GridItem::new("dye", 2)),
        ];
        let ingredients = [Ingredient::any_damage("dye"), Ingredient::new("dye", 1)];
        let matches = |rows| matches_shapeless(&ingredients, &grid(rows, &dyes));
        assert!(matches(["ba ", "   ", "   "]));
        assert!(!matches(["ab ", "   ", "   "]));
    }

    #[test]
    fn the_tag_kind_needs_a_listed_tag_on_every_input() {
        let ingredients = [Ingredient::new("core", 0), Ingredient::any_damage("shard")];
        let listed = [("a", "1"), ("b", "2")].map(|(n, v)| (n.to_owned(), v.to_owned()));
        let matches = |core: GridItem, shard: GridItem| {
            let grid = grid(["c  ", "  s", "   "], &[('c', core), ('s', shard)]);
            matches_shapeless_with_tags(&ingredients, &listed, &grid)
        };
        let core = GridItem::new("core", 0);
        let shard = GridItem::new("shard", 3);
        let core_a = core.clone().with_tag("a", "1");
        assert!(matches(core_a.clone(), shard.clone().with_tag("b", "2")));
        assert!(!matches(core_a.clone(), shard.clone()));
        assert!(!matches(core_a, shard.clone().with_tag("b", "1")));
        assert!(!matches(core, shard));
    }

    #[test]
    fn only_a_recipe_with_a_key_needs_research() {
        assert!(is_unlocked("", |_| false));
        assert!(is_unlocked("TALLOW", |key| key == "TALLOW"));
        assert!(!is_unlocked("TALLOW", |key| key == "GOLEMFAST"));
    }
}
