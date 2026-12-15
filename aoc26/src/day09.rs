use anyhow::Context;
use anyhow::anyhow;
use utils::grid::Direction;
use utils::grid::Grid;
use utils::solution::Solution;
use utils::solution::Solver;

inventory::submit! {
    Solver::new(2026, 9, solve_all)
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}

impl TryFrom<char> for Tile {
    type Error = anyhow::Error;

    fn try_from(c: char) -> anyhow::Result<Self> {
        Ok(match c {
            '#' => Tile::Obstruction,
            '.' => Tile::Damaged,
            '|' => Tile::Vertical,
            '-' => Tile::Horizontal,
            'F' => Tile::DownRight,
            '7' => Tile::DownLeft,
            'L' => Tile::UpRight,
            'J' => Tile::UpLeft,
            _ => return Err(anyhow!("invalid tile {c:?}")),
        })
    }
}

const SHAPES: [Tile; 6] = [
    Tile::Vertical,
    Tile::Horizontal,
    Tile::DownRight,
    Tile::DownLeft,
    Tile::UpRight,
    Tile::UpLeft,
];

#[derive(Copy, Clone, PartialEq, Eq)]
enum Link {
    Connected,
    Open,
    Blocked,
}

impl Tile {
    fn connects(self, direction: Direction) -> bool {
        matches!(
            (self, direction),
            (Tile::Vertical | Tile::UpRight | Tile::UpLeft, Direction::Up)
                | (
                    Tile::Vertical | Tile::DownRight | Tile::DownLeft,
                    Direction::Down
                )
                | (
                    Tile::Horizontal | Tile::DownLeft | Tile::UpLeft,
                    Direction::Left
                )
                | (
                    Tile::Horizontal | Tile::DownRight | Tile::UpRight,
                    Direction::Right
                )
        )
    }

    fn link_from(neighbor: Option<Tile>, direction: Direction) -> Link {
        match neighbor {
            Some(Tile::Damaged) => Link::Open,
            Some(tile) if tile.connects(direction.opposite()) => Link::Connected,
            _ => Link::Blocked,
        }
    }

    fn from_links([top, bottom, left, right]: [bool; 4]) -> Option<Tile> {
        match (top, bottom, left, right) {
            (true, true, false, false) => Some(Tile::Vertical),
            (false, false, true, true) => Some(Tile::Horizontal),
            (false, true, false, true) => Some(Tile::DownRight),
            (false, true, true, false) => Some(Tile::DownLeft),
            (true, false, false, true) => Some(Tile::UpRight),
            (true, false, true, false) => Some(Tile::UpLeft),
            _ => None,
        }
    }

    fn candidates(links: [Link; 4]) -> impl Iterator<Item = Tile> {
        SHAPES.into_iter().filter(move |shape| {
            Direction::cardinals()
                .into_iter()
                .zip(links)
                .all(|(direction, link)| match shape.connects(direction) {
                    true => link != Link::Blocked,
                    false => link != Link::Connected,
                })
        })
    }

    fn print_time(self) -> usize {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::DownRight => 5,
            Tile::DownLeft => 7,
            Tile::UpRight => 11,
            Tile::UpLeft => 13,
            Tile::Obstruction | Tile::Damaged => 0,
        }
    }
}

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let board = parse_input(input)?;
    let part_one = solve_part_one(&board)?.to_string();
    let part_two = solve_part_two(&board)?.to_string();
    Ok(Solution { part_one, part_two })
}

type Position = (usize, usize);

const CARDINALS: [Direction; 4] = [
    Direction::Up,
    Direction::Down,
    Direction::Left,
    Direction::Right,
];

fn solve_part_one(board: &Grid<Tile>) -> anyhow::Result<usize> {
    let mut board = board.clone();
    let all: Vec<_> = board.iter_flat_indices().collect();
    resolve(&mut board, all)?;
    Ok(print_time(&board))
}

fn print_time(board: &Grid<Tile>) -> usize {
    board
        .iter_flat_indices()
        .map(|(row, col)| board[(row, col)].print_time() * (1 + row + 1000 * col))
        .sum()
}

fn neighbor(board: &Grid<Tile>, position: Position, direction: Direction) -> Option<Tile> {
    board
        .get_neighbors(position, &[direction])
        .next()
        .map(|neighbor| board[neighbor])
}

fn links(board: &Grid<Tile>, position: Position) -> [Link; 4] {
    Direction::cardinals()
        .map(|direction| Tile::link_from(neighbor(board, position, direction), direction))
}

