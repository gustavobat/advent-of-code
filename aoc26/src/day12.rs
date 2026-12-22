use anyhow::Context;
use anyhow::anyhow;
use hashbrown::HashMap;
use rayon::prelude::*;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::hash::Hash;
use utils::grid::Direction;
use utils::grid::Grid;
use utils::grid::GridVector;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 12, solve_all)
}

const ENTRY_ROOM: char = 'T';
const EXPANSIONS: usize = 8;

type Coord = (usize, usize);
type Table = HashMap<(Coord, Coord), usize>;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Tile {
    Wall,
    Floor,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(c: char) -> anyhow::Result<Self> {
        Ok(match c {
            '#' => Tile::Wall,
            '.' => Tile::Floor,
            _ => return Err(anyhow!("invalid tile {c:?}")),
        })
    }
}

struct Block<'a> {
    template: &'a Grid<char>,
    tables: &'a HashMap<char, Table>,
    size: usize,
}

impl Block<'_> {
    fn side(&self) -> usize {
        self.template.rows() * self.size
    }

    fn locate(&self, (row, col): Coord) -> (&Table, Coord) {
        let room = self.template[(row / self.size, col / self.size)];
        (&self.tables[&room], (row % self.size, col % self.size))
    }

    fn same_sub_block(&self, a: Coord, b: Coord) -> bool {
        (a.0 / self.size, a.1 / self.size) == (b.0 / self.size, b.1 / self.size)
    }

    fn is_opening(&self, pos: Coord) -> bool {
        let (table, local) = self.locate(pos);
        table.keys().any(|&(start, _)| start == local)
    }

    fn outer_openings(&self) -> Vec<Coord> {
        let last = self.side() - 1;
        let mut openings: Vec<_> = self
            .template
            .iter_flat_indices()
            .flat_map(|(row, col)| {
                let origin = (row * self.size, col * self.size);
                self.tables[&self.template[(row, col)]]
                    .keys()
                    .map(move |&((r, c), _)| (origin.0 + r, origin.1 + c))
            })
            .filter(|&(row, col)| row == 0 || col == 0 || row == last || col == last)
            .collect();
        openings.sort_unstable();
        openings.dedup();
        openings
    }

    fn neighbors(&self, pos: Coord) -> impl Iterator<Item = Coord> {
        let (table, local) = self.locate(pos);
        let origin = (pos.0 - local.0, pos.1 - local.1);
        let inside = table
            .keys()
            .filter(move |&&(start, _)| start == local)
            .map(move |&(_, (r, c))| (origin.0 + r, origin.1 + c));
        let across = Direction::CARDINALS.iter().filter_map(move |direction| {
            let GridVector(dr, dc) = direction.as_grid_vector();
            let next = (
                pos.0.checked_add_signed(dr as isize)?,
                pos.1.checked_add_signed(dc as isize)?,
            );
            (next.0 < self.side()
                && next.1 < self.side()
                && !self.same_sub_block(pos, next)
                && self.is_opening(next))
            .then_some(next)
        });
        inside.chain(across)
    }

    fn weight(&self, (from, to): (Coord, Coord)) -> usize {
        if !self.same_sub_block(from, to) {
            return 1;
        }
        let (table, local_from) = self.locate(from);
        let (_, local_to) = self.locate(to);
        table[&(local_from, local_to)]
    }

    fn distances(&self) -> Table {
        let openings = self.outer_openings();
        openings
            .iter()
            .flat_map(|&start| {
                let distances =
                    dijkstra(start, |pos| self.neighbors(pos), |edge| self.weight(edge));
                openings
                    .iter()
                    .filter(move |&&end| end != start)
                    .filter_map(move |end| {
                        distances
                            .get(end)
                            .map(|&distance| ((start, *end), distance))
                    })
            })
            .collect()
    }
}

#[derive(Clone, Debug)]
struct Room {
    template: Grid<char>,
    layout: Grid<Tile>,
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let rooms = parse_input(input)?;
    let part_one = solve_part_one(&rooms).to_string();
    let part_two = solve_part_two(&rooms).to_string();
    Ok(Solution { part_one, part_two })
}

