use anyhow::Context;
use anyhow::anyhow;
use std::ops::RangeInclusive;
use std::str::FromStr;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 11, solve_all)
}

const PI_ITEM_NUMBER: i64 = 2026;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Operation {
    Add(i64),
    SubtractFrom(i64),
}

impl FromStr for Operation {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        if let Some(x) = s.strip_prefix("acc = acc + ") {
            return Ok(Operation::Add(x.parse()?));
        }
        let x = s
            .strip_prefix("acc = ")
            .and_then(|rest| rest.strip_suffix(" - acc"))
            .with_context(|| format!("invalid operation {s:?}"))?;
        Ok(Operation::SubtractFrom(x.parse()?))
    }
}

impl Operation {
    fn undo_range(self, range: RangeInclusive<i64>) -> RangeInclusive<i64> {
        let (start, end) = range.into_inner();
        match self {
            Operation::Add(x) => start - x..=end - x,
            Operation::SubtractFrom(x) => x - end..=x - start,
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}

impl FromStr for Condition {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        if let Some(y) = s.strip_prefix("acc < ") {
            Ok(Condition::LessThan(y.parse()?))
        } else if let Some(y) = s.strip_prefix("acc > ") {
            Ok(Condition::GreaterThan(y.parse()?))
        } else {
            Err(anyhow!("invalid condition {s:?}"))
        }
    }
}

impl Condition {
    fn check(self, acc: i64) -> bool {
        match self {
            Condition::LessThan(val) => acc < val,
            Condition::GreaterThan(val) => acc > val,
        }
    }

    fn split(self, range: RangeInclusive<i64>) -> [RangeInclusive<i64>; 2] {
        let (start, end) = range.into_inner();
        match self {
            Condition::LessThan(val) => [start..=end.min(val - 1), start.max(val)..=end],
            Condition::GreaterThan(val) => [start.max(val + 1)..=end, start..=end.min(val)],
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        let (operation, condition) = match s.split_once(" if ") {
            Some((operation, condition)) => (operation, Some(condition.parse()?)),
            None => (s, None),
        };
        Ok(Instruction {
            operation: operation.parse()?,
            condition,
        })
    }
}

impl Instruction {
    fn apply(self, acc: i64) -> i64 {
        if self
            .condition
            .is_some_and(|condition| !condition.check(acc))
        {
            return acc;
        }
        match self.operation {
            Operation::Add(x) => acc + x,
            Operation::SubtractFrom(x) => x - acc,
        }
    }

    fn undo_range(self, range: RangeInclusive<i64>) -> impl Iterator<Item = RangeInclusive<i64>> {
        let undone = self.operation.undo_range(range.clone());
        let [matching, rest] = match self.condition {
            Some(condition) => {
                let [matching, _] = condition.split(undone);
                let [_, rest] = condition.split(range);
                [Some(matching), Some(rest)]
            }
            None => [Some(undone), None],
        };
        [matching, rest]
            .into_iter()
            .flatten()
            .filter(|range| !range.is_empty())
    }
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let program = parse_input(input)?;
    let part_one = solve_part_one(&program).to_string();
    let part_two = solve_part_two(&program).to_string();
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(program: &[Instruction]) -> i64 {
    program
        .iter()
        .fold(PI_ITEM_NUMBER, |acc, instruction| instruction.apply(acc))
}

fn solve_part_two(program: &[Instruction]) -> usize {
    let locations = program.iter().rev().enumerate().fold(
        vec![RangeInclusive::new(PI_ITEM_NUMBER, PI_ITEM_NUMBER)],
        |ranges, (step, instruction)| {
            let mut ranges: Vec<_> = ranges
                .into_iter()
                .flat_map(|range| instruction.undo_range(range))
                .collect();
            merge(&mut ranges);
            if step < 5 {
                eprintln!("undone {}: {ranges:?}", step + 1);
            }
            ranges
        },
    );
    locations
        .iter()
        .map(|range| (range.end() - range.start() + 1) as usize)
        .sum()
}

fn merge(ranges: &mut Vec<RangeInclusive<i64>>) {
    ranges.sort_unstable_by_key(|range| *range.start());
    ranges.dedup_by(|next, last| {
        let touches = *next.start() <= last.end() + 1;
        if touches {
            *last = *last.start()..=*last.end().max(next.end());
        }
        touches
    });
}

fn parse_input(input: &str) -> anyhow::Result<Vec<Instruction>> {
    input.lines().map(str::parse).collect()
}

#[cfg(test)]
mod tests {
    use super::parse_input;
    use super::solve_part_one;
    use super::solve_part_two;
    use utils::load_test_input;

    #[test]
    fn part_one() {
        let input = load_test_input!();
        let program = parse_input(&input).unwrap();
        let solution = solve_part_one(&program);
        assert_eq!(solution, 3545);
    }

    #[test]
    fn part_two() {
        let input = load_test_input!();
        let program = parse_input(&input).unwrap();
        let solution = solve_part_two(&program);
        assert_eq!(solution, 40);
    }
}
