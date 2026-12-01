use itertools::Itertools;
use std::str::FromStr;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 1, solve_all)
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let numbers = parse_input(input)?;
    let counts = sorted_counts(&numbers);
    let part_one = solve_part_one(&counts).to_string();
    let part_two = solve_part_two(&counts).to_string();
    Ok(Solution { part_one, part_two })
}

fn sorted_counts(numbers: &[u32]) -> Vec<(u32, usize)> {
    numbers
        .iter()
        .copied()
        .counts()
        .into_iter()
        .sorted_by_key(|&(value, count)| (count, value))
        .collect()
}

fn solve_part_one(counts: &[(u32, usize)]) -> u32 {
    counts
        .iter()
        .rev()
        .take(3)
        .map(|&(value, _)| value)
        .product()
}

fn solve_part_two(counts: &[(u32, usize)]) -> u32 {
    counts.iter().take(3).map(|&(value, _)| value).product()
}

fn parse_input(input: &str) -> anyhow::Result<Vec<u32>> {
    Ok(input
        .lines()
        .map(u32::from_str)
        .collect::<Result<Vec<_>, _>>()?)
}

#[cfg(test)]
mod tests {
    use super::parse_input;
    use super::solve_part_one;
    use super::solve_part_two;
    use super::sorted_counts;
    use utils::load_test_input;

    #[test]
    fn part_one() {
        let input = load_test_input!();
        let numbers = parse_input(&input).unwrap();
        let counts = sorted_counts(&numbers);
        let solution = solve_part_one(&counts);
        assert_eq!(solution, 186276);
    }

    #[test]
    fn part_two() {
        let input = load_test_input!();
        let numbers = parse_input(&input).unwrap();
        let counts = sorted_counts(&numbers);
        let solution = solve_part_two(&counts);
        assert_eq!(solution, 193050);
    }
}
