use crate::collect_solvers;
use crate::expected_input_path_for_solver;
use crate::parser::Day;
use crate::parser::Year;
use anyhow::Context;
use anyhow::anyhow;
use colored::Colorize;
use std::io::Write;

const RIGHT_ANSWER: &str = "That's the right answer";

pub fn submit_answer(
    year: Year,
    day: Day,
    part: u8,
    answer: Option<String>,
    session_token: &str,
) -> anyhow::Result<()> {
    let answer = match answer {
        Some(answer) => answer,
        None => solve(year, day, part)?,
    };
    let (year, day) = (year.value(), day.value());

    let prompt = format!("Submit {answer} for year {year}, day {day}, part {part}?");
    if !confirm(&prompt)? {
        println!("Not submitted.");
        return Ok(());
    }

    let url = format!("https://adventofcode.com/{year}/day/{day}/answer");
    let level = part.to_string();
    let response = reqwest::blocking::Client::new()
        .post(&url)
        .header("cookie", format!("session={session_token}"))
        .form(&[("level", level.as_str()), ("answer", answer.as_str())])
        .send()?;
    if response.status() != reqwest::StatusCode::OK {
        anyhow::bail!(
            "Failed to submit the answer (HTTP {}). Make sure your token is correct and up-to-date.",
            response.status()
        );
    }

    let html = response.text()?;
    let message =
        verdict_text(&html).ok_or_else(|| anyhow!("Unexpected response from adventofcode.com"))?;
    if message.contains(RIGHT_ANSWER) {
        println!("{}", message.green());
        Ok(())
    } else {
        Err(anyhow!(message))
    }
}

fn solve(year: Year, day: Day, part: u8) -> anyhow::Result<String> {
    let solver = collect_solvers(Some(year), Some(day))
        .into_iter()
        .next()
        .ok_or_else(|| {
            anyhow!(
                "No solver found for year {}, day {}.",
                year.value(),
                day.value()
            )
        })?;
    let input_path = expected_input_path_for_solver(solver);
    let input = std::fs::read_to_string(&input_path)
        .with_context(|| format!("Could not read {}", input_path.display()))?;

    let solution = (solver.solver)(&input)?;
    solution.part(part).map(str::to_owned).ok_or_else(|| {
        anyhow!(
            "Year {}, day {} has no part {part}.",
            year.value(),
            day.value()
        )
    })
}

fn confirm(prompt: &str) -> anyhow::Result<bool> {
    print!("{prompt} [y/N] ");
    std::io::stdout().flush()?;
    let mut reply = String::new();
    std::io::stdin().read_line(&mut reply)?;
    Ok(matches!(reply.trim(), "y" | "Y" | "yes"))
}

fn verdict_text(html: &str) -> Option<String> {
    let article = html.find("<article>")?;
    let start = article + html[article..].find("<p>")? + "<p>".len();
    let end = start + html[start..].find("</p>")?;

    let mut text = String::new();
    let mut in_tag = false;
    for c in html[start..end].chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => text.push(c),
            _ => {}
        }
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let without_link = match text.rfind(" [") {
        Some(link) if text.ends_with(']') => &text[..link],
        _ => &text,
    };
    Some(without_link.to_owned())
}

#[cfg(test)]
mod tests {
    use super::verdict_text;

    #[test]
    fn extracts_verdict_text() {
        let html = "<html><main>\n<article><p>That's the <em>right answer</em>!  You are one gold star closer.</p><p>You have completed Day 4!</p></article>\n</main></html>";
        assert_eq!(
            verdict_text(html).unwrap(),
            "That's the right answer! You are one gold star closer."
        );
    }

    #[test]
    fn drops_trailing_link() {
        let html = "<article><p>That's not the right answer; your answer is too high.  Please wait one minute before trying again. <a href=\"/2026/day/4\">[Return to Day 4]</a></p></article>";
        assert_eq!(
            verdict_text(html).unwrap(),
            "That's not the right answer; your answer is too high. Please wait one minute before trying again."
        );
    }

    #[test]
    fn missing_verdict() {
        assert_eq!(verdict_text("<html></html>"), None);
    }
}