fn resolve(board: &mut Grid<Tile>, seeds: Vec<Position>) -> anyhow::Result<Vec<Position>> {
    let mut queue = seeds;
    let mut changed = Vec::new();
    while let Some(position) = queue.pop() {
        if board[position] != Tile::Damaged {
            continue;
        }
        let links = links(board, position);
        let resolved = Tile::from_links(links.map(|link| link != Link::Blocked))
            .or_else(|| Tile::from_links(links.map(|link| link == Link::Connected)));
        if let Some(tile) = resolved {
            board.set(position, tile)?;
            changed.push(position);
            queue.extend(board.get_neighbors(position, &CARDINALS));
        }
    }
    Ok(changed)
}

fn solve_part_two(board: &Grid<Tile>) -> anyhow::Result<usize> {
    let mut board = board.clone();
    let all: Vec<_> = board.iter_flat_indices().collect();
    resolve(&mut board, all.clone())?;
    let tiles = all
        .iter()
        .filter(|&&position| board[position] != Tile::Obstruction)
        .count();
    anyhow::ensure!(
        is_consistent(&board, &all) && !has_short_loop(&board, &all, tiles),
        "the deduced traces already contradict each other"
    );
    let damaged: Vec<_> = all
        .into_iter()
        .filter(|&position| board[position] == Tile::Damaged)
        .collect();
    let board = search(board, &damaged, tiles)?.context("no single loop fits the board")?;
    Ok(print_time(&board))
}

fn search(
    board: Grid<Tile>,
    damaged: &[Position],
    tiles: usize,
) -> anyhow::Result<Option<Grid<Tile>>> {
    let damaged: Vec<_> = damaged
        .iter()
        .copied()
        .filter(|&position| board[position] == Tile::Damaged)
        .collect();
    let mut guess = None;
    for &position in &damaged {
        let count = Tile::candidates(links(&board, position)).count();
        if guess.is_none_or(|(_, fewest)| count < fewest) {
            guess = Some((position, count));
            if count <= 1 {
                break;
            }
        }
    }
    let Some((position, _)) = guess else {
        return Ok(Some(board));
    };
    for tile in Tile::candidates(links(&board, position)) {
        let mut next = board.clone();
        next.set(position, tile)?;
        let seeds = next.get_neighbors(position, &CARDINALS).collect();
        let mut changed = resolve(&mut next, seeds)?;
        changed.push(position);
        let around: Vec<_> = changed
            .iter()
            .flat_map(|&changed| {
                std::iter::once(changed).chain(next.get_neighbors(changed, &CARDINALS))
            })
            .collect();
        if !is_consistent(&next, &around) || has_short_loop(&next, &changed, tiles) {
            continue;
        }
        if let Some(solved) = search(next, &damaged, tiles)? {
            return Ok(Some(solved));
        }
    }
    Ok(None)
}

fn is_consistent(board: &Grid<Tile>, positions: &[Position]) -> bool {
    positions.iter().all(|&position| match board[position] {
        Tile::Obstruction => true,
        Tile::Damaged => Tile::candidates(links(board, position)).next().is_some(),
        tile => Direction::cardinals()
            .into_iter()
            .filter(|&direction| tile.connects(direction))
            .all(|direction| {
                Tile::link_from(neighbor(board, position, direction), direction) != Link::Blocked
            }),
    })
}

fn has_short_loop(board: &Grid<Tile>, starts: &[Position], tiles: usize) -> bool {
    let cols = board.cols();
    let mut visited = vec![false; board.rows() * cols];
    for &start in starts {
        if matches!(board[start], Tile::Obstruction | Tile::Damaged)
            || visited[start.0 * cols + start.1]
        {
            continue;
        }
        let mut position = start;
        let mut came_from = None;
        for length in 1.. {
            visited[position.0 * cols + position.1] = true;
            let Some(direction) = Direction::cardinals().into_iter().find(|&direction| {
                board[position].connects(direction) && Some(direction) != came_from
            }) else {
                break;
            };
            let Some(next) = board.get_neighbors(position, &[direction]).next() else {
                break;
            };
            if next == start {
                if length < tiles {
                    return true;
                }
                break;
            }
            if board[next] == Tile::Damaged || visited[next.0 * cols + next.1] {
                break;
            }
            came_from = Some(direction.opposite());
            position = next;
        }
    }
    false
}

fn parse_input(input: &str) -> anyhow::Result<Grid<Tile>> {
    let rows = input
        .lines()
        .map(|line| line.chars().map(Tile::try_from).collect())
        .collect::<anyhow::Result<Vec<Vec<_>>>>()?;
    Ok(Grid::new(rows))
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
        let board = parse_input(&input).unwrap();
        let solution = solve_part_one(&board).unwrap();
        assert_eq!(solution, 1853455);
    }

    #[test]
    fn part_two() {
        let input = load_test_input!();
        let board = parse_input(&input).unwrap();
        let solution = solve_part_two(&board).unwrap();
        assert_eq!(solution, 2663193);
    }
}
