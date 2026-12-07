use anyhow::Context;
use anyhow::anyhow;
use std::str::FromStr;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 5, solve_all)
}

const MAX_DISPLAY: usize = 9999;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Button {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Replace { from: usize, to: usize },
    Backspace,
    Octal,
}

impl Button {
    fn apply(self, value: usize) -> usize {
        let next = match self {
            Button::Number(n) if value == 0 => n,
            Button::Number(n) => {
                let digits = n.checked_ilog10().map_or(1, |log| log + 1);
                value * 10usize.pow(digits) + n
            }
            Button::Multiply(n) => value * n,
            Button::Divide(n) => value / n,
            Button::Replace { from, to } => {
                let (mut rest, mut replaced, mut place) = (value, 0, 1);
                loop {
                    let digit = rest % 10;
                    replaced += (if digit == from { to } else { digit }) * place;
                    rest /= 10;
                    place *= 10;
                    if rest == 0 {
                        break replaced;
                    }
                }
            }
            Button::Backspace => value / 10,
            Button::Octal => {
                let (mut rest, mut octal, mut place) = (value, 0, 1);
                while rest > 0 {
                    octal += rest % 8 * place;
                    rest /= 8;
                    place *= 10;
                }
                octal
            }
        };
        if next > MAX_DISPLAY { value } else { next }
    }
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(token: &str) -> anyhow::Result<Self> {
        let label = token
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .ok_or_else(|| anyhow!("invalid button: {token:?}"))?;
        let number = |n: &str| {
            if !n.bytes().all(|b| b.is_ascii_digit()) {
                return Err(anyhow!("invalid button: {token:?}"));
            }
            n.parse::<usize>()
                .with_context(|| format!("invalid number in button {token:?}"))
        };

        if let Some(n) = label.strip_prefix('*') {
            return Ok(Button::Multiply(number(n)?));
        }
        if let Some(n) = label.strip_prefix('/') {
            return Ok(Button::Divide(number(n)?));
        }
        if let Some((from, to)) = label.split_once("->") {
            let (from, to) = (number(from)?, number(to)?);
            if from > 9 || to > 9 {
                return Err(anyhow!("replace only supports single digits: {token:?}"));
            }
            return Ok(Button::Replace { from, to });
        }
        match label {
            "bksp" => Ok(Button::Backspace),
            "oct" => Ok(Button::Octal),
            _ => Ok(Button::Number(number(label)?)),
        }
    }
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let parsed = parse_input(input)?;
    let part_one = solve_part_one(&parsed).to_string();
    let part_two = solve_part_two(&parsed).to_string();
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(buttons: &[Button]) -> usize {
    reachable_numbers(buttons, Some(3)).sum()
}

fn solve_part_two(buttons: &[Button]) -> usize {
    reachable_numbers(buttons, None).sum()
}

fn reachable_numbers(
    buttons: &[Button],
    max_presses: Option<usize>,
) -> impl Iterator<Item = usize> {
    let mut seen = vec![false; MAX_DISPLAY + 1];
    seen[0] = true;
    let mut frontier = vec![0];

    for _ in 0..max_presses.unwrap_or(usize::MAX) {
        if frontier.is_empty() {
            break;
        }
        frontier = frontier
            .iter()
            .flat_map(|&value| buttons.iter().map(move |button| button.apply(value)))
            .filter(|&next| {
                let already_seen = std::mem::replace(&mut seen[next], true);
                !already_seen
            })
            .collect();
    }
    seen.into_iter()
        .enumerate()
        .filter_map(|(value, reached)| reached.then_some(value))
}

fn parse_input(input: &str) -> anyhow::Result<Vec<Button>> {
    input.split_whitespace().map(Button::from_str).collect()
}

#[cfg(test)]
mod tests {
    use super::Button;
    use super::parse_input;
    use super::solve_part_one;
    use super::solve_part_two;
    use utils::load_test_input;

    #[test]
    fn part_one() {
        let input = load_test_input!();
        let buttons = parse_input(&input).unwrap();
        let solution = solve_part_one(&buttons);
        assert_eq!(solution, 4268);
    }

    #[test]
    fn part_two() {
        let input = load_test_input!();
        let buttons = parse_input(&input).unwrap();
        let solution = solve_part_two(&buttons);
        assert_eq!(solution, 35332647);
    }

    #[test]
    fn button_parse_and_apply() {
        let press = |value, button: &str| button.parse::<Button>().unwrap().apply(value);
        assert_eq!(press(0, "[3]"), 3);
        assert_eq!(press(3, "[3]"), 33);
        assert_eq!(press(0, "[*11]"), 0);
        assert_eq!(press(123, "[*11]"), 1353);
        assert_eq!(press(118, "[/7]"), 16);
        assert_eq!(press(16, "[/7]"), 2);
        assert_eq!(press(101, "[1->8]"), 808);
        assert_eq!(press(0, "[0->8]"), 8);
        assert_eq!(press(123, "[oct]"), 173);
        assert_eq!(press(173, "[oct]"), 255);
        assert_eq!(press(26, "[bksp]"), 2);
        assert_eq!(press(2, "[bksp]"), 0);
        assert_eq!(press(0, "[bksp]"), 0);
        assert_eq!(press(4096, "[*2]"), 8192);
        assert_eq!(press(8192, "[*2]"), 8192);
    }
}
