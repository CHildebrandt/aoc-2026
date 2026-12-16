use std::{collections::HashSet, fmt::Display};

use utils::{
    direction::{CardinalConnection, CardinalDirection, Direction},
    graph::Graph,
    grid::Position,
    *,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Obstruction,
    Damage,
    Trace(CardinalConnection),
}

impl Cell {
    fn microseconds(&self, pos: Position) -> usize {
        match self {
            Cell::Trace(trace) => {
                (match trace {
                    CardinalConnection::Vertical => 2,
                    CardinalConnection::Horizontal => 3,
                    CardinalConnection::CornerSouthEast => 5,
                    CardinalConnection::CornerSouthWest => 7,
                    CardinalConnection::CornerNorthEast => 11,
                    CardinalConnection::CornerNorthWest => 13,
                }) * (1 + pos.0 + pos.1 * 1000)
            }
            _ => 0,
        }
    }

    fn could_connect_to(&self, direction: CardinalDirection) -> bool {
        match self {
            Cell::Trace(trace) => trace.has(direction),
            Cell::Damage => true,
            _ => false,
        }
    }
}

impl From<char> for Cell {
    fn from(c: char) -> Self {
        match c {
            '#' => Cell::Obstruction,
            '.' => Cell::Damage,
            '-' => Cell::Trace(CardinalConnection::Horizontal),
            '|' => Cell::Trace(CardinalConnection::Vertical),
            'J' => Cell::Trace(CardinalConnection::CornerNorthWest),
            'L' => Cell::Trace(CardinalConnection::CornerNorthEast),
            '7' => Cell::Trace(CardinalConnection::CornerSouthWest),
            'F' => Cell::Trace(CardinalConnection::CornerSouthEast),
            _ => panic!("Invalid cell character"),
        }
    }
}

impl From<CardinalConnection> for Cell {
    fn from(c: CardinalConnection) -> Self {
        Cell::Trace(c)
    }
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Cell::Obstruction => '#',
            Cell::Damage => '.',
            Cell::Trace(trace) => match trace {
                CardinalConnection::Horizontal => '-',
                CardinalConnection::Vertical => '|',
                CardinalConnection::CornerNorthEast => 'L',
                CardinalConnection::CornerNorthWest => 'J',
                CardinalConnection::CornerSouthEast => 'F',
                CardinalConnection::CornerSouthWest => '7',
            },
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
        |mut acc, (_, cell, dir)| {
            let certainty = if cell == &Cell::Damage {
                Certainty::M
            } else {
                Certainty::Y
            };
            if cell.could_connect_to(dir.rotate_180()) {
                match dir {
                    CardinalDirection::North => acc[0] = certainty,
                    CardinalDirection::South => acc[2] = certainty,
                    CardinalDirection::East => acc[1] = certainty,
                    CardinalDirection::West => acc[3] = certainty,
                }
            }
            acc
        },
    )
}

fn get_replacement_trace(
    grid: &grid::Grid<Cell>,
    pos: (usize, usize),
) -> Option<CardinalConnection> {
    use CardinalConnection::*;
    use Certainty::*;
    match get_sides_of(grid, pos) {
        [Y, Y, _, _] | [_, _, N, N] => Some(CornerNorthEast),
        [Y, _, Y, _] | [_, N, _, N] => Some(Vertical),
        [Y, _, _, Y] | [_, N, N, _] => Some(CornerNorthWest),
        [_, Y, Y, _] | [N, _, _, N] => Some(CornerSouthEast),
        [_, Y, _, Y] | [N, _, N, _] => Some(Horizontal),
        [_, _, Y, Y] | [N, N, _, _] => Some(CornerSouthWest),
        _ => None,
    }
}

