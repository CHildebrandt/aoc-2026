use std::{collections::HashMap, fmt::Display};

use itertools::Itertools;
use utils::{
    direction::{CardinalConnection, CardinalDirection},
    grid::{Grid, Obstructs, Position},
    *,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Cell {
    Wall,
    Space,
}

impl Display for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let x = match self {
            Cell::Wall => '#',
            Cell::Space => '.',
        };
        write!(f, "{}", x)
    }
}

impl Obstructs for Cell {
    fn obstructs(&self) -> bool {
        self == &Cell::Wall
    }
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '#' => Cell::Wall,
            _ => Cell::Space,
        }
    }
}

#[derive(Debug, Clone)]
struct Room {
    id: char,
    recursive_grid: Grid<char>,
    mundane_grid: Grid<Cell>,
}

impl Room {
    fn entrances(&self) -> [(CardinalDirection, Position); 4] {
        let h = self.recursive_grid.height();
        let w = self.recursive_grid.width();
        [
            (CardinalDirection::North, (0, w / 2)),
            (CardinalDirection::East, (h / 2, w - 1)),
            (CardinalDirection::South, (h - 1, w / 2)),
            (CardinalDirection::West, (h / 2, 0)),
        ]
    }

    pub fn entrance_combinations(
        &self,
    ) -> impl IntoIterator<Item = (CardinalConnection, Position, Position)> {
        self.entrances()
            .into_iter()
            .array_combinations()
            .into_iter()
            .filter_map(|[a, b]| Some((CardinalConnection::try_from((a.0, b.0)).ok()?, a.1, b.1)))
    }

    pub fn room_connections(&self) -> HashMap<CardinalConnection, usize> {
        HashMap::from_iter(self.entrance_combinations().into_iter().filter_map(
            |(connection, start, end)| {
                self.mundane_grid
                    .astar_cardinal(&start, &end)
                    .map(|solution| (connection, solution.1))
            },
        ))
    }
}

fn shortest_recursive_distance(
    grid: &Grid<char>,
    prev_scores: &HashMap<char, HashMap<CardinalConnection, usize>>,
    start: (CardinalDirection, Position),
    goal: (CardinalDirection, Position),
) -> Option<usize> {
    pathfinding::prelude::dijkstra(
        &start,
        |&(side, pos)| {
            let mut next = Vec::new();
            if let Some(room_scores) = prev_scores.get(&grid[pos]) {
                for connection in CardinalConnection::possible(side) {
                    if let Some(&traversal_cost) = room_scores.get(&connection) {
                        next.push(((connection.other_side(side).unwrap(), pos), traversal_cost));
                    }
                }
            }
            if let Some(next_pos) = grid.step_pos(side, pos) {
                next.push(((side.rotate_180(), next_pos), 1));
            }
            next
        },
        |&state| state == goal,
    )
    .map(|(_, cost)| cost)
}

fn part1(input: &str) -> usize {
    let rooms = split_triple_newline(input)
        .into_iter()
        .map(|room| {
            let parts = split_double_newline(room);
            Room {
                id: parts[0].chars().nth(6).unwrap(),
                recursive_grid: Grid::char_grid(parts[1]),
                mundane_grid: Grid::from_str(parts[2], Cell::from),
            }
        })
        .collect::<Vec<_>>();
    let mut scores = rooms
        .iter()
        .map(|room| (room.id, room.room_connections()))
        .collect::<HashMap<_, _>>();

    for _ in 0..9 {
        let mut next_scores = HashMap::new();
        for room in &rooms {
            let mut room_map = HashMap::new();
            for (connection, a, b) in room.entrance_combinations() {
                if let Some(distance) = shortest_recursive_distance(
                    &room.recursive_grid,
                    &scores,
                    (connection.first(), a),
                    (connection.second(), b),
                ) {
                    room_map.insert(connection, distance);
                }
            }
            next_scores.insert(room.id, room_map);
        }
        scores = next_scores;
    }
    *scores
        .get(&'T')
        .unwrap()
        .get(&CardinalConnection::Horizontal)
        .unwrap()
}

fn main() {
    part1_test!(19472200);
    part1_answer!(997688867113974);
}

#[test]
fn test() {
    main();
}
