use utils::*;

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

    fn eval_conditionless_rev_interval(&self, (lo, hi): (isize, isize)) -> (isize, isize) {
        match self {
            Expression::Add(lhs, _) => (lo - *lhs, hi - *lhs),
            Expression::Sub(lhs, _) => (*lhs - hi, *lhs - lo),
        }
    }

    fn eval_rev_interval(
        &self,
        (lo, hi): (isize, isize),
    ) -> (Option<(isize, isize)>, Option<(isize, isize)>) {
        let (candidate_lo, candidate_hi) = self.eval_conditionless_rev_interval((lo, hi));
        match self.condition() {
            None => (Some((candidate_lo, candidate_hi)), None),
            Some(Condition::LessThan(x)) => {
                let condtion_true = (candidate_lo <= candidate_hi.min(*x - 1))
                    .then(|| (candidate_lo, candidate_hi.min(*x - 1)));
                let condition_false = (lo.max(*x) <= hi).then(|| (lo.max(*x), hi));
                (condtion_true, condition_false)
            }
            Some(Condition::MoreThan(x)) => {
                let condition_true = (candidate_lo.max(*x + 1) <= candidate_hi)
                    .then(|| (candidate_lo.max(*x + 1), candidate_hi));
                let condition_false = (lo <= hi.min(*x)).then(|| (lo, hi.min(*x)));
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

fn merge_intervals(mut intervals: Vec<(isize, isize)>) -> Vec<(isize, isize)> {
    if intervals.is_empty() {
        return intervals;
    }
    intervals.sort_unstable();
    let mut merged = Vec::with_capacity(intervals.len());
    let mut current = intervals[0];

    for (lo, hi) in intervals.into_iter().skip(1) {
        if lo.saturating_sub(1) <= current.1 {
            current.1 = current.1.max(hi);
        } else {
            merged.push(current);
            current = (lo, hi);
        }
    }
    merged.push(current);
    merged
}

fn part2(input: &str) -> usize {
    const ITEM_NUMBER: isize = 2026;
    let mut curr = vec![(ITEM_NUMBER, ITEM_NUMBER)];

    for expr in input.lines().map(Expression::from).rev() {
        let mut next = Vec::with_capacity(curr.len() * 2);
        for interval in curr {
            let (a, b) = expr.eval_rev_interval(interval);
            if let Some(iv) = a {
                next.push(iv);
            }
            if let Some(iv) = b {
                next.push(iv);
            }
        }
        curr = merge_intervals(next);
    }

    curr.into_iter()
        .map(|(lo, hi)| (hi - lo + 1) as usize)
        .sum()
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
