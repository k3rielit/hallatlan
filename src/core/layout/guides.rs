use super::{Grid, Point};

const MARK_GAP_UM: i64 = 500;
const MARK_LENGTH_UM: i64 = 5_000;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Guides {
    /// Short marks in the margins, outside the cards.
    #[default]
    Marks,
    /// Lines along every cut.
    Lines,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub from: Point,
    pub to: Point,
}

impl Guides {
    pub fn lines(self, grid: &Grid) -> Vec<Line> {
        let across = cuts(grid.origin.x, grid.card.width, grid.gutter, grid.columns);
        let down = cuts(grid.origin.y, grid.card.height, grid.gutter, grid.rows);
        let spans = |margin: i64, end: i64, sheet: i64| match self {
            Self::Marks => {
                let tip = grid.min_margin.max(margin - MARK_GAP_UM - MARK_LENGTH_UM);

                // The margins are equal up to a rounding micrometre, which must not matter for a cutting mark.
                vec![(tip, margin - MARK_GAP_UM), (end + MARK_GAP_UM, sheet - tip)]
            }
            Self::Lines => vec![(margin, end)],
            Self::None => Vec::new(),
        };

        let vertical = spans(grid.origin.y, down[down.len() - 1], grid.sheet.height)
            .into_iter()
            .filter(|(from, to)| to > from)
            .flat_map(|(from, to)| {
                across.iter().map(move |x| Line {
                    from: Point { x: *x, y: from },
                    to: Point { x: *x, y: to },
                })
            });
        let horizontal = spans(grid.origin.x, across[across.len() - 1], grid.sheet.width)
            .into_iter()
            .filter(|(from, to)| to > from)
            .flat_map(|(from, to)| {
                down.iter().map(move |y| Line {
                    from: Point { x: from, y: *y },
                    to: Point { x: to, y: *y },
                })
            });

        vertical.chain(horizontal).collect()
    }
}

/// Both edges of every card along one axis. Without a gutter, neighbours share a cut.
fn cuts(origin: i64, card: i64, gutter: i64, count: i64) -> Vec<i64> {
    let mut cuts: Vec<i64> = (0..count)
        .map(|index| origin + index * (card + gutter))
        .flat_map(|start| [start, start + card])
        .collect();
    cuts.dedup();

    cuts
}
