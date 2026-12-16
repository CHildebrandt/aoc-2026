use utils::{
    interval::{Interval, merge_intervals},
    *,
};

enum Condition {
    MoreThan(isize),
    LessThan(isize),
}

enum Expression {
    Add(isize, Option<Condition>),
    Sub(isize, Option<Condition>),
}

impl Expression {
    fn condition(&self) -> Option<&Condition> {
        match self {
            Expression::Add(_, condition) => condition.as_ref(),
            Expression::Sub(_, condition) => condition.as_ref(),
        }
    }

    fn eval_conditionless(&self, value: isize) -> isize {
        match self {
            Expression::Add(lhs, _) => *lhs + value,
            Expression::Sub(lhs, _) => *lhs - value,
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
        self.eval_conditionless(value)
    }

    fn eval_conditionless_rev_interval(&self, interval: &Interval<isize>) -> Interval<isize> {
        match self {
            Expression::Add(lhs, _) => interval.shift_back(*lhs),
            Expression::Sub(lhs, _) => interval.shift_back_rhs(*lhs),
        }
    }

    fn eval_rev_interval(
        &self,
        interval: &Interval<isize>,
    ) -> (Option<Interval<isize>>, Option<Interval<isize>>) {
        let candidate = self.eval_conditionless_rev_interval(interval);
        match self.condition() {
            None => (Some(candidate), None),
            Some(Condition::LessThan(x)) => {
                let condtion_true = (candidate.start() <= candidate.last().min(&(*x - 1)))
                    .then(|| Interval::new(*candidate.start(), (*candidate.last()).min(*x - 1)));
                let condition_false = ((*interval.start()).max(*x) <= *interval.last())
                    .then(|| Interval::new((*interval.start()).max(*x), *interval.last()));
                (condtion_true, condition_false)
            }
            Some(Condition::MoreThan(x)) => {
                let condition_true = ((*candidate.start()).max(*x + 1) <= *candidate.last())
                    .then(|| Interval::new((*candidate.start()).max(*x + 1), *candidate.last()));
                let condition_false = (*interval.start() <= *interval.last().min(x))
                    .then(|| Interval::new(*interval.start(), *interval.last().min(x)));
                (condition_true, condition_false)
            }
        }
    }
}

impl From<&str> for Expression {
    fn from(line: &str) -> Self {
        let split = line.split_whitespace().collect::<Vec<_>>();
        let is_add = split[3] == "+";
        let condition = if split.len() > 5 {
            let value = split[8].parse::<isize>().unwrap();
            match split[7] {
                "<" => Some(Condition::LessThan(value)),
                ">" => Some(Condition::MoreThan(value)),
                _ => unreachable!(),
            }
        } else {
            None
        };
        if is_add {
            Expression::Add(split[4].parse::<isize>().unwrap(), condition)
        } else {
            Expression::Sub(split[2].parse::<isize>().unwrap(), condition)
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
    const ITEM_NUMBER: isize = 2026;
    let mut curr = vec![Interval::new(ITEM_NUMBER, ITEM_NUMBER)];

    for expr in input.lines().map(Expression::from).rev() {
        let mut next = Vec::with_capacity(curr.len() * 2);
        for interval in curr {
            let (a, b) = expr.eval_rev_interval(&interval);
            if let Some(iv) = a {
                next.push(iv);
            }
            if let Some(iv) = b {
                next.push(iv);
            }
        }
        curr = merge_intervals(next);
    }

    curr.into_iter().map(|interval| interval.len() + 1).sum()
}

fn main() {
    part1_test!(3545);
    part1_answer!(15206733);
    part2_test!(40);
    part2_answer!(134650287810228);
}

#[test]
fn test() {
    main();
}
