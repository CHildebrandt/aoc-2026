use std::collections::{HashMap, VecDeque};

use utils::*;

#[derive(Debug, Clone)]
enum Placement {
    Exact(usize, usize),
    Between(String, String),
    Relative(String, isize, isize),
}

fn part1(input: &str) -> (usize, usize) {
    let mut placements = input
        .lines()
        .map(|line| {
            let parts = line.split(' ').collect::<Vec<_>>();
            if line.contains("at") {
                let coords = parts[3].split_once(',').unwrap();
                (
                    parts[0].to_string(),
                    Placement::Exact(coords.0.parse().unwrap(), coords.1.parse().unwrap()),
                )
            } else if line.contains("from") {
                let coord = parts[2].split_once(',').unwrap();
                (
                    parts[0].to_string(),
                    Placement::Relative(
                        parts.last().unwrap().to_string(),
                        coord.0.parse().unwrap(),
                        coord.1.parse().unwrap(),
                    ),
                )
            } else {
                (
                    parts[0].to_string(),
                    Placement::Between(parts[3].to_string(), parts[5].to_string()),
                )
            }
        })
        .collect::<HashMap<_, _>>();
    let mut pending = VecDeque::new();
    let shovel_id = "SHOVEL".to_string();
    pending.push_back(shovel_id.clone());
    while let Some(id) = pending.pop_front() {
        if let Some(placement) = placements.get(&id) {
            match placement {
                Placement::Exact(x, y) => {
                    if id == shovel_id {
                        return (*x, *y);
                    }
                }
                Placement::Between(a_id, b_id) => {
                    match (placements.get(a_id), placements.get(b_id)) {
                        (Some(Placement::Exact(ax, ay)), Some(Placement::Exact(bx, by))) => {
                            placements
                                .insert(id.clone(), Placement::Exact((ax + bx) / 2, (ay + by) / 2));
                        }
                        (Some(Placement::Exact(_, _)), _) => {
                            pending.push_back(b_id.clone());
                        }
                        (_, Some(Placement::Exact(_, _))) => {
                            pending.push_back(a_id.clone());
                        }
                        _ => {
                            pending.push_back(a_id.clone());
                            pending.push_back(b_id.clone());
                        }
                    }
                }
                Placement::Relative(other_id, dx, dy) => match placements.get(other_id) {
                    Some(Placement::Exact(x, y)) => {
                        placements.insert(
                            id.clone(),
                            Placement::Exact(
                                (*x as isize + *dx) as usize,
                                (*y as isize + *dy) as usize,
                            ),
                        );
                    }
                    _ => {
                        pending.push_back(other_id.clone());
                    }
                },
            }
        }
        if pending.is_empty() {
            pending.push_back(shovel_id.clone());
        }
    }
    unreachable!();
}

fn part2(input: &str) -> (usize, usize) {
    (0, 0)
}

fn main() {
    part1_test!((10185, 13797));
    part1_answer!((16465, 19237));
    // part2_answer!((0, 0));
}

#[test]
fn test() {
    main();
}
