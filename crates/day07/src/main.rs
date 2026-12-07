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

fn vars_for(
    problem: &mut microlp::Problem,
    vars: &mut HashMap<String, (microlp::Variable, microlp::Variable)>,
    id: &str,
) -> (microlp::Variable, microlp::Variable) {
    *vars.entry(id.to_string()).or_insert_with(|| {
        (
            problem.add_var(0.0, (0.0, f64::INFINITY)),
            problem.add_var(0.0, (0.0, f64::INFINITY)),
        )
    })
}

fn part2(input: &str) -> (usize, usize) {
    use microlp::{ComparisonOp, OptimizationDirection, Problem};

    let mut problem = Problem::new(OptimizationDirection::Minimize);
    let mut vars = HashMap::new();
    input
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
        .for_each(|(id, placement)| {
            let (x_var, y_var) = vars_for(&mut problem, &mut vars, &id);
            match placement {
                Placement::Exact(x, y) => {
                    problem.add_constraint([(x_var, 1.0)], ComparisonOp::Eq, x as f64);
                    problem.add_constraint([(y_var, 1.0)], ComparisonOp::Eq, y as f64);
                }
                Placement::Relative(other_id, dx, dy_) => {
                    let (other_x, other_y) = vars_for(&mut problem, &mut vars, &other_id);
                    problem.add_constraint(
                        [(x_var, 1.0), (other_x, -1.0)],
                        ComparisonOp::Eq,
                        dx as f64,
                    );
                    problem.add_constraint(
                        [(y_var, 1.0), (other_y, -1.0)],
                        ComparisonOp::Eq,
                        dy_ as f64,
                    );
                }
                Placement::Between(a_id, b_id) => {
                    let (a_x, a_y) = vars_for(&mut problem, &mut vars, &a_id);
                    let (b_x, b_y) = vars_for(&mut problem, &mut vars, &b_id);
                    problem.add_constraint(
                        &[(x_var, 2.0), (a_x, -1.0), (b_x, -1.0)],
                        ComparisonOp::Eq,
                        0.0,
                    );
                    problem.add_constraint(
                        &[(y_var, 2.0), (a_y, -1.0), (b_y, -1.0)],
                        ComparisonOp::Eq,
                        0.0,
                    );
                }
            }
        });
    let solution = problem.solve().unwrap().into_solution().unwrap();
    let (x, y) = vars.remove("X").unwrap();
    (
        solution.var_value(x) as usize,
        solution.var_value(y) as usize,
    )
}

fn main() {
    part1_test!((10185, 13797));
    part1_answer!((16465, 19237));
    part2_answer!((11489, 10361));
}

#[test]
fn test() {
    main();
}
