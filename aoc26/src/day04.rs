use anyhow::anyhow;
use itertools::Itertools;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 4, solve_all)
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let parsed = parse_input(input)?;
    let part_one = solve_part_one(&parsed).to_string();
    let part_two = solve_part_two(&parsed).to_string();
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(barcodes: &[Vec<char>]) -> usize {
    barcodes
        .iter()
        .map(|barcode| min_required_instructions(barcode))
        .sum()
}

fn solve_part_two(barcodes: &[Vec<char>]) -> usize {
    min_required_instructions(&barcodes.concat())
}

fn min_required_instructions(barcode: &[char]) -> usize {
    let n_colors = barcode.iter().filter(|&&c| c != '?').unique().count();
    if n_colors <= 1 {
        return 1;
    }

    (n_colors..barcode.len())
        .find(|&pattern_len| fits_pattern(barcode, pattern_len))
        .unwrap_or(barcode.len())
}

fn fits_pattern(barcode: &[char], pattern_len: usize) -> bool {
    (0..pattern_len).all(|slot| {
        let slot_colors = barcode.iter().skip(slot).step_by(pattern_len);
        slot_colors.filter(|&&color| color != '?').all_equal()
    })
}

fn parse_input(input: &str) -> anyhow::Result<Vec<Vec<char>>> {
    input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    'r' | 'o' | 'y' | 'g' | 'b' | 'v' | '?' => Ok(c),
                    _ => Err(anyhow!("invalid colour: {c:?}")),
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::parse_input;
    use super::solve_part_one;
    use super::solve_part_two;
    use utils::load_test_input;

    #[test]
    fn part_one() {
        let input = load_test_input!(1);
        let barcodes = parse_input(&input).unwrap();
        let solution = solve_part_one(&barcodes);
        assert_eq!(solution, 16);
    }

    #[test]
    fn part_two() {
        let input = load_test_input!(2);
        let barcodes = parse_input(&input).unwrap();
        let solution = solve_part_two(&barcodes);
        assert_eq!(solution, 16);
    }
}
