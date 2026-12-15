use anyhow::Context;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 8, solve_all)
}

const START_OFFSET: usize = 100_000_000_000_000;

struct Parameters<'a> {
    seed: &'a [u8],
    start: usize,
    length: usize,
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let parameters = parse_input(input)?;
    let part_one = solve_part_one(&parameters);
    let part_two = solve_part_two(&parameters);
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(parameters: &Parameters) -> String {
    password(parameters, parameters.start)
}

fn solve_part_two(parameters: &Parameters) -> String {
    password(parameters, parameters.start + START_OFFSET)
}

fn password(parameters: &Parameters, start: usize) -> String {
    let first = start - 1;
    (first..first + parameters.length)
        .map(|position| char_at(parameters.seed, position) as char)
        .collect()
}

fn char_at(seed: &[u8], position: usize) -> u8 {
    if position < seed.len() {
        return seed[position];
    }
    let (step, len) = step_containing(seed.len(), position);
    let from_end = len - 1 - position;
    char_at(seed, step - 1 + from_end)
}

fn step_containing(seed_len: usize, position: usize) -> (usize, usize) {
    let missing = position - seed_len + 1;
    let triangle = |step: usize| step * (step + 1) / 2;
    let mut step = ((8 * missing + 1).isqrt() - 1) / 2;
    if triangle(step) < missing {
        step += 1;
    }
    (step, seed_len + triangle(step))
}

fn parse_input(input: &str) -> anyhow::Result<Parameters<'_>> {
    let value = |prefix: &str| {
        input
            .lines()
            .find_map(|line| line.strip_prefix(prefix))
            .with_context(|| format!("missing {prefix:?} line"))
    };
    let number = |prefix: &str| -> anyhow::Result<usize> {
        value(prefix)?
            .parse()
            .with_context(|| format!("invalid number after {prefix:?}"))
    };
    Ok(Parameters {
        seed: value("Seed: ")?.as_bytes(),
        start: number("Password start: ")?,
        length: number("Password length: ")?,
    })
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
        let parameters = parse_input(&input).unwrap();
        let solution = solve_part_one(&parameters);
        assert_eq!(solution, "dceacbed");
    }

    #[test]
    fn part_two() {
        let input = load_test_input!();
        let parameters = parse_input(&input).unwrap();
        let solution = solve_part_two(&parameters);
        assert_eq!(solution, "edebcaac");
    }
}
