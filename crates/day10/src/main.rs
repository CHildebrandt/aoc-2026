use std::collections::{HashMap, HashSet, VecDeque};

use pathfinding::prelude::astar;
use utils::{
    direction::{CardinalDirection, Direction},
    *,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl grid::Obstructs for Cell {
    fn obstructs(&self) -> bool {
        match self {
            Cell::Crystal => true,
            _ => false,
        }
    }
}

impl From<char> for Cell {
    fn from(value: char) -> Self {
        match value {
            '.' => Cell::Path,
            '#' => Cell::Crystal,
            '@' => Cell::Robot,
            'S' => Cell::Shelter,
            _ => panic!("Invalid cell character"),
        }
    }
}

fn part1(input: &str) -> usize {
    split_double_newline(input)
        .iter()
        .map(|region| grid::Grid::from_str(*region, Cell::from))
        .map(|grid| {
            grid.areas(|a, b| a != &Cell::Crystal && b != &Cell::Crystal)
                .into_iter()
                .filter_map(|area| {
                    let start = area.iter().find(|(_, cell)| cell == &&Cell::Robot)?.0;
                    let end = area.iter().find(|(_, cell)| cell == &&Cell::Shelter)?.0;
                    grid.astar_cardinal(&start, &end)
                        .map(|(_, num_steps)| num_steps)
                })
                .sum::<usize>()
        })
        .product()
}

#[derive(Debug)]
struct AreaState {
    positions: HashSet<(usize, usize)>,
    robot_position: (usize, usize),
    goal: (usize, usize),
}

impl AreaState {
    fn move_dir(
        &self,
        robot_position: (usize, usize),
        direction: CardinalDirection,
    ) -> (usize, usize) {
        let (y, x) = robot_position;
        let new_position = match direction {
            CardinalDirection::North => (y.saturating_sub(1), x),
            CardinalDirection::South => (y + 1, x),
            CardinalDirection::West => (y, x.saturating_sub(1)),
            CardinalDirection::East => (y, x + 1),
        };
        if self.positions.contains(&new_position) {
            new_position
        } else {
            robot_position
        }
    }
}

struct RobotMoves {
    start: usize,
    goal: usize,
    next: Vec<[usize; 4]>,
    previous: [Vec<Vec<usize>>; 4],
}

impl RobotMoves {
    fn new(state: &AreaState) -> Option<Self> {
        let positions: Vec<_> = state.positions.iter().copied().collect();
        let indices: HashMap<_, _> = positions
            .iter()
            .enumerate()
            .map(|(index, &position)| (position, index))
            .collect();
        let start = *indices.get(&state.robot_position)?;
        let goal = *indices.get(&state.goal)?;
        let next: Vec<[usize; 4]> = positions
            .iter()
            .map(|&position| {
                std::array::from_fn(|direction| {
                    indices[&state.move_dir(position, CardinalDirection::all()[direction])]
                })
            })
            .collect();
        let mut previous: [Vec<Vec<usize>>; 4] =
            std::array::from_fn(|_| vec![Vec::new(); positions.len()]);
        for (index, moves) in next.iter().enumerate() {
            for (direction, &destination) in moves.iter().enumerate() {
                previous[direction][destination].push(index);
            }
        }
        Some(Self {
            start,
            goal,
            next,
            previous,
        })
    }
}

struct PairDistances {
    first: usize,
    second: usize,
    width: usize,
    distances: Vec<usize>,
}

impl PairDistances {
    fn new(first: usize, second: usize, robots: &[RobotMoves]) -> Self {
        let a = &robots[first];
        let b = &robots[second];
        let width = b.next.len();
        let mut distances = vec![usize::MAX; a.next.len() * width];
        let goal = a.goal * width + b.goal;
        distances[goal] = 0;
        let mut queue = VecDeque::from([goal]);
        while let Some(index) = queue.pop_front() {
            let (a_pos, b_pos) = (index / width, index % width);
            for direction in 0..4 {
                for &a_prev in &a.previous[direction][a_pos] {
                    for &b_prev in &b.previous[direction][b_pos] {
                        let previous = a_prev * width + b_prev;
                        if distances[previous] == usize::MAX {
                            distances[previous] = distances[index] + 1;
                            queue.push_back(previous);
                        }
                    }
                }
            }
        }
        Self {
            first,
            second,
            width,
            distances,
        }
    }

    fn distance(&self, positions: &[usize]) -> usize {
        self.distances[positions[self.first] * self.width + positions[self.second]]
    }
}

fn find_broadcast_min(states: &[AreaState]) -> usize {
    let robots = states
        .iter()
        .filter_map(RobotMoves::new)
        .collect::<Vec<_>>();
    // Every solution must also solve each pair, so their maximum is a lower bound.
    let pairs = (0..robots.len())
        .flat_map(|first| {
            let robots = &robots;
            (first + 1..robots.len()).map(move |second| PairDistances::new(first, second, robots))
        })
        .collect::<Vec<_>>();
    let heuristic = |positions: &[usize]| {
        pairs
            .iter()
            .map(|pair| pair.distance(positions))
            .max()
            .unwrap_or(0)
    };
    let start = robots.iter().map(|robot| robot.start).collect::<Vec<_>>();
    astar(
        &start,
        |positions| {
            (0..4)
                .map(|direction| {
                    robots
                        .iter()
                        .zip(positions)
                        .map(|(robot, &position)| robot.next[position][direction])
                        .collect::<Vec<_>>()
                })
                .filter(|next| heuristic(next) != usize::MAX)
                .map(|next| (next, 1))
                .collect::<Vec<_>>()
        },
        |positions| heuristic(positions),
        |positions| {
            robots
                .iter()
                .zip(positions)
                .all(|(robot, &position)| robot.goal == position)
        },
    )
    .map(|(_, steps)| steps)
    .unwrap()
}

fn part2(input: &str) -> usize {
    split_double_newline(input)
        .iter()
        .map(|region| grid::Grid::from_str(*region, Cell::from))
        .map(|grid| {
            let areas = grid.areas(|a, b| a != &Cell::Crystal && b != &Cell::Crystal);
            let states = areas
                .into_iter()
                .filter_map(|area| {
                    let robot_position = area.iter().find(|(_, cell)| cell == &&Cell::Robot)?.0;
                    let goal = area.iter().find(|(_, cell)| cell == &&Cell::Shelter)?.0;
                    let positions = area.into_iter().map(|(pos, _)| pos).collect();
                    Some(AreaState {
                        robot_position,
                        goal,
                        positions,
                    })
                })
                .collect::<Vec<_>>();
            find_broadcast_min(&states)
        })
        .product()
}

fn main() {
    part1_test!(48384);
    part1_answer!(30958387200);
    part2_test!(11424);
    part2_answer!(935861900);
}

#[test]
fn test() {
    main();
}
