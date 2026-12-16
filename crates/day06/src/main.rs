use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;
use utils::{graph::Graph, *};

fn parse(input: &str) -> Graph<usize> {
    Graph::from_neighboring(input.lines().map(|line| {
        let mut split = line.split('-');
        (
            split.next().unwrap().parse::<usize>().unwrap(),
            split
                .next()
                .unwrap()
                .split(',')
                .map(|x| x.parse::<usize>().unwrap()),
        )
    }))
}

fn part1(input: &str) -> usize {
    let graph = parse(input);
    let mut visited = HashSet::new();
    // Begin at corners (nodes with exactly 2 neighbors)
    let mut pending = graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect::<VecDeque<_>>();
    let mut last = None;
    while let Some(id) = pending.pop_front() {
        if visited.insert(id) {
            if let Some(neighbors) = graph.get(&id) {
                for &neighbor in neighbors {
                    if !visited.contains(&neighbor) {
                        pending.push_back(neighbor);
                    }
                }
                last = Some(id);
            }
        }
    }
    last.unwrap()
}

fn grid_coordinates(
    graph: &Graph<usize>,
    side_len: usize,
    top_left: &HashMap<usize, usize>,
    bottom_left: &HashMap<usize, usize>,
    top_right: &HashMap<usize, usize>,
) -> Option<HashMap<usize, (usize, usize)>> {
    let coordinates = graph
        .keys()
        .map(|&id| {
            let row = top_left[&id] as isize - bottom_left[&id] as isize + side_len as isize - 1;
            let col = top_left[&id] as isize - top_right[&id] as isize + side_len as isize - 1;
            (row >= 0 && col >= 0 && row % 2 == 0 && col % 2 == 0)
                .then_some((id, ((row / 2) as usize, (col / 2) as usize)))
        })
        .collect::<Option<HashMap<_, _>>>()?;
    let occupied = coordinates.values().copied().collect::<HashSet<_>>();
    if occupied.len() != graph.len()
        || coordinates
            .values()
            .any(|&(row, col)| row >= side_len || col >= side_len)
        || graph.iter().any(|(id, neighbors)| {
            let (row, col) = coordinates[id];
            neighbors.iter().any(|neighbor| {
                let (other_row, other_col) = coordinates[neighbor];
                row.abs_diff(other_row) + col.abs_diff(other_col) != 1
            })
        })
    {
        return None;
    }
    Some(coordinates)
}

fn part2(input: &str, extra: (usize, [(usize, (usize, usize)); 3])) -> (usize, usize) {
    let coords_match = extra.1.into_iter().collect::<HashMap<_, _>>();
    let graph = parse(input);
    let side_len = (graph.len() as f64).sqrt() as usize;
    let corner_ids = graph
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(k, _)| *k)
        .collect::<Vec<_>>();
    let distances = corner_ids
        .iter()
        .map(|&corner_id| (corner_id, graph.distances(corner_id)))
        .collect::<HashMap<_, _>>();

    corner_ids
        .iter()
        .permutations(3)
        .find_map(|corners| {
            let coordinates = grid_coordinates(
                &graph,
                side_len,
                &distances[&corners[0]],
                &distances[&corners[1]],
                &distances[&corners[2]],
            )?;
            let &(id_1_row, id_1_col) = coordinates.get(&1)?;
            let &(expected_row, expected_col) = coords_match.get(&1)?;
            let row_offset = expected_row.checked_sub(id_1_row)?;
            let col_offset = expected_col.checked_sub(id_1_col)?;
            let &(target_row, target_col) = coordinates.get(&extra.0)?;
            coords_match
                .iter()
                .all(|(id, &(row, col))| {
                    coordinates.get(id).is_some_and(|&(local_row, local_col)| {
                        local_row.checked_add(row_offset) == Some(row)
                            && local_col.checked_add(col_offset) == Some(col)
                    })
                })
                .then_some((target_row + row_offset, target_col + col_offset))
        })
        .unwrap()
}

fn main() {
    part1_test!(6);
    part1_answer!(1298);
    part2_test!((7, [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]), (12, 22));
    part2_answer!(
        (2026, [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]),
        (44, 57)
    );
}

#[test]
fn test() {
    main();
}
