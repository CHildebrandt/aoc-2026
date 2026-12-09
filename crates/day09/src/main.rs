use std::fmt::Display;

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
    Yes,
    Maybe,
    No,
}

fn part1(input: &str) -> usize {
    let mut grid = grid::Grid::from_str(input, Cell::from);
    let positions = grid.iter_positions().collect::<Vec<_>>();
    'outer: loop {
        let mut changed = false;
        for pos in &positions {
            match grid.get(*pos).unwrap() {
                Cell::Damage => {
                    let (t, r, b, l) = grid.neighbor_iter::<CardinalDirection>(&pos).fold(
                        (Certainty::No, Certainty::No, Certainty::No, Certainty::No),
                        |mut acc, curr| {
                            let certainty = if curr.1 == &Cell::Damage {
                                Certainty::Maybe
                            } else {
                                Certainty::Yes
                            };
                            if curr.0.0 < pos.0 && curr.1.could_connect_to(CardinalDirection::South)
                            {
                                acc.0 = certainty;
                            } else if curr.0.1 > pos.1
                                && curr.1.could_connect_to(CardinalDirection::West)
                            {
                                acc.1 = certainty;
                            } else if curr.0.0 > pos.0
                                && curr.1.could_connect_to(CardinalDirection::North)
                            {
                                acc.2 = certainty;
                            } else if curr.0.1 < pos.1
                                && curr.1.could_connect_to(CardinalDirection::East)
                            {
                                acc.3 = certainty;
                            };
                            acc
                        },
                    );
                    let new_cell = match (t, r, b, l) {
                        (Certainty::Yes, Certainty::Yes, _, _)
                        | (Certainty::Yes, Certainty::Maybe, Certainty::No, Certainty::No)
                        | (Certainty::Maybe, Certainty::Yes, Certainty::No, Certainty::No)
                        | (Certainty::Maybe, Certainty::Maybe, Certainty::No, Certainty::No) => {
                            Some(Cell::ConnectTopAndRight)
                        }
                        (Certainty::Yes, _, Certainty::Yes, _)
                        | (Certainty::Yes, Certainty::No, Certainty::Maybe, Certainty::No)
                        | (Certainty::Maybe, Certainty::No, Certainty::Yes, Certainty::No)
                        | (Certainty::Maybe, Certainty::No, Certainty::Maybe, Certainty::No) => {
                            Some(Cell::Vertical)
                        }
                        (Certainty::Yes, _, _, Certainty::Yes)
                        | (Certainty::Yes, Certainty::No, Certainty::No, Certainty::Maybe)
                        | (Certainty::Maybe, Certainty::No, Certainty::No, Certainty::Yes)
                        | (Certainty::Maybe, Certainty::No, Certainty::No, Certainty::Maybe) => {
                            Some(Cell::ConnectTopAndLeft)
                        }
                        (_, Certainty::Yes, Certainty::Yes, _)
                        | (Certainty::No, Certainty::Yes, Certainty::Maybe, Certainty::No)
                        | (Certainty::No, Certainty::Maybe, Certainty::Yes, Certainty::No)
                        | (Certainty::No, Certainty::Maybe, Certainty::Maybe, Certainty::No) => {
                            Some(Cell::ConnectBottomAndRight)
                        }
                        (_, Certainty::Yes, _, Certainty::Yes)
                        | (Certainty::No, Certainty::Yes, Certainty::No, Certainty::Maybe)
                        | (Certainty::No, Certainty::Maybe, Certainty::No, Certainty::Yes)
                        | (Certainty::No, Certainty::Maybe, Certainty::No, Certainty::Maybe) => {
                            Some(Cell::Horizontal)
                        }
                        (_, _, Certainty::Yes, Certainty::Yes)
                        | (Certainty::No, Certainty::No, Certainty::Yes, Certainty::Maybe)
                        | (Certainty::No, Certainty::No, Certainty::Maybe, Certainty::Yes)
                        | (Certainty::No, Certainty::No, Certainty::Maybe, Certainty::Maybe) => {
                            Some(Cell::ConnectBottomAndLeft)
                        }
                        _ => None,
                    };
                    if let Some(new_cell) = new_cell {
                        grid.replace(pos, new_cell);
                        changed = true;
                    }
                }
                _ => {}
            }
        }
        if !changed {
            break 'outer;
        }
    }
    grid.iter()
        .map(|(pos, cell)| cell.microseconds() * (1 + pos.0 + pos.1 * 1000))
        .sum()
}

fn part2(input: &str) -> usize {
    0
}

fn main() {
    part1_test!(1853455);
    part1_answer!(7959231091);
    // part2_test!(2663193);
    //     part2_answer!(0);
}

#[test]
fn test() {
    main();
}
