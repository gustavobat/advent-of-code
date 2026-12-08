use anyhow::Context;
use std::collections::VecDeque;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 6, solve_all)
}

type Point = (isize, isize);

const ANCHORS: [(usize, Point); 3] = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
const TARGET: usize = 2026;

struct CornerDistances {
    from_a: Vec<usize>,
    from_b: Vec<usize>,
    span: usize,
}

impl CornerDistances {
    fn new(manual: &[(usize, Vec<usize>)]) -> anyhow::Result<Self> {
        let adjacency = build_adjacency(manual);
        let mut corners = (0..adjacency.len()).filter(|&light| adjacency[light].len() == 2);
        let a = corners.next().context("no corner found")?;
        let from_a = distances_from(&adjacency, a);
        let b = corners
            .min_by_key(|&corner| from_a[corner])
            .context("only one corner found")?;
        let from_b = distances_from(&adjacency, b);
        Ok(Self {
            span: from_a[b],
            from_a,
            from_b,
        })
    }

    fn position(&self, light: usize) -> Option<Point> {
        let (&a, &b) = (self.from_a.get(light)?, self.from_b.get(light)?);
        // The light is not in the grid
        if a == usize::MAX {
            return None;
        }
        let (a, b, span) = (a as isize, b as isize, self.span as isize);
        Some(((a - b + span) / 2, (a + b - span) / 2))
    }
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let manual = parse_input(input)?;
    let corners = CornerDistances::new(&manual)?;
    let part_one = solve_part_one(&corners)?.to_string();
    let (x, y) = solve_part_two(&corners, &ANCHORS, TARGET)?;
    let part_two = format!("{x},{y}");
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(corners: &CornerDistances) -> anyhow::Result<usize> {
    corners
        .from_a
        .iter()
        .zip(&corners.from_b)
        .position(|(&a, &b)| a == corners.span && b == corners.span)
        .context("no light is exactly in the middle")
}

fn solve_part_two(
    corners: &CornerDistances,
    anchors: &[(usize, Point); 3],
    target: usize,
) -> anyhow::Result<Point> {
    let position = |id: usize| {
        corners
            .position(id)
            .with_context(|| format!("light {id} is not in the grid"))
    };
    let anchored = anchors
        .iter()
        .map(|&(id, world)| Ok((position(id)?, world)))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let target = position(target)?;

    const ORIENTATIONS: [fn(Point) -> Point; 8] = [
        |(x, y)| (x, y),
        |(x, y)| (y, -x),
        |(x, y)| (-x, -y),
        |(x, y)| (-y, x),
        |(x, y)| (-x, y),
        |(x, y)| (y, x),
        |(x, y)| (x, -y),
        |(x, y)| (-y, -x),
    ];

    let (first_local, first_world) = anchored[0];
    for orientation in ORIENTATIONS {
        let (x, y) = orientation(first_local);
        let offset = (first_world.0 - x, first_world.1 - y);
        let place = |point| {
            let (x, y) = orientation(point);
            (x + offset.0, y + offset.1)
        };
        if anchored.iter().all(|&(local, world)| place(local) == world) {
            return Ok(place(target));
        }
    }
    anyhow::bail!("no orientation matches the anchors")
}

fn build_adjacency(manual: &[(usize, Vec<usize>)]) -> Vec<Vec<usize>> {
    let max_id = manual
        .iter()
        .flat_map(|(light, connections)| connections.iter().chain([light]))
        .copied()
        .max()
        .unwrap_or_default();
    let mut adjacency = vec![Vec::new(); max_id + 1];
    for (light, connections) in manual {
        for &other in connections {
            adjacency[*light].push(other);
            adjacency[other].push(*light);
        }
    }
    adjacency
}

fn distances_from(adjacency: &[Vec<usize>], start: usize) -> Vec<usize> {
    let mut distances = vec![usize::MAX; adjacency.len()];
    distances[start] = 0;
    let mut queue = VecDeque::from([start]);
    while let Some(light) = queue.pop_front() {
        let distance = distances[light];
        for &next in &adjacency[light] {
            if distances[next] == usize::MAX {
                distances[next] = distance + 1;
                queue.push_back(next);
            }
        }
    }
    distances
}

fn parse_input(input: &str) -> anyhow::Result<Vec<(usize, Vec<usize>)>> {
    input.lines().map(parse_line).collect()
}

fn parse_line(line: &str) -> anyhow::Result<(usize, Vec<usize>)> {
    let (light, connections) = line
        .split_once('-')
        .with_context(|| format!("missing dash in line {line:?}"))?;
    let light = light
        .parse()
        .with_context(|| format!("invalid light id in line {line:?}"))?;
    let connections = connections
        .split(',')
        .map(|id| {
            id.parse()
                .with_context(|| format!("invalid connection {id:?} in line {line:?}"))
        })
        .collect::<anyhow::Result<_>>()?;
    Ok((light, connections))
}

#[cfg(test)]
mod tests {
    use super::CornerDistances;
    use super::parse_input;
    use super::solve_part_one;
    use super::solve_part_two;
    use utils::load_test_input;

    fn corners() -> CornerDistances {
        let input = load_test_input!();
        let manual = parse_input(&input).unwrap();
        CornerDistances::new(&manual).unwrap()
    }

    #[test]
    fn part_one() {
        let solution = solve_part_one(&corners()).unwrap();
        assert_eq!(solution, 6);
    }

    #[test]
    fn part_two() {
        let anchors = [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))];
        let solution = solve_part_two(&corners(), &anchors, 7).unwrap();
        assert_eq!(solution, (12, 22));
    }
}
