use utils::*;

fn min_len(line: &str) -> usize {
    let len = line.len();
    for min in 1..len {
        let mut columns = line.chars();
        let matches = (0..min).all(|_| {
            let mut values = columns.clone().step_by(min).filter(|&c| c != '?');
            columns.next();
            values
                .next()
                .is_none_or(|first| values.all(|value| value == first))
        });
        if matches {
            return min;
        }
    }
    len.max(1)
}

fn part1(input: &str) -> usize {
    input.lines().map(min_len).sum()
}

fn part2(input: &str) -> usize {
    min_len(&input.lines().collect::<String>())
}

fn main() {
    part1_test!(16);
    part1_answer!(8076);
    part2_test!(16);
    part2_answer!(1520);
}

#[test]
fn test() {
    main();
}
