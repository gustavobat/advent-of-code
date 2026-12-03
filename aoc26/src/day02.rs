use anyhow::anyhow;
use itertools::Itertools;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 2, solve_all)
}

const COLOR_ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let colors = parse_input(input)?;
    let part_one = solve_part_one(&colors).to_string();
    let part_two = solve_part_two(&colors).to_string();
    Ok(Solution { part_one, part_two })
}

fn color_index(color: char) -> Option<usize> {
    COLOR_ORDER.iter().position(|&c| c == color)
}

fn distance(from: char, to: char) -> usize {
    let len = COLOR_ORDER.len();
    let from = color_index(from).expect("colours are validated in parse_input");
    let to = color_index(to).expect("colours are validated in parse_input");
    (to + len - 1 - from) % len + 1
}

fn solve_part_one(colors: &[char]) -> usize {
    std::iter::once('r')
        .chain(colors.iter().copied())
        .tuple_windows()
        .map(|(from, to)| distance(from, to))
        .sum()
}

fn solve_part_two(colors: &[char]) -> usize {
    let len = COLOR_ORDER.len();
    let max_distance_order = (0..len).map(|step| COLOR_ORDER[(len - step) % len]);

    let counts = colors.iter().copied().counts();
    let mut current = 'r';
    let mut total = 0;
    for color in max_distance_order {
        let Some(&count) = counts.get(&color) else {
            continue;
        };
        total += distance(current, color) + len * (count - 1);
        current = color;
    }
    total
}

fn parse_input(input: &str) -> anyhow::Result<Vec<char>> {
    input
        .trim()
        .chars()
        .map(|c| {
            color_index(c)
                .map(|_| c)
                .ok_or_else(|| anyhow!("invalid colour: {c:?}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::distance;
    use super::parse_input;
    use super::solve_part_one;
    use super::solve_part_two;

    #[test]
    fn distances() {
        assert_eq!(distance('r', 'o'), 1);
        assert_eq!(distance('r', 'r'), 6);
        assert_eq!(distance('r', 'v'), 5);
        assert_eq!(distance('v', 'r'), 1);
        assert_eq!(distance('o', 'r'), 5);
        assert_eq!(distance('y', 'b'), 2);
    }

    #[test]
    fn part_one() {
        let cases = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];
        for (input, expected) in cases {
            let colors = parse_input(input).unwrap();
            assert_eq!(solve_part_one(&colors), expected, "input: {input}");
        }
    }

    #[test]
    fn part_two() {
        let cases = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ];
        for (input, expected) in cases {
            let colors = parse_input(input).unwrap();
            assert_eq!(solve_part_two(&colors), expected, "input: {input}");
        }
    }
}
