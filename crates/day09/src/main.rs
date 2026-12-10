use std::{collections::HashSet, fmt::Display};

use utils::{direction::CardinalDirection, *};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Obstruction,
    Damage,
    Horizontal,
    Vertical,
    ConnectTopAndLeft,
    ConnectTopAndRight,
    ConnectBottomAndLeft,
    ConnectBottomAndRight,
}

impl Cell {
    const fn all_valid_traces() -> &'static [Cell] {
        &[
            Cell::Horizontal,
            Cell::Vertical,
            Cell::ConnectTopAndLeft,
            Cell::ConnectTopAndRight,
            Cell::ConnectBottomAndLeft,
            Cell::ConnectBottomAndRight,
        ]
    }

    fn microseconds(&self) -> usize {
        match self {
            Cell::Obstruction => 0,
            Cell::Damage => 0,
            Cell::Vertical => 2,
            Cell::Horizontal => 3,
            Cell::ConnectBottomAndRight => 5,
            Cell::ConnectBottomAndLeft => 7,
            Cell::ConnectTopAndRight => 11,
            Cell::ConnectTopAndLeft => 13,
        }
    }

    fn could_connect_to(&self, direction: CardinalDirection) -> bool {
        match (self, direction) {
            (Cell::Horizontal, CardinalDirection::West) => true,
            (Cell::Horizontal, CardinalDirection::East) => true,
            (Cell::Vertical, CardinalDirection::North) => true,
            (Cell::Vertical, CardinalDirection::South) => true,
            (Cell::ConnectTopAndLeft, CardinalDirection::North) => true,
            (Cell::ConnectTopAndLeft, CardinalDirection::West) => true,
            (Cell::ConnectTopAndRight, CardinalDirection::North) => true,
            (Cell::ConnectTopAndRight, CardinalDirection::East) => true,
            (Cell::ConnectBottomAndLeft, CardinalDirection::South) => true,
            (Cell::ConnectBottomAndLeft, CardinalDirection::West) => true,
            (Cell::ConnectBottomAndRight, CardinalDirection::South) => true,
            (Cell::ConnectBottomAndRight, CardinalDirection::East) => true,
            (Cell::Damage, _) => true,
            _ => false,
        }
    }

    fn next_direction(&self, entered_from: CardinalDirection) -> Option<CardinalDirection> {
        match (self, entered_from) {
            (Cell::Horizontal, CardinalDirection::West) => Some(CardinalDirection::East),
            (Cell::Horizontal, CardinalDirection::East) => Some(CardinalDirection::West),
            (Cell::Vertical, CardinalDirection::North) => Some(CardinalDirection::South),
            (Cell::Vertical, CardinalDirection::South) => Some(CardinalDirection::North),
            (Cell::ConnectTopAndLeft, CardinalDirection::North) => Some(CardinalDirection::West),
            (Cell::ConnectTopAndLeft, CardinalDirection::West) => Some(CardinalDirection::North),
            (Cell::ConnectTopAndRight, CardinalDirection::North) => Some(CardinalDirection::East),
            (Cell::ConnectTopAndRight, CardinalDirection::East) => Some(CardinalDirection::North),
            (Cell::ConnectBottomAndLeft, CardinalDirection::South) => Some(CardinalDirection::West),
            (Cell::ConnectBottomAndLeft, CardinalDirection::West) => Some(CardinalDirection::South),
            (Cell::ConnectBottomAndRight, CardinalDirection::South) => {
                Some(CardinalDirection::East)
            }
            (Cell::ConnectBottomAndRight, CardinalDirection::East) => {
                Some(CardinalDirection::South)
            }
            _ => None,
        }
    }
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '#' => Cell::Obstruction,
            '.' => Cell::Damage,
            '-' => Cell::Horizontal,
            '|' => Cell::Vertical,
            'J' => Cell::ConnectTopAndLeft,
            'L' => Cell::ConnectTopAndRight,
            '7' => Cell::ConnectBottomAndLeft,
            'F' => Cell::ConnectBottomAndRight,
            _ => panic!("Invalid cell character"),
        }
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Cell::Obstruction => '#',
            Cell::Damage => '.',
            Cell::Horizontal => '-',
            Cell::Vertical => '|',
            Cell::ConnectTopAndLeft => 'J',
            Cell::ConnectTopAndRight => 'L',
            Cell::ConnectBottomAndLeft => '7',
            Cell::ConnectBottomAndRight => 'F',
        };
        write!(f, "{}", c)
    }
}

enum Certainty {
    /// Yes
    Y,
    /// Maybe
    M,
    /// No
    N,
}

