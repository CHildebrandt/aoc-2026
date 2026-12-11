use utils::*;

enum Condition {
    MoreThan(isize),
    LessThan(isize),
}

enum Expression {
    LhsAdd(isize, Option<Condition>),
    LhsSub(isize, Option<Condition>),
    RhsAdd(isize, Option<Condition>),
    RhsSub(isize, Option<Condition>),
}

impl Expression {
    fn condition(&self) -> Option<&Condition> {
        match self {
            Expression::LhsAdd(_, condition) => condition.as_ref(),
            Expression::LhsSub(_, condition) => condition.as_ref(),
            Expression::RhsAdd(_, condition) => condition.as_ref(),
            Expression::RhsSub(_, condition) => condition.as_ref(),
        }
    }

    fn eval(&self, value: isize) -> isize {
        match self.condition() {
            Some(Condition::LessThan(x)) => {
                if value >= *x {
                    return value;
                }
            }
            Some(Condition::MoreThan(x)) => {
                if value <= *x {
                    return value;
                }
            }
            _ => {}
        }
        match self {
            Expression::LhsAdd(lhs, _) => *lhs + value,
            Expression::LhsSub(lhs, _) => *lhs - value,
            Expression::RhsAdd(rhs, _) => value + *rhs,
            Expression::RhsSub(rhs, _) => value - *rhs,
        }
    }
}

impl From<&str> for Expression {
    fn from(line: &str) -> Self {
        let split = line.split_whitespace().collect::<Vec<_>>();
        let is_lhs = split[2] != "acc";
        let is_add = split[3] == "+";
        let condition = if split.len() > 5 {
            match split[7] {
                "<" => Some(Condition::LessThan(split[8].parse::<isize>().unwrap())),
                ">" => Some(Condition::MoreThan(split[8].parse::<isize>().unwrap())),
                _ => unreachable!(),
            }
        } else {
            None
        };
        if is_lhs {
            if is_add {
                Expression::LhsAdd(split[2].parse::<isize>().unwrap(), condition)
            } else {
                Expression::LhsSub(split[2].parse::<isize>().unwrap(), condition)
            }
        } else {
            if is_add {
                Expression::RhsAdd(split[4].parse::<isize>().unwrap(), condition)
            } else {
                Expression::RhsSub(split[4].parse::<isize>().unwrap(), condition)
            }
        }
    }
}

fn part1(input: &str) -> isize {
    input
        .lines()
        .map(Expression::from)
        .fold(2026, |acc, expr| expr.eval(acc))
}

fn part2(input: &str) -> usize {
    0
}

fn main() {
    part1_test!(3545);
    part1_answer!(15206733);
    //     part2_test!(0);
    //     part2_answer!(0);
}

#[test]
fn test() {
    main();
}
