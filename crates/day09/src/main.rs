use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Trace {
    Horizontal,
    Vertical,
    ConnectTopAndLeft,
    ConnectTopAndRight,
    ConnectBottomAndLeft,
    ConnectBottomAndRight,
}

impl Trace {
    fn from_neighbor_positions(
        pos: (usize, usize),
        first: (usize, usize),
        second: (usize, usize),
    ) -> Option<Self> {
        let y = (first.0 as isize - pos.0 as isize) + (second.0 as isize - pos.0 as isize);
        let x = (first.1 as isize - pos.1 as isize) + (second.1 as isize - pos.1 as isize);

        match (y, x) {
            (0, 0) if first.0 == pos.0 => Some(Self::Horizontal),
            (0, 0) => Some(Self::Vertical),
            (1, 1) => Some(Self::ConnectBottomAndRight),
            (1, -1) => Some(Self::ConnectBottomAndLeft),
            (-1, 1) => Some(Self::ConnectTopAndRight),
            (-1, -1) => Some(Self::ConnectTopAndLeft),
            _ => None,
        }
    }

    fn microseconds(&self) -> usize {
        match self {
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::ConnectBottomAndRight => 5,
            Self::ConnectBottomAndLeft => 7,
            Self::ConnectTopAndRight => 11,
            Self::ConnectTopAndLeft => 13,
        }
    }
}

impl Into<char> for Trace {
    fn into(self) -> char {
        match self {
            Trace::Horizontal => '-',
            Trace::Vertical => '|',
            Trace::ConnectTopAndLeft => 'J',
            Trace::ConnectTopAndRight => 'L',
            Trace::ConnectBottomAndLeft => '7',
            Trace::ConnectBottomAndRight => 'F',
        }
    }
}

impl TryFrom<Cell> for Trace {
    type Error = ();