fn get_sides_of(grid: &grid::Grid<Cell>, pos: (usize, usize)) -> [Certainty; 4] {
    grid.neighbor_iter::<CardinalDirection>(&pos).fold(
        [Certainty::N, Certainty::N, Certainty::N, Certainty::N],
        |mut acc, curr| {
            let certainty = if curr.1 == &Cell::Damage {
                Certainty::M
            } else {
                Certainty::Y
            };
            if curr.0.0 < pos.0 && curr.1.could_connect_to(CardinalDirection::South) {
                acc[0] = certainty;
            } else if curr.0.1 > pos.1 && curr.1.could_connect_to(CardinalDirection::West) {
                acc[1] = certainty;
            } else if curr.0.0 > pos.0 && curr.1.could_connect_to(CardinalDirection::North) {
                acc[2] = certainty;
            } else if curr.0.1 < pos.1 && curr.1.could_connect_to(CardinalDirection::East) {
                acc[3] = certainty;
            };
            acc
        },
    )
}

fn get_replacement_options(grid: &grid::Grid<Cell>, pos: (usize, usize)) -> &'static [Cell] {
    use Certainty::*;
    match get_sides_of(grid, pos) {
        [Y, Y, Y, _]
        | [Y, Y, _, Y]
        | [Y, _, Y, Y]
        | [_, Y, Y, Y]
        | [N, N, N, _]
        | [N, N, _, N]
        | [N, _, N, N]
        | [_, N, N, N] => &[],
        [Y, Y, _, _] | [_, _, N, N] => &[Cell::ConnectTopAndRight],
        [Y, _, Y, _] | [_, N, _, N] => &[Cell::Vertical],
        [Y, _, _, Y] | [_, N, N, _] => &[Cell::ConnectTopAndLeft],
        [_, Y, Y, _] | [N, _, _, N] => &[Cell::ConnectBottomAndRight],
        [_, Y, _, Y] | [N, _, N, _] => &[Cell::Horizontal],
        [_, _, Y, Y] | [N, N, _, _] => &[Cell::ConnectBottomAndLeft],
        [Y, M, M, M] => &[
            Cell::ConnectTopAndRight,
            Cell::Vertical,
            Cell::ConnectTopAndLeft,
        ],
        [Y, M, M, N] => &[Cell::ConnectTopAndRight, Cell::Vertical],
        [Y, M, N, M] => &[Cell::ConnectTopAndRight, Cell::ConnectTopAndLeft],
        [Y, N, M, M] => &[Cell::Vertical, Cell::ConnectTopAndLeft],
        [M, Y, M, M] => &[
            Cell::ConnectTopAndRight,
            Cell::ConnectBottomAndRight,
            Cell::Horizontal,
        ],
        [M, Y, M, N] => &[Cell::ConnectTopAndRight, Cell::ConnectBottomAndRight],
        [M, Y, N, M] => &[Cell::ConnectTopAndRight, Cell::Horizontal],
        [N, Y, M, M] => &[Cell::ConnectBottomAndRight, Cell::Horizontal],
        [M, M, Y, M] => &[
            Cell::Vertical,
            Cell::ConnectBottomAndRight,
            Cell::ConnectBottomAndLeft,
        ],
        [M, M, Y, N] => &[Cell::Vertical, Cell::ConnectBottomAndRight],
        [M, N, Y, M] => &[Cell::Vertical, Cell::ConnectBottomAndLeft],
        [N, M, Y, M] => &[Cell::ConnectBottomAndRight, Cell::ConnectBottomAndLeft],
        [M, M, M, Y] => &[
            Cell::ConnectTopAndLeft,
            Cell::Horizontal,
            Cell::ConnectBottomAndLeft,
        ],
        [M, M, N, Y] => &[Cell::ConnectTopAndLeft, Cell::Horizontal],
        [M, N, M, Y] => &[Cell::ConnectTopAndLeft, Cell::ConnectBottomAndLeft],
        [N, M, M, Y] => &[Cell::Horizontal, Cell::ConnectBottomAndLeft],
        [M, M, M, M] => Cell::all_valid_traces(),
        [M, M, M, N] => &[
            Cell::ConnectTopAndRight,
            Cell::Vertical,
            Cell::ConnectBottomAndRight,
        ],
        [M, M, N, M] => &[
            Cell::ConnectTopAndRight,
            Cell::ConnectTopAndLeft,
            Cell::Horizontal,
        ],
        [M, N, M, M] => &[
            Cell::Vertical,
            Cell::ConnectTopAndLeft,
            Cell::ConnectBottomAndLeft,
        ],
        [N, M, M, M] => &[
            Cell::ConnectBottomAndRight,
            Cell::Horizontal,
            Cell::ConnectBottomAndLeft,
        ],
    }
}

