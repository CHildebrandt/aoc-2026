use std::{collections::HashMap, fmt::Display};

use utils::{
    direction::{CardinalDirection, Direction},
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
        write!(f, "{x}")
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

struct OptimalMundaneTraversal {
    start: CardinalDirection,
    end: CardinalDirection,
    solution: Vec<Position>,
}

struct RoomConnections {
    top_to_right: Option<Vec<Position>>,
    top_to_bottom: Option<Vec<Position>>,
    top_to_left: Option<Vec<Position>>,
    right_to_bottom: Option<Vec<Position>>,
    right_to_left: Option<Vec<Position>>,
    bottom_to_left: Option<Vec<Position>>,
}

impl RoomConnections {
    fn traversal_length(&self, from: CardinalDirection, to: CardinalDirection) -> Option<usize> {
        match (from, to) {
            (CardinalDirection::North, CardinalDirection::East)
            | (CardinalDirection::East, CardinalDirection::North) => {
                self.top_to_right.as_ref().map(|x| x.len())
            }
            (CardinalDirection::North, CardinalDirection::South)
            | (CardinalDirection::South, CardinalDirection::North) => {
                self.top_to_bottom.as_ref().map(|x| x.len())
            }
            (CardinalDirection::North, CardinalDirection::West)
            | (CardinalDirection::West, CardinalDirection::North) => {
                self.top_to_left.as_ref().map(|x| x.len())
            }
            (CardinalDirection::East, CardinalDirection::South)
            | (CardinalDirection::South, CardinalDirection::East) => {
                self.right_to_bottom.as_ref().map(|x| x.len())
            }
            (CardinalDirection::East, CardinalDirection::West)
            | (CardinalDirection::West, CardinalDirection::East) => {
                self.right_to_left.as_ref().map(|x| x.len())
            }
            (CardinalDirection::South, CardinalDirection::West)
            | (CardinalDirection::West, CardinalDirection::South) => {
                self.bottom_to_left.as_ref().map(|x| x.len())
            }
            _ => None,
        }
    }

    fn scores(&self) -> HashMap<(CardinalDirection, CardinalDirection), usize> {
        CardinalDirection::pairs()
            .into_iter()
            .fold(HashMap::new(), |mut acc, (a, b)| {
                if let Some(len) = self.traversal_length(a, b) {
                    acc.insert((a, b), len - 1);
                    acc.insert((b, a), len - 1);
                }
                acc
            })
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

    fn entrance_pairs(
        &self,
    ) -> [((CardinalDirection, Position), (CardinalDirection, Position)); 6] {
        let [t, r, b, l] = self.entrances();
        [(t, r), (t, b), (t, l), (r, b), (r, l), (b, l)]
    }

    fn iter_best_mundane_traversals(&self) -> impl Iterator<Item = OptimalMundaneTraversal> {
        let [t, r, b, l] = self.entrances();
        [(t, r), (t, b), (t, l), (r, b), (r, l), (b, l)]
            .into_iter()
            .filter_map(|((start_side, start), (end_side, end))| {
                self.mundane_grid
                    .astar_cardinal(&start, &end)
                    .map(|solution| OptimalMundaneTraversal {
                        start: start_side,
                        end: end_side,
                        solution: solution.0,
                    })
            })
    }

    fn room_connections(&self) -> RoomConnections {
        let mut top_to_right = None;
        let mut top_to_bottom = None;
        let mut top_to_left = None;
        let mut right_to_bottom = None;
        let mut right_to_left = None;
        let mut bottom_to_left = None;
        for traversal in self.iter_best_mundane_traversals() {
            match (traversal.start, traversal.end) {
                (CardinalDirection::North, CardinalDirection::East) => {
                    top_to_right = Some(traversal.solution)
                }
                (CardinalDirection::North, CardinalDirection::South) => {
                    top_to_bottom = Some(traversal.solution)
                }
                (CardinalDirection::North, CardinalDirection::West) => {
                    top_to_left = Some(traversal.solution)
                }
                (CardinalDirection::East, CardinalDirection::South) => {
                    right_to_bottom = Some(traversal.solution)
                }
                (CardinalDirection::East, CardinalDirection::West) => {
                    right_to_left = Some(traversal.solution)
                }
                (CardinalDirection::South, CardinalDirection::West) => {
                    bottom_to_left = Some(traversal.solution)
                }
                _ => {}
            }
        }
        RoomConnections {
            top_to_right,
            top_to_bottom,
            top_to_left,
            right_to_bottom,
            right_to_left,
            bottom_to_left,
        }
    }
}

fn step_pos(
    pos: Position,
    side: CardinalDirection,
    height: usize,
    width: usize,
) -> Option<Position> {
    let (r, c) = pos;
    match side {
        CardinalDirection::North if r > 0 => Some((r - 1, c)),
        CardinalDirection::East if c + 1 < width => Some((r, c + 1)),
        CardinalDirection::South if r + 1 < height => Some((r + 1, c)),
        CardinalDirection::West if c > 0 => Some((r, c - 1)),
        _ => None,
    }
}

fn shortest_recursive_distance(
    grid: &Grid<char>,
    prev_scores: &HashMap<char, HashMap<(CardinalDirection, CardinalDirection), usize>>,
    start: (CardinalDirection, Position),
    goal: (CardinalDirection, Position),
) -> Option<usize> {
    let h = grid.height();
    let w = grid.width();

    pathfinding::prelude::dijkstra(
        &start,
        |&(side, pos)| {
            let mut next = Vec::new();
            if let Some(room_scores) = prev_scores.get(&grid[pos]) {
                for &next_side in CardinalDirection::all() {
                    if next_side != side {
                        if let Some(&traversal_cost) = room_scores.get(&(side, next_side)) {
                            next.push(((next_side, pos), traversal_cost));
                        }
                    }
                }
            }
            if let Some(next_pos) = step_pos(pos, side, h, w) {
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
        .map(|room| (room.id, room.room_connections().scores()))
        .collect::<HashMap<_, _>>();

    for _ in 0..9 {
        let mut next_scores = HashMap::new();
        for room in &rooms {
            let mut room_map = HashMap::new();
            for (a, b) in room.entrance_pairs() {
                if let Some(distance) =
                    shortest_recursive_distance(&room.recursive_grid, &scores, a, b)
                {
                    room_map.insert((a.0, b.0), distance);
                    room_map.insert((b.0, a.0), distance);
                }
            }
            next_scores.insert(room.id, room_map);
        }
        scores = next_scores;
    }
    *scores
        .get(&'T')
        .unwrap()
        .get(&(CardinalDirection::West, CardinalDirection::East))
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