    fn try_from(value: Cell) -> Result<Self, Self::Error> {
        match value {
            Cell::Horizontal => Ok(Trace::Horizontal),
            Cell::Vertical => Ok(Trace::Vertical),
            Cell::ConnectTopAndLeft => Ok(Trace::ConnectTopAndLeft),
            Cell::ConnectTopAndRight => Ok(Trace::ConnectTopAndRight),
            Cell::ConnectBottomAndLeft => Ok(Trace::ConnectBottomAndLeft),
            Cell::ConnectBottomAndRight => Ok(Trace::ConnectBottomAndRight),
            _ => Err(()),
        }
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

#[derive(Clone, Debug)]
struct Graph {
    map: HashMap<(usize, usize), HashSet<(usize, usize)>>,
}

impl Graph {
    fn is_win(&self) -> bool {
        self.map.iter().all(|(_, neighbors)| neighbors.len() == 2) && {
            let mut visited = HashSet::new();
            let mut curr = *self.map.iter().next().iter().next().unwrap().0;
            visited.insert(curr);
            while let Some(next) = self
                .map
                .get(&curr)
                .and_then(|neighbors| neighbors.iter().find(|&&n| !visited.contains(&n)).copied())
            {
                curr = next;
                visited.insert(curr);
            }
            visited.len() == self.map.len()
        }
    }

    fn remove_connection(
        &mut self,
        node_a: (usize, usize),
        node_b: (usize, usize),
    ) -> Result<(), ()> {
        if let Some(neighbors) = self.map.get_mut(&node_a) {
            neighbors.remove(&node_b);
            if neighbors.len() < 2 {
                return Err(());
            }
        } else {
            return Err(());
        }
        if let Some(neighbors) = self.map.get_mut(&node_b) {
            neighbors.remove(&node_a);
            if neighbors.len() < 2 {
                return Err(());
            }
        } else {
            return Err(());
        }
        Ok(())
    }

    fn score(&self) -> usize {
        self.map
            .iter()
            .filter_map(|(pos, neighbors)| {
                let mut iter = neighbors.iter();
                let (first, second) = (iter.next()?, iter.next()?);
                Some(
                    Trace::from_neighbor_positions(*pos, *first, *second)?.microseconds()
                        * (1 + pos.0 + pos.1 * 1000),
                )
            })
            .sum()
    }

    fn propagate(&mut self) -> Result<(), ()> {
        let total = self.map.len();
        loop {
            let mut changed = false;

            // 1. If a node (deg > 2) already touches 2 degree-2 nodes, all other edges must be removed
            let positions: Vec<_> = self.map.keys().copied().collect();
            for position in positions {
                let num_options = self.map[&position].len();
                if num_options < 2 {
                    return Err(());
                }
                if num_options > 2 {
                    let forced: Vec<_> = self.map[&position]
                        .iter()
                        .copied()
                        .filter(|v| self.map[v].len() == 2)
                        .collect();
                    if forced.len() > 2 {
                        return Err(());
                    }
                    if forced.len() == 2 {
                        let to_remove: Vec<_> = self.map[&position]
                            .iter()
                            .copied()
                            .filter(|v| !forced.contains(v))
                            .collect();
                        for v in to_remove {
                            self.remove_connection(position, v)?;
                            changed = true;
                        }
                    }
                }
            }
            if changed {
                continue;
            }

            // 2. Check degree-2 chains for dead subcycles or shortcut edges that would close one
            let mut visited_deg2 = HashSet::new();
            let mut to_cut = None;
            for (&pos, neighbors) in &self.map {
                if neighbors.len() != 2 || visited_deg2.contains(&pos) {
                    continue;
                }
                let mut comp = HashSet::from([pos]);
                visited_deg2.insert(pos);
                let mut ends = Vec::new();

                for &start_next in neighbors {
                    let (mut prev, mut cur) = (pos, start_next);
                    while self.map[&cur].len() == 2 {
                        if comp.contains(&cur) {
                            if comp.len() < total {
                                return Err(());
                            }
                            break;
                        }
                        visited_deg2.insert(cur);
                        comp.insert(cur);
                        let mut it = self.map[&cur].iter().copied();
                        let (n1, n2) = (it.next().unwrap(), it.next().unwrap());
                        let nxt = if n1 == prev { n2 } else { n1 };
                        prev = cur;
                        cur = nxt;
                    }
                    if self.map[&cur].len() > 2 {
                        ends.push(cur);
                    }
                }

                if ends.len() == 2 {
                    if ends[0] == ends[1] && comp.len() + 1 < total {
                        return Err(());
                    }
                    if ends[0] != ends[1]
                        && self.map[&ends[0]].contains(&ends[1])
                        && comp.len() + 2 < total
                    {
                        to_cut = Some((ends[0], ends[1]));
                        break;
                    }
                }
            }

            if let Some((w1, w2)) = to_cut {
                self.remove_connection(w1, w2)?;
                continue;
            }
            break;
        }
        Ok(())
    }

    fn solve(&self) -> Option<usize> {
        let Some((&pos, neighbors)) = self
            .map
            .iter()
            .filter(|(_, neighbors)| neighbors.len() > 2)
            .min_by_key(|(_, neighbors)| neighbors.len())
        else {
            return self.is_win().then(|| self.score());
        };

        for &neighbor in neighbors {
            let mut clone = self.clone();
            if clone.remove_connection(pos, neighbor).is_ok() {
                if clone.propagate().is_ok() {
                    if let Some(solution) = clone.solve() {
                        return Some(solution);
                    }
                }
            }
        }

        None
    }
}

fn part2(input: &str) -> usize {
    let grid = grid::Grid::from_str(input, Cell::from);
    let mut graph = Graph {
        map: grid
            .iter()
            .filter_map(|(pos, cell)| {
                Some((
                    pos,
                    match cell {
                        Cell::Obstruction => return None,
                        Cell::Horizontal => HashSet::from([(pos.0, pos.1 - 1), (pos.0, pos.1 + 1)]),
                        Cell::Vertical => HashSet::from([(pos.0 - 1, pos.1), (pos.0 + 1, pos.1)]),
                        Cell::ConnectTopAndLeft => {
                            HashSet::from([(pos.0 - 1, pos.1), (pos.0, pos.1 - 1)])
                        }
                        Cell::ConnectTopAndRight => {
                            HashSet::from([(pos.0 - 1, pos.1), (pos.0, pos.1 + 1)])
                        }
                        Cell::ConnectBottomAndLeft => {
                            HashSet::from([(pos.0 + 1, pos.1), (pos.0, pos.1 - 1)])
                        }
                        Cell::ConnectBottomAndRight => {
                            HashSet::from([(pos.0 + 1, pos.1), (pos.0, pos.1 + 1)])
                        }
                        Cell::Damage => {
                            let mut positions = vec![];
                            for &diff in &[(0, -1), (0, 1), (-1, 0), (1, 0)] {
                                let virtual_pos =
                                    (pos.0 as isize + diff.0, pos.1 as isize + diff.1);
                                if virtual_pos.0 >= 0 && virtual_pos.1 >= 0 {
                                    let new_pos = (virtual_pos.0 as usize, virtual_pos.1 as usize);
                                    if grid.get(new_pos).is_some_and(|cell| {
                                        cell != &Cell::Obstruction
                                            && cell.could_connect_to(
                                                CardinalDirection::from_diff(diff)
                                                    .unwrap()
                                                    .rotate_180(),
                                            )
                                    }) {
                                        positions.push(new_pos);
                                    }
                                }
                            }
                            HashSet::from_iter(positions)
                        }
                    },
                ))
            })
            .collect(),
    };
    graph.propagate().unwrap();
    graph.solve().unwrap()
}

fn main() {
    part1_test!(1853455);
    part1_answer!(7959231091);
    part2_test!(2663193);
    part2_answer!(8720442845);
}

#[test]
fn test() {
    main();
}