fn get_guaranteed_replacement(
    grid: &grid::Grid<Cell>,
    positions: &Vec<(usize, usize)>,
) -> Option<((usize, usize), Cell)> {
    for pos in positions {
        if grid.get(*pos).unwrap() == &Cell::Damage {
            let options = get_replacement_options(&grid, *pos);
            if options.len() == 1 {
                return Some((*pos, options[0]));
            }
        }
    }
    None
}

fn replace_guaranteed(grid: &mut grid::Grid<Cell>, positions: Vec<(usize, usize)>) {
    'outer: loop {
        let mut changed = false;
        for pos in &positions {
            if grid.get(*pos).unwrap() == &Cell::Damage {
                let options = get_replacement_options(&grid, *pos);
                if options.len() == 1 {
                    grid.replace(pos, options[0]);
                    changed = true;
                }
            }
        }
        if !changed {
            break 'outer;
        }
    }
}

fn part1(input: &str) -> usize {
    let mut grid = grid::Grid::from_str(input, Cell::from);
    let positions = grid.iter_positions().collect::<Vec<_>>();
    replace_guaranteed(&mut grid, positions);
    grid.iter()
        .map(|(pos, cell)| cell.microseconds() * (1 + pos.0 + pos.1 * 1000))
        .sum()
}

fn is_fully_connected(grid: &grid::Grid<Cell>) -> bool {
    let (start, initial_cell) = grid
        .iter()
        .find(|(_, cell)| cell != &&Cell::Obstruction)
        .unwrap();
    let mut visited = HashSet::new();
    let mut curr_direction = match initial_cell {
        Cell::Obstruction => unreachable!(),
        Cell::Damage => return false,
        Cell::Horizontal => CardinalDirection::East,
        Cell::Vertical => CardinalDirection::North,
        Cell::ConnectTopAndLeft => CardinalDirection::North,
        Cell::ConnectTopAndRight => CardinalDirection::North,
        Cell::ConnectBottomAndLeft => CardinalDirection::South,
        Cell::ConnectBottomAndRight => CardinalDirection::South,
    };
    let mut curr_pos = start;
    loop {
        if !visited.insert(curr_pos) {
            break;
        }
        curr_pos = match curr_direction {
            CardinalDirection::North => (curr_pos.0.saturating_sub(1), curr_pos.1),
            CardinalDirection::South => (curr_pos.0.saturating_add(1), curr_pos.1),
            CardinalDirection::East => (curr_pos.0, curr_pos.1.saturating_add(1)),
            CardinalDirection::West => (curr_pos.0, curr_pos.1.saturating_sub(1)),
        };
        if let Some(next_cell) = grid.get(curr_pos) {
            if let Some(next_direction) = next_cell.next_direction(curr_direction.rotate_180()) {
                curr_direction = next_direction;
            } else {
                break;
            }
        } else {
            break;
        }
    }
    grid.iter()
        .filter(|(_, cell)| cell != &&Cell::Obstruction)
        .all(|(pos, _)| visited.contains(&pos))
}

fn get_recursively(
    grid: &mut grid::Grid<Cell>,
    remaining_damaged: &mut Vec<(usize, usize)>,
) -> Option<grid::Grid<Cell>> {
    while let Some(pos) = remaining_damaged.pop() {
        let options = get_replacement_options(&grid, pos);
        // Grid is invalid if there are no replacement options for a damaged cell
        if options.len() == 0 {
            return None;
        }
        for option in options {
            let mut new_grid = grid.clone();
            new_grid.replace(&pos, *option);
            let mut new_remaining = remaining_damaged.clone();
            while let Some((pos, cell)) = get_guaranteed_replacement(&new_grid, &new_remaining) {
                new_grid.replace(&pos, cell);
                new_remaining.retain(|&p| p != pos);
            }
            if let Some(result) = get_recursively(&mut new_grid, &mut new_remaining) {
                return Some(result);
            }
        }
    }
    if !grid.iter().any(|(_, cell)| cell == &Cell::Damage) && is_fully_connected(&grid) {
        Some(grid.clone())
    } else {
        None
    }
}

fn part2(input: &str) -> usize {
    let mut grid = grid::Grid::from_str(input, Cell::from);
    let positions = grid.iter_positions().collect::<Vec<_>>();
    replace_guaranteed(&mut grid, positions);
    let mut remaining_damaged = grid
        .iter()
        .filter(|(_, cell)| cell == &&Cell::Damage)
        .map(|(pos, _)| pos)
        .collect::<Vec<_>>();
    let grid = get_recursively(&mut grid, &mut remaining_damaged).unwrap();
    grid.iter()
        .map(|(pos, cell)| cell.microseconds() * (1 + pos.0 + pos.1 * 1000))
        .sum()
}

fn main() {
    part1_test!(1853455);
    part1_answer!(7959231091);
    part2_test!(2663193);
    // part2_answer!(0);
}

#[test]
fn test() {
    main();
}
