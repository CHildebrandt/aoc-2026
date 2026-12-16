use std::collections::HashSet;

use itertools::Itertools;
use utils::*;

#[derive(Debug, Clone)]
enum Button {
    A(u8),
    Mult(u8),
    Div(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: usize) -> usize {
        match self {
            Button::A(a) if value == 0 => *a as usize,
            Button::A(a) if value > 999 => value,
            Button::A(a) => value * 10 + *a as usize,
            Button::Mult(a) => {
                let new_value = value * (*a as usize);
                if new_value > 9999 { value } else { new_value }
            }
            Button::Div(a) => value / (*a as usize),
            Button::Replace(a, b) => {
                let s = value.to_string();
                let s = s.replace(&a.to_string(), &b.to_string());
                s.parse().unwrap()
            }
            Button::Octal => {
                0x77;
                let s = format!("{:o}", value);
                let new_value = s.parse().unwrap();
                if new_value > 9999 { value } else { new_value }
            }
            Button::Backspace => {
                let s = value.to_string();
                let s = &s[..s.len() - 1];
                s.parse().unwrap_or(0)
            }
        }
    }
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let value = &value[1..(value.len() - 1)];
        if value.starts_with('*') {
            Self::Mult(value[1..].parse().unwrap())
        } else if value.starts_with('/') {
            Self::Div(value[1..].parse().unwrap())
        } else if value.chars().nth(1) == Some('-') {
            Self::Replace(
                value.chars().nth(0).unwrap().to_digit(10).unwrap() as u8,
                value.chars().nth(3).unwrap().to_digit(10).unwrap() as u8,
            )
        } else if value == "oct" {
            Self::Octal
        } else if value == "bksp" {
            Self::Backspace
        } else {
            Self::A(value.parse().unwrap())
        }
    }
}

fn part1(input: &str) -> usize {
    let buttons = input.split(' ').map(Button::from).collect::<Vec<_>>();
    (1..=3)
        .flat_map(|n| std::iter::repeat_n(buttons.iter(), n).multi_cartesian_product())
        .map(|permutation| permutation.iter().fold(0, |acc, button| button.apply(acc)))
        .collect::<HashSet<_>>()
        .iter()
        .sum()
}

fn part2(input: &str) -> usize {
    let buttons = input.split(' ').map(Button::from).collect::<Vec<_>>();
    let mut results = HashSet::from([0]);
    let mut pending = vec![0];
    while let Some(result) = pending.pop() {
        for button in &buttons {
            let next = button.apply(result);
            if results.insert(next) {
                pending.push(next);
            }
        }
    }
    results.iter().sum()
}

fn main() {
    part1_test!(4268);
    part1_answer!(21037);
    part2_test!(35332647);
    part2_answer!(40146633);
}

#[test]
fn test() {
    main();
}
