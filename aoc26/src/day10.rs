use anyhow::Context;
use anyhow::anyhow;
use hashbrown::HashMap;
use hashbrown::hash_map::Entry;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::collections::VecDeque;
use utils::grid::Direction;
use utils::grid::Grid;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 10, solve_all)
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(c: char) -> anyhow::Result<Self> {
        Ok(match c {
            '.' => Tile::Path,
            '#' => Tile::Crystal,
            '@' => Tile::Robot,
            'S' => Tile::Shelter,
            _ => return Err(anyhow!("invalid tile {c:?}")),
        })
    }
}

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Robots(Box<[u16]>);

impl Robots {
    fn find(region: &Grid<Tile>) -> Self {
        Self(
            region
                .iter_flat_indices()
                .enumerate()
                .filter(|&(_, position)| region[position] == Tile::Robot)
                .map(|(index, _)| index as u16)
                .collect(),
        )
    }

    fn tiles(&self) -> impl Iterator<Item = u16> {
        self.0.iter().copied()
    }

    fn broadcast(&self, destinations: &[u16]) -> Self {
        Self(
            self.tiles()
                .map(|robot| destinations[usize::from(robot)])
                .collect(),
        )
    }
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let regions = parse_input(input)?;
    let part_one = solve_part_one(&regions)?.to_string();
    let part_two = solve_part_two(&regions)?.to_string();
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(regions: &[Grid<Tile>]) -> anyhow::Result<usize> {
    regions
        .iter()
        .map(fewest_instructions)
        .product::<anyhow::Result<usize>>()
}

fn fewest_instructions(region: &Grid<Tile>) -> anyhow::Result<usize> {
    let shelter_distances = shelter_distances(region);
    Robots::find(region)
        .tiles()
        .map(|robot| {
            shelter_distances[usize::from(robot)]
                .with_context(|| format!("robot on tile {robot} cannot reach a shelter"))
        })
        .sum()
}

fn shelter_distances(region: &Grid<Tile>) -> Vec<Option<usize>> {
    let cols = region.cols();
    let mut distances = vec![None; region.rows() * cols];
    let mut queue: VecDeque<_> = region
        .iter_flat_indices()
        .filter(|&position| region[position] == Tile::Shelter)
        .collect();
    for &(row, col) in &queue {
        distances[row * cols + col] = Some(0);
    }
    while let Some(position) = queue.pop_front() {
        let next = distances[position.0 * cols + position.1].map(|distance| distance + 1);
        for (row, col) in region.get_neighbors(position, &Direction::CARDINALS) {
            if region[(row, col)] != Tile::Crystal && distances[row * cols + col].is_none() {
                distances[row * cols + col] = next;
                queue.push_back((row, col));
            }
        }
    }
    distances
}

fn solve_part_two(regions: &[Grid<Tile>]) -> anyhow::Result<usize> {
    regions
        .par_iter()
        .map(fewest_broadcast_instructions)
        .product::<anyhow::Result<usize>>()
}

fn fewest_broadcast_instructions(region: &Grid<Tile>) -> anyhow::Result<usize> {
    anyhow::ensure!(
        region.rows() * region.cols() <= usize::from(u16::MAX),
        "region is too large to index tiles with u16"
    );
    let moves = broadcast_moves(region);
    let shelter_distances = shelter_distances(region);
    let robots = Robots::find(region);
    let minimum_remaining = |robots: &Robots| {
        robots.tiles().try_fold(0, |farthest, robot| {
            Some(farthest.max(shelter_distances[usize::from(robot)]?))
        })
    };
    let estimate = minimum_remaining(&robots).context("a robot cannot reach any shelter")?;
    let mut best: HashMap<Robots, usize> = HashMap::from([(robots.clone(), 0)]);
    let mut queue = BinaryHeap::from([Reverse((estimate, Reverse(0), robots))]);
    while let Some(Reverse((estimate, Reverse(distance), robots))) = queue.pop() {
        if estimate == distance {
            return Ok(distance);
        }
        if best[&robots] < distance {
            continue;
        }
        for destinations in &moves {
            let moved = robots.broadcast(destinations);
            let Some(remaining) = minimum_remaining(&moved) else {
                continue;
            };
            let next = distance + 1;
            match best.entry(moved) {
                Entry::Occupied(entry) if *entry.get() <= next => {}
                entry => {
                    let moved = entry.key().clone();
                    entry.insert(next);
                    queue.push(Reverse((next + remaining, Reverse(next), moved)));
                }
            }
        }
    }
    Err(anyhow!(
        "robots cannot all reach a shelter at the same time"
    ))
}

fn broadcast_moves(region: &Grid<Tile>) -> [Vec<u16>; 4] {
    let cols = region.cols();
    Direction::CARDINALS.map(|direction| {
        region
            .iter_flat_indices()
            .map(|position| {
                let (row, col) = region
                    .get_neighbors(position, &[direction])
                    .next()
                    .filter(|&neighbor| region[neighbor] != Tile::Crystal)
                    .unwrap_or(position);
                (row * cols + col) as u16
            })
            .collect()
    })
}

fn parse_input(input: &str) -> anyhow::Result<Vec<Grid<Tile>>> {
    input
        .split("\n\n")
        .map(|region| {
            let rows = region
                .lines()
                .map(|line| line.chars().map(Tile::try_from).collect())
                .collect::<anyhow::Result<Vec<Vec<_>>>>()?;
            Ok(Grid::new(rows))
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
        let input = load_test_input!();
        let regions = parse_input(&input).unwrap();
        let solution = solve_part_one(&regions).unwrap();
        assert_eq!(solution, 48384);
    }

    #[test]
    fn part_two() {
        let input = load_test_input!();
        let regions = parse_input(&input).unwrap();
        let solution = solve_part_two(&regions[..1]).unwrap();
        assert_eq!(solution, 21);
    }
}
