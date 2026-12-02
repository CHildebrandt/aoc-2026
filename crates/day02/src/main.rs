use itertools::Itertools;
use std::cmp::Ordering;
use utils::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    const ALL: &'static [Waypoint] = &[
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ];

    fn distance(&self, other: &Waypoint) -> usize {
        let self_index = *self as usize;
        let other_index = *other as usize;
        match self_index.cmp(&other_index) {
            Ordering::Equal => Self::ALL.len(),
            Ordering::Greater => Self::ALL.len() - (self_index - other_index),
            Ordering::Less => other_index - self_index,
        }
    }

    fn max_distance_sort_value(&self) -> usize {
        match self {
            Waypoint::Red => 0,
            Waypoint::Orange => 5,
            Waypoint::Yellow => 4,
            Waypoint::Green => 3,
            Waypoint::Blue => 2,
            Waypoint::Violet => 1,
        }
    }
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!("Invalid waypoint character"),
        }
    }
}

fn part1(input: &str) -> usize {
    input
        .chars()
        .map(Waypoint::from)
        .fold((0, Waypoint::Red), |(acc, prev), curr| {
            (acc + prev.distance(&curr), curr)
        })
        .0
}

fn part2(input: &str) -> usize {
    input
        .chars()
        .map(Waypoint::from)
        .sorted_by(|a, b| {
            a.max_distance_sort_value()
                .cmp(&b.max_distance_sort_value())
        })
        .fold((0, Waypoint::Red), |(acc, prev), curr| {
            (acc + prev.distance(&curr), curr)
        })
        .0
}

fn main() {
    part1_test!(23);
    part1_answer!(3337);
    part2_test!(103);
    part2_answer!(5539);
}

#[test]
fn test() {
    main();
}