fn solve_part_one(rooms: &HashMap<char, Room>) -> usize {
    let mut tables: HashMap<char, Table> = rooms
        .iter()
        .map(|(&name, room)| (name, boundary_distances(&room.layout)))
        .collect();
    let mut size = rooms[&ENTRY_ROOM].layout.rows();
    for _ in 0..=EXPANSIONS {
        tables = rooms
            .iter()
            .collect::<Vec<_>>()
            .into_par_iter()
            .map(|(&name, room)| {
                let block = Block {
                    template: &room.template,
                    tables: &tables,
                    size,
                };
                (name, block.distances())
            })
            .collect::<Vec<_>>()
            .into_iter()
            .collect();
        size *= rooms[&ENTRY_ROOM].template.rows();
    }
    tables[&ENTRY_ROOM]
        .iter()
        .filter(|&(&(start, end), _)| start.1 == 0 && end.1 == size - 1)
        .map(|(_, &distance)| distance)
        .min()
        .unwrap_or_default()
}

fn solve_part_two(_rooms: &HashMap<char, Room>) -> usize {
    0
}

fn boundary_distances(layout: &Grid<Tile>) -> Table {
    let floor_neighbors = |pos| {
        layout
            .get_neighbors(pos, &Direction::CARDINALS)
            .filter(|&next| layout[next] == Tile::Floor)
    };
    let boundary: Vec<_> = boundary_floor(layout).collect();
    boundary
        .iter()
        .flat_map(|&start| {
            let distances = dijkstra(start, floor_neighbors, |_| 1);
            boundary
                .iter()
                .filter(move |&&end| end != start)
                .filter_map(move |end| {
                    distances
                        .get(end)
                        .map(|&distance| ((start, *end), distance))
                })
        })
        .collect()
}

fn boundary_floor(layout: &Grid<Tile>) -> impl Iterator<Item = Coord> {
    let (last_row, last_col) = (layout.rows() - 1, layout.cols() - 1);
    layout.iter_flat_indices().filter(move |&(row, col)| {
        (row == 0 || row == last_row || col == 0 || col == last_col)
            && layout[(row, col)] == Tile::Floor
    })
}

fn dijkstra<N, I>(
    start: N,
    neighbors: impl Fn(N) -> I,
    weight: impl Fn((N, N)) -> usize,
) -> HashMap<N, usize>
where
    N: Copy + Eq + Hash + Ord,
    I: IntoIterator<Item = N>,
{
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((distance, node))) = queue.pop() {
        if distances[&node] < distance {
            continue;
        }
        for next in neighbors(node) {
            let candidate = distance + weight((node, next));
            if distances.get(&next).is_none_or(|&known| candidate < known) {
                distances.insert(next, candidate);
                queue.push(Reverse((candidate, next)));
            }
        }
    }
    distances
}

fn parse_input(input: &str) -> anyhow::Result<HashMap<char, Room>> {
    input
        .split("\n\n")
        .map(str::trim)
        .filter(|block| !block.is_empty())
        .collect::<Vec<_>>()
        .chunks(3)
        .map(|chunk| {
            let &[header, template, layout] = chunk else {
                return Err(anyhow!("incomplete room {chunk:?}"));
            };
            let room = Room {
                template: parse_grid(template, Ok)?,
                layout: parse_grid(layout, Tile::try_from)?,
            };
            Ok((parse_name(header)?, room))
        })
        .collect()
}

fn parse_name(header: &str) -> anyhow::Result<char> {
    let name = header
        .strip_prefix("Room \"")
        .and_then(|rest| rest.strip_suffix("\":"))
        .with_context(|| format!("invalid room header {header:?}"))?;
    let mut chars = name.chars();
    match (chars.next(), chars.next()) {
        (Some(name), None) => Ok(name),
        _ => Err(anyhow!("invalid room name {name:?}")),
    }
}

fn parse_grid<T>(
    block: &str,
    parse: impl Fn(char) -> anyhow::Result<T>,
) -> anyhow::Result<Grid<T>> {
    let rows = block
        .lines()
        .map(|line| line.chars().map(&parse).collect())
        .collect::<anyhow::Result<Vec<Vec<_>>>>()?;
    Ok(Grid::new(rows))
}

#[cfg(test)]
mod tests {
    use super::parse_input;
    use super::solve_part_one;
    use utils::load_test_input;

    #[test]
    fn part_one() {
        let input = load_test_input!();
        let rooms = parse_input(&input).unwrap();
        let solution = solve_part_one(&rooms);
        assert_eq!(solution, 19472200);
    }
}
