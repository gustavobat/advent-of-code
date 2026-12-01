use std::fs;
use std::path::Path;

const CARGO_TOML_TEMPLATE: &str = r#"[package]
name = "{{CRATE}}"
version.workspace = true
authors.workspace = true
edition.workspace = true
rust-version.workspace = true

[lib]
name = "{{CRATE}}"
path = "src/lib.rs"

[dependencies]
anyhow = { workspace = true }
hashbrown = { workspace = true }
inventory = { workspace = true }
itertools = { workspace = true }
rayon = { workspace = true }
utils = { workspace = true }
"#;

const LIB_RS_TEMPLATE: &str = "mod day01;\n";

const DAY01_TEMPLATE: &str = r#"use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new({{YEAR}}, 1, solve_all)
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let parsed = parse_input(input)?;
    let part_one = solve_part_one(&parsed).to_string();
    let part_two = solve_part_two(&parsed).to_string();
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(_lines: &[String]) -> usize {
    // TODO: solve part one
    0
}

fn solve_part_two(_lines: &[String]) -> usize {
    // TODO: solve part two
    0
}

fn parse_input(input: &str) -> anyhow::Result<Vec<String>> {
    Ok(input.lines().map(str::to_owned).collect())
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
        let lines = parse_input(&input).unwrap();
        let solution = solve_part_one(&lines);
        // TODO: replace with the expected answer from the puzzle example
        assert_eq!(solution, 0);
    }

    #[test]
    fn part_two() {
        let input = load_test_input!();
        let lines = parse_input(&input).unwrap();
        let solution = solve_part_two(&lines);
        // TODO: replace with the expected answer from the puzzle example
        assert_eq!(solution, 0);
    }
}
"#;

fn insert_line(
    content: &str,
    prefix: &str,
    fallback_before: &str,
    new_line: &str,
) -> anyhow::Result<String> {
    let mut lines: Vec<&str> = content.lines().collect();
    let idx = match lines
        .iter()
        .rposition(|l| l.trim_start().starts_with(prefix))
    {
        Some(i) => i + 1,
        None => lines
            .iter()
            .position(|l| l.trim_start().starts_with(fallback_before))
            .ok_or_else(|| anyhow::anyhow!("Could not find where to insert `{new_line}`"))?,
    };
    lines.insert(idx, new_line);
    let mut out = lines.join("\n");
    if content.ends_with('\n') {
        out.push('\n');
    }
    Ok(out)
}

fn update_file(
    path: &str,
    already_there: &str,
    prefix: &str,
    fallback_before: &str,
    new_line: &str,
) -> anyhow::Result<()> {
    let content = fs::read_to_string(path)?;
    if content.contains(already_there) {
        println!("{path}: already references it, skipping.");
        return Ok(());
    }
    fs::write(
        path,
        insert_line(&content, prefix, fallback_before, new_line)?,
    )?;
    println!("{path}: updated.");
    Ok(())
}

pub fn bootstrap_year(year: u16) -> anyhow::Result<()> {
    if year < 2015 {
        anyhow::bail!("Advent of Code started in 2015; got {year}.");
    }
    let crate_name = format!("aoc{:02}", year % 100);
    let crate_dir = Path::new(".").join(&crate_name);
    if crate_dir.exists() {
        anyhow::bail!("`{}` already exists.", crate_dir.display());
    }

    let render = |t: &str| {
        t.replace("{{CRATE}}", &crate_name)
            .replace("{{YEAR}}", &year.to_string())
    };

    println!("Creating crate `{crate_name}`...");
    fs::create_dir_all(crate_dir.join("src"))?;
    fs::create_dir_all(crate_dir.join("resources/tests"))?;
    fs::create_dir_all(crate_dir.join("resources/input"))?;
    fs::write(crate_dir.join("Cargo.toml"), render(CARGO_TOML_TEMPLATE))?;
    fs::write(crate_dir.join("src/lib.rs"), LIB_RS_TEMPLATE)?;
    fs::write(crate_dir.join("src/day01.rs"), render(DAY01_TEMPLATE))?;
    fs::write(crate_dir.join("resources/.gitignore"), "input/\n")?;
    fs::write(crate_dir.join("resources/tests/01.txt"), "")?;

    update_file(
        "./Cargo.toml",
        &format!("\"{crate_name}\""),
        "\"aoc",
        "\"cli\"",
        &format!("    \"{crate_name}\","),
    )?;
    update_file(
        "./Cargo.toml",
        &format!("{crate_name} = {{ path"),
        "aoc",
        "clap",
        &format!("{crate_name} = {{ path = \"{crate_name}\" }}"),
    )?;
    update_file(
        "./cli/Cargo.toml",
        &format!("{crate_name} = {{ workspace"),
        "aoc",
        "clap",
        &format!("{crate_name} = {{ workspace = true }}"),
    )?;
    update_file(
        "./cli/src/main.rs",
        &format!("use {crate_name} as _;"),
        "use aoc",
        "use clap",
        &format!("use {crate_name} as _;"),
    )?;

    println!();
    println!("Done! Next steps:");
    println!("- Paste the day 1 example into {crate_name}/resources/tests/01.txt");
    println!("- Download the input: just get-input -y {year} -d 1");
    println!("- Make sure {year} is accepted by `Year::from_str` in cli/src/parser.rs");
    Ok(())
}