fn replace_guaranteed(grid: &mut grid::Grid<Cell>, positions: &[(usize, usize)]) {
    'outer: loop {
        let mut changed = false;
        for pos in positions {
            if grid.get(*pos).unwrap() == &Cell::Damage {
                if let Some(trace) = get_replacement_trace(&grid, *pos) {
                    grid.replace(pos, trace.into());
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
    replace_guaranteed(&mut grid, &positions);
    grid.iter().map(|(pos, cell)| cell.microseconds(pos)).sum()
}

fn remove_connection(
    graph: &mut Graph<Position>,
    node_a: (usize, usize),
    node_b: (usize, usize),
) -> Result<(), ()> {
    if let Some(neighbors) = graph.get_mut(&node_a) {
        neighbors.remove(&node_b);
        if neighbors.len() < 2 {
            return Err(());
        }
    } else {
        return Err(());
    }
    if let Some(neighbors) = graph.get_mut(&node_b) {
        neighbors.remove(&node_a);
        if neighbors.len() < 2 {
            return Err(());
        }
    } else {
        return Err(());
    }
    Ok(())
}

fn score(graph: &Graph<Position>) -> usize {
    graph
        .iter()
        .filter_map(|(pos, neighbors)| {
            let mut iter = neighbors.iter();
            let (first, second) = (iter.next()?, iter.next()?);
            CardinalConnection::from_neighbor_positions(*pos, *first, *second)
                .map(Cell::from)
                .map(|cell| cell.microseconds(*pos))
        })
        .sum()
}

fn propagate(graph: &mut Graph<Position>, all_positions: &[Position]) -> Result<(), ()> {
    let total = all_positions.len();
    loop {
        let mut changed = false;

        // 1. If a node (deg > 2) already touches 2 degree-2 nodes, all other edges must be removed
        for position in all_positions {
            let num_options = graph[&position].len();
            if num_options < 2 {
                return Err(());
            }
            if num_options > 2 {
                let forced: Vec<_> = graph[&position]
                    .iter()
                    .copied()
                    .filter(|v| graph[v].len() == 2)
                    .collect();
                if forced.len() > 2 {
                    return Err(());
                }
                if forced.len() == 2 {
                    let to_remove: Vec<_> = graph[&position]
                        .iter()
                        .copied()
                        .filter(|v| !forced.contains(v))
                        .collect();
                    for v in to_remove {
                        remove_connection(graph, *position, v)?;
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
        for (&pos, neighbors) in &graph.map {
            if neighbors.len() != 2 || visited_deg2.contains(&pos) {
                continue;
            }
            let mut comp = HashSet::from([pos]);
            visited_deg2.insert(pos);
            let mut ends = Vec::new();

            for &start_next in neighbors {
                let (mut prev, mut cur) = (pos, start_next);
                while graph[&cur].len() == 2 {
                    if comp.contains(&cur) {
                        if comp.len() < total {
                            return Err(());
                        }
                        break;
                    }
                    visited_deg2.insert(cur);
                    comp.insert(cur);
                    let mut it = graph[&cur].iter().copied();
                    let (n1, n2) = (it.next().unwrap(), it.next().unwrap());
                    let nxt = if n1 == prev { n2 } else { n1 };
                    prev = cur;
                    cur = nxt;
                }
                if graph[&cur].len() > 2 {
                    ends.push(cur);
                }
            }

            if ends.len() == 2 {
                if ends[0] == ends[1] && comp.len() + 1 < total {
                    return Err(());
                }
                if ends[0] != ends[1]
                    && graph[&ends[0]].contains(&ends[1])
                    && comp.len() + 2 < total
                {
                    to_cut = Some((ends[0], ends[1]));
                    break;
                }
            }
        }

        if let Some((w1, w2)) = to_cut {
            remove_connection(graph, w1, w2)?;
            continue;
        }
        break;
    }
    Ok(())
}

fn solve(graph: Graph<Position>, all_positions: &[Position]) -> Option<usize> {
    let Some((&pos, neighbors)) = graph
        .iter()
        .find(|(_, neighbors)| neighbors.len() == 3)
        .or_else(|| graph.iter().find(|(_, neighbors)| neighbors.len() == 4))
    else {
        return (graph.iter().all(|(_, neighbors)| neighbors.len() == 2)
            && graph.is_fully_connected())
        .then(|| score(&graph));
    };

    for &neighbor in neighbors {
        let mut clone = graph.clone();
        if remove_connection(&mut clone, pos, neighbor).is_ok() {
            if propagate(&mut clone, all_positions).is_ok() {
                if let Some(solution) = solve(clone, all_positions) {
                    return Some(solution);
                }
            }
        }
    }

    None
}

fn part2(input: &str) -> usize {
    let grid = grid::Grid::from_str(input, Cell::from);
    let mut graph = Graph::from_neighboring(grid.iter().filter_map(|(pos, cell)| {
        let neighbors = match cell {
            Cell::Obstruction => return None,
            Cell::Trace(trace) => [Some(trace.first()), Some(trace.second()), None, None],
            Cell::Damage => CardinalDirection::ALL.map(|dir| {
                if let Some(new_pos) = grid.step_pos(dir, pos) {
                    if grid.get(new_pos).is_some_and(|cell| {
                        cell != &Cell::Obstruction && cell.could_connect_to(dir.rotate_180())
                    }) {
                        return Some(dir);
                    }
                }
                None
            }),
        };
        Some((
            pos,
            neighbors.into_iter().flatten().map(move |dir| {
                let diff = dir.dydx(1);
                (
                    (pos.0 as isize + diff.0) as usize,
                    (pos.1 as isize + diff.1) as usize,
                )
            }),
        ))
    }));
    let all_positions = graph.keys().copied().collect::<Vec<_>>();
    propagate(&mut graph, all_positions.as_slice()).unwrap();
    solve(graph, all_positions.as_slice()).unwrap()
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
