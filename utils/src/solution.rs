use std::fmt::Display;

pub use inventory;

pub struct Solution {
    pub part_one: String,
    pub part_two: Option<String>,
}

impl Solution {
    pub fn new(part_one: impl Display, part_two: impl Display) -> Self {
        Solution {
            part_one: part_one.to_string(),
            part_two: Some(part_two.to_string()),
        }
    }

    pub fn part_one_only(part_one: impl Display) -> Self {
        Solution {
            part_one: part_one.to_string(),
            part_two: None,
        }
    }

    pub fn part(&self, part: u8) -> Option<&str> {
        match part {
            1 => Some(&self.part_one),
            2 => self.part_two.as_deref(),
            _ => None,
        }
    }
}

pub struct Solver {
    pub year: u16,
    pub day: u8,
    pub solver: fn(&str) -> anyhow::Result<Solution>,
}

impl Solver {
    pub const fn new(year: u16, day: u8, solver: fn(&str) -> anyhow::Result<Solution>) -> Self {
        Solver { year, day, solver }
    }
}

impl Display for Solver {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Solver for year {} day {}", self.year, self.day)
    }
}

inventory::collect!(Solver);

pub const fn year_from_crate_name(name: &str) -> u16 {
    match name.as_bytes() {
        [b'a', b'o', b'c', tens, units] if tens.is_ascii_digit() && units.is_ascii_digit() => {
            2000 + ((*tens - b'0') * 10 + (*units - b'0')) as u16
        }
        _ => panic!("solver crates must be named `aocYY`"),
    }
}

pub const fn day_from_file_path(path: &str) -> u8 {
    let bytes = path.as_bytes();
    let len = bytes.len();
    assert!(
        len >= 8
            && bytes[len - 8] == b'd'
            && bytes[len - 7] == b'a'
            && bytes[len - 6] == b'y'
            && bytes[len - 5].is_ascii_digit()
            && bytes[len - 4].is_ascii_digit()
            && bytes[len - 3] == b'.'
            && bytes[len - 2] == b'r'
            && bytes[len - 1] == b's',
        "solver files must be named `dayNN.rs`"
    );
    (bytes[len - 5] - b'0') * 10 + (bytes[len - 4] - b'0')
}

#[macro_export]
macro_rules! register_solver {
    ($solver:path) => {
        $crate::solution::inventory::submit! {
            $crate::solution::Solver::new(
                $crate::solution::year_from_crate_name(env!("CARGO_PKG_NAME")),
                $crate::solution::day_from_file_path(file!()),
                $solver,
            )
        }
    };
}

#[cfg(test)]
mod tests {
    use super::Solution;
    use super::day_from_file_path;
    use super::year_from_crate_name;

    #[test]
    fn year_from_crate() {
        assert_eq!(year_from_crate_name("aoc24"), 2024);
        assert_eq!(year_from_crate_name("aoc26"), 2026);
    }

    #[test]
    fn day_from_path() {
        assert_eq!(day_from_file_path("aoc26/src/day07.rs"), 7);
        assert_eq!(day_from_file_path("src/day12.rs"), 12);
    }

    #[test]
    fn solution_parts() {
        let both = Solution::new(1, "two");
        assert_eq!(both.part(1), Some("1"));
        assert_eq!(both.part(2), Some("two"));

        let single = Solution::part_one_only(42);
        assert_eq!(single.part(1), Some("42"));
        assert_eq!(single.part(2), None);
    }
}
