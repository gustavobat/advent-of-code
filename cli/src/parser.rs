use anyhow::anyhow;
use clap::Parser;
use clap::Subcommand;
use std::str::FromStr;

#[derive(Parser, Debug)]
#[command(author, version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Build and run solutions (both year and day are optional)
    Run {
        /// Year of the puzzle (e.g., 2023). If omitted, run all years.
        #[arg(short, long, value_parser = Year::from_str)]
        year: Option<Year>,

        /// Day of the puzzle (1-25). If omitted, run all days for the given year(s).
        #[arg(short, long, value_parser = Day::from_str)]
        day: Option<Day>,
    },

    /// List matching solvers without executing them (both year and day are optional)
    List {
        /// Year of the puzzle (e.g., 2023). If omitted, list all years.
        #[arg(short, long, value_parser = Year::from_str)]
        year: Option<Year>,

        /// Day of the puzzle (1-25). If omitted, list all days for the given year(s).
        #[arg(short, long, value_parser = Day::from_str)]
        day: Option<Day>,
    },

    /// Bootstrap a new year crate (aocNN) with a placeholder for day 1
    Bootstrap {
        /// Year to bootstrap (e.g., 2026)
        #[arg(short, long)]
        year: u16,
    },

    /// Download puzzle inputs from adventofcode.com (both year and day are optional)
    GetInput {
        /// Year of the puzzle (e.g., 2023). If omitted, download for all years.
        #[arg(short, long, value_parser = Year::from_str)]
        year: Option<Year>,

        /// Day of the puzzle (1-25). If omitted, download all days with a solver for the given year(s).
        #[arg(short, long, value_parser = Day::from_str)]
        day: Option<Day>,

        /// Re-download inputs even if the file already exists.
        #[arg(short, long)]
        force: bool,
    },

    /// Submit an answer to adventofcode.com
    Submit {
        /// Year of the puzzle (e.g., 2023)
        #[arg(short, long, value_parser = Year::from_str)]
        year: Year,

        /// Day of the puzzle (1-25)
        #[arg(short, long, value_parser = Day::from_str)]
        day: Day,

        /// Part of the puzzle (1 or 2)
        #[arg(short, long, value_parser = clap::value_parser!(u8).range(1..=2))]
        part: u8,

        /// Answer to submit. If omitted, run the day's solver and submit its output.
        #[arg(short, long)]
        answer: Option<String>,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Year(u16);

impl Year {
    pub fn value(&self) -> u16 {
        self.0
    }
}

impl FromStr for Year {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let val: u16 = s
            .parse()
            .map_err(|_| anyhow!("'{}' is not a valid u16 value", s))?;
        if (2015..=2026).contains(&val) {
            return Ok(Year(val));
        }
        anyhow::bail!("Year out of range: {val}")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Day(u8);

impl FromStr for Day {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let raw: u8 = s
            .parse()
            .map_err(|_| anyhow!("'{}' is not a valid u8 value", s))?;
        if (1..=25).contains(&raw) {
            return Ok(Day(raw));
        }
        anyhow::bail!("Day out of range: {raw}")
    }
}

impl Day {
    pub fn value(&self) -> u8 {
        self.0
    }
}
