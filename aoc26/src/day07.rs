use anyhow::Context;
use std::collections::HashMap;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 7, solve_all)
}

const TARGET: &str = "X";

enum Instruction<'a> {
    Known {
        position: (isize, isize),
    },
    Relative {
        offset: (isize, isize),
        from: &'a str,
    },
    Between {
        first: &'a str,
        second: &'a str,
    },
}

type Instructions<'a> = [(&'a str, Instruction<'a>)];

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let parsed = parse_input(input)?;
    let (x, y) = solve_part_one(&parsed)?;
    let part_one = format!("{x},{y}");
    let (x, y) = solve_part_two(&parsed, TARGET)?;
    let part_two = format!("{x},{y}");
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(instructions: &Instructions) -> anyhow::Result<(usize, usize)> {
    locate(instructions, "SHOVEL")
}

fn solve_part_two(instructions: &Instructions, target: &str) -> anyhow::Result<(usize, usize)> {
    locate(instructions, target)
}

fn locate(instructions: &Instructions, target: &str) -> anyhow::Result<(usize, usize)> {
    let mut indices = HashMap::new();
    let mut index = |name| {
        let len = indices.len();
        *indices.entry(name).or_insert(len)
    };
    let rows: Vec<_> = instructions
        .iter()
        .map(|&(name, ref instruction)| match *instruction {
            Instruction::Known { position } => Row::new(
                vec![(index(name), 1.0)],
                (position.0 as f64, position.1 as f64),
            ),
            Instruction::Relative { offset, from } => Row::new(
                vec![(index(name), 1.0), (index(from), -1.0)],
                (offset.0 as f64, offset.1 as f64),
            ),
            Instruction::Between { first, second } => Row::new(
                vec![
                    (index(name), 2.0),
                    (index(first), -1.0),
                    (index(second), -1.0),
                ],
                (0.0, 0.0),
            ),
        })
        .collect();
    let target_index = *indices
        .get(target)
        .with_context(|| format!("no instruction for {target}"))?;

    let row = solve_for(rows, indices.len(), target_index)
        .with_context(|| format!("{target} position is not determined"))?;
    let coefficient = row.terms[0].1;
    let coordinate = |value: f64| (value / coefficient).round() as usize;
    Ok((coordinate(row.rhs.0), coordinate(row.rhs.1)))
}

const EPSILON: f64 = 1e-15;

#[derive(Default)]
struct Row {
    terms: Vec<(usize, f64)>,
    rhs: (f64, f64),
}

impl Row {
    fn new(mut terms: Vec<(usize, f64)>, rhs: (f64, f64)) -> Self {
        terms.sort_unstable_by_key(|&(column, _)| column);
        terms.dedup_by(|next, kept| {
            let same = next.0 == kept.0;
            if same {
                kept.1 += next.1;
            }
            same
        });
        terms.retain(|&(_, coefficient)| coefficient.abs() > EPSILON);
        Self { terms, rhs }
    }

    fn coefficient(&self, column: usize) -> f64 {
        self.terms
            .binary_search_by_key(&column, |&(c, _)| c)
            .map_or(0.0, |i| self.terms[i].1)
    }

    fn eliminate(&mut self, pivot: &Row, column: usize) {
        let ratio = self.coefficient(column) / pivot.coefficient(column);
        let terms = self
            .terms
            .iter()
            .copied()
            .chain(pivot.terms.iter().map(|&(c, value)| (c, -value * ratio)))
            .collect();
        let rhs = (
            self.rhs.0 - pivot.rhs.0 * ratio,
            self.rhs.1 - pivot.rhs.1 * ratio,
        );
        *self = Row::new(terms, rhs);
    }
}

fn solve_for(mut rows: Vec<Row>, unknowns: usize, target: usize) -> Option<Row> {
    let mut occurrences = vec![Vec::new(); unknowns];
    for (id, row) in rows.iter().enumerate() {
        for &(column, _) in &row.terms {
            occurrences[column].push(id);
        }
    }
    let mut singles: Vec<_> = (0..rows.len())
        .filter(|&id| rows[id].terms.len() == 1)
        .collect();
    let mut columns = (0..unknowns).filter(|&column| column != target);
    loop {
        let (column, pivot_id) = match singles.pop() {
            Some(id) => {
                let [(column, _)] = rows[id].terms[..] else {
                    continue;
                };
                if column == target {
                    return Some(std::mem::take(&mut rows[id]));
                }
                (column, Some(id))
            }
            None => (columns.next()?, None),
        };
        let mut containing: Vec<_> = occurrences[column]
            .iter()
            .copied()
            .filter(|&id| rows[id].coefficient(column) != 0.0)
            .collect();
        containing.sort_unstable();
        containing.dedup();
        let shortest = || {
            containing
                .iter()
                .copied()
                .min_by_key(|&id| rows[id].terms.len())
        };
        let Some(pivot_id) = pivot_id.or_else(shortest) else {
            continue;
        };
        let pivot = std::mem::take(&mut rows[pivot_id]);
        for id in containing.into_iter().filter(|&id| id != pivot_id) {
            rows[id].eliminate(&pivot, column);
            for &(c, _) in &rows[id].terms {
                occurrences[c].push(id);
            }
            if rows[id].terms.len() == 1 {
                singles.push(id);
            }
        }
    }
}

fn parse_input(input: &str) -> anyhow::Result<Vec<(&str, Instruction<'_>)>> {
    input.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> anyhow::Result<(&str, Instruction<'_>)> {
    let (name, rest) = line
        .split_once(" is ")
        .with_context(|| format!("missing \"is\" in line {line:?}"))?;
    let parse_pair = |pair: &str| -> anyhow::Result<(isize, isize)> {
        let (x, y) = pair
            .split_once(',')
            .with_context(|| format!("missing comma in line {line:?}"))?;
        let invalid_number = || format!("invalid number in line {line:?}");
        Ok((
            x.parse().with_context(invalid_number)?,
            y.parse().with_context(invalid_number)?,
        ))
    };
    if let Some(position) = rest.strip_prefix("at ") {
        let position = parse_pair(position)?;
        return Ok((name, Instruction::Known { position }));
    }
    if let Some(points) = rest.strip_prefix("between ") {
        let (first, second) = points
            .split_once(" and ")
            .with_context(|| format!("missing \"and\" in line {line:?}"))?;
        return Ok((name, Instruction::Between { first, second }));
    }
    let (offset, from) = rest
        .split_once(" from ")
        .with_context(|| format!("unknown instruction in line {line:?}"))?;
    let offset = parse_pair(offset)?;
    Ok((name, Instruction::Relative { offset, from }))
}

#[cfg(test)]
mod tests {
    use super::locate;
    use super::parse_input;
    use utils::load_test_input;

    #[test]
    fn both_parts() {
        let input = load_test_input!();
        let instructions = parse_input(&input).unwrap();
        let solution = locate(&instructions, "SHOVEL").unwrap();
        assert_eq!(solution, (10185, 13797));
    }
}
