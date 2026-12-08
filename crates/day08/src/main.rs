use utils::*;

fn part1(input: &str) -> String {
    let x = input
        .lines()
        .map(|line| line.split(' ').last().unwrap())
        .collect::<Vec<_>>();
    let seed = x[0];
    let start = x[1].parse::<usize>().unwrap();
    let length = x[2].parse::<usize>().unwrap();
    let mut acc = seed.chars().collect::<String>();
    let mut n = 0;
    loop {
        if start + length <= acc.len() - 1 {
            break;
        }
        let slice = acc
            .get(n..=n + n)
            .unwrap()
            .chars()
            .rev()
            .collect::<String>();
        acc.push_str(&slice);
        n += 1;
    }
    acc[start - 1..start + length - 1].to_string()
}

fn part2(input: &str) -> String {
    String::new()
}

fn main() {
    part1_test!(String::from("dceacbed"));
    part1_answer!(String::from("kqrbhfpvqrpfkqrb"));
    // part2_test!(String::from("edebcaac"));
    //     part2_answer!(0);
}

#[test]
fn test() {
    main();
}
