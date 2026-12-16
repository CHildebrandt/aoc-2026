use std::{collections::HashMap, ops::AddAssign};

use itertools::Itertools;
use utils::*;

fn solve<const REVERSE: bool>(input: &str) -> usize {
    input
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .fold(HashMap::<usize, usize>::new(), |mut acc, curr| {
            acc.entry(curr).or_insert(0).add_assign(1);
            acc
        })
        .iter()
        .sorted_by(|a, b| {
            if REVERSE {
                a.1.cmp(b.1).reverse()
            } else {
                a.1.cmp(b.1)
            }
        })
        .map(|x| x.0)
        .take(3)
        .product()
}

fn part1(input: &str) -> usize {
    solve::<true>(input)
}

fn part2(input: &str) -> usize {
    solve::<false>(input)
}

fn main() {
    part1_test!(186276);
    part1_answer!(225441216);
    part2_test!(193050);
    part2_answer!(62025920);
}

#[test]
fn test() {
    main();
}
