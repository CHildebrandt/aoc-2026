use std::collections::HashSet;

use itertools::iproduct;
use utils::{grid::Grid, *};

#[derive(Debug, Clone, PartialEq)]
enum Cell {
    Ground,
    Tree,
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '.' => Cell::Ground,
            '#' => Cell::Tree,
            _ => panic!("Invalid character"),
        }
    }
}

fn part1(input: &str) -> usize {
    let grid = Grid::from_str(input, Cell::from);
    let max_len = grid.width().max(grid.height());
    grid.iter_positions().fold(0, |acc, pos| {
        acc + (1..max_len)
            .filter(|distance| {
                match (
                    grid.get(pos),
                    grid.get((pos.0, pos.1 + distance)),
                    grid.get((pos.0 + distance, pos.1 + distance)),
                    grid.get((pos.0 + distance, pos.1)),
                ) {
                    (Some(Cell::Tree), Some(Cell::Tree), Some(Cell::Tree), Some(Cell::Tree)) => {
                        true
                    }
                    _ => false,
                }
            })
            .count()
    })
}

fn part2(input: &str) -> usize {
    let grid = Grid::from_str(input, Cell::from);
    let tree_positions = grid
        .iter_positions()
        .filter(|pos| grid.get(*pos).is_some_and(|x| x == &Cell::Tree))
        .collect::<HashSet<_>>();
    iproduct!(&tree_positions, &tree_positions)
        .filter(|&(a, b)| {
            if b.0 >= a.0 || b.1 > a.1 {
                false
            } else {
                let dy = a.0 - b.0;
                let dx = a.1 - b.1;
                a.0 >= dx
                    && b.0 >= dx
                    && tree_positions.contains(&(a.0 - dx, a.1 + dy))
                    && tree_positions.contains(&(b.0 - dx, b.1 + dy))
            }
        })
        .count()
}

fn main() {
    part1_test!(91);
    part1_answer!(368);
    part2_test!(196);
    part2_answer!(2072);
}

#[test]
fn test() {
    main();
}
