use utils::*;

struct PasswordParams<'a> {
    seed: &'a str,
    start: usize,
    length: usize,
}

fn parse<'a>(input: &'a str) -> PasswordParams<'a> {
    let x = input
        .lines()
        .map(|line| line.split(' ').last().unwrap())
        .collect::<Vec<_>>();
    PasswordParams {
        seed: x[0],
        start: x[1].parse::<usize>().unwrap(),
        length: x[2].parse::<usize>().unwrap(),
    }
}

fn part1(input: &str) -> String {
    let params = parse(input);
    let mut acc = params.seed.chars().collect::<String>();
    let mut n = 0;
    loop {
        if params.start + params.length <= acc.len() - 1 {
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
    acc[params.start - 1..params.start + params.length - 1].to_string()
}

fn part2(input: &str) -> String {
    let mut params = parse(input);
    params.start += 100000000000000;
    (params.start - 1..params.start + params.length - 1)
        .map(|requested_index| {
            let mut p = requested_index;

            while p >= params.seed.len() {
                let q = p - params.seed.len();
                let discriminant = 8 * q + 1;
                let mut k = (discriminant.isqrt() - 1) / 2 + 1;
                while k * (k - 1) / 2 > q {
                    k -= 1;
                }
                while k * (k + 1) / 2 <= q {
                    k += 1;
                }
                let i = q - k * (k - 1) / 2;
                p = 2 * k - 2 - i;
            }
            p
        })
        .map(|n| params.seed.chars().nth(n).unwrap())
        .collect()
}

fn main() {
    part1_test!(String::from("dceacbed"));
    part1_answer!(String::from("kqrbhfpvqrpfkqrb"));
    part2_test!(String::from("edebcaac"));
    part2_answer!(String::from("bhffprqvpbhqkfqv"));
}

#[test]
fn test() {
    main();
}
