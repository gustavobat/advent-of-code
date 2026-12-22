use anyhow::anyhow;
use itertools::Itertools;
use rayon::prelude::*;
use utils::grid::Grid;
use utils::grid::GridVector;
use utils::register_solver;
use utils::solution::Solution;

register_solver!(solve_all);

fn solve_all(input: &str) -> anyhow::Result<Solution> {
    let grid = parse_input(input)?;
    let part_one = solve_part_one(&grid);
    let part_two = solve_part_two(&grid);
    Ok(Solution::new(part_one, part_two))
}

fn solve_part_one(grid: &Grid<bool>) -> usize {
    let last_row = grid.rows().saturating_sub(1);
    let last_col = grid.cols().saturating_sub(1);
    let mut count = 0;
    for (i, j) in (0..last_row).cartesian_product(0..last_col) {
        if !grid[(i, j)] {
            continue;
        }
        let mut k = 1;
        while grid.contains((i + k, j + k)) {
            if grid[(i + k, j)] && grid[(i, j + k)] && grid[(i + k, j + k)] {
                count += 1;
            }
            k += 1;
        }
    }
    count
}

fn solve_part_two(grid: &Grid<bool>) -> usize {
    let corner = grid
        .iter_flat_indices()
        .filter(|&pos| grid[pos])
        .map(GridVector::from)
        .collect::<Vec<_>>();

    corner
        .par_iter()
        .map(|&a| {
            corner
                .iter()
                .filter(|&&b| {
                    let side = b - a;
                    let normal = GridVector(-side.y(), side.x());
                    side.x() > 0
                        && side.y() >= 0
                        && is_corner(grid, b + normal)
                        && is_corner(grid, a + normal)
                })
                .count()
        })
        .sum()
}

fn is_corner(grid: &Grid<bool>, pos: GridVector) -> bool {
    let Ok(index) = <(usize, usize)>::try_from(pos) else {
        return false;
    };
    let cell = grid.get(index);
    cell.copied().unwrap_or(false)
}

fn parse_input(input: &str) -> anyhow::Result<Grid<bool>> {
    let rows = input
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '#' => Ok(true),
                    '.' => Ok(false),
                    _ => Err(anyhow!("Invalid cell: {c:?}")),
                })
                .collect::<anyhow::Result<Vec<_>>>()
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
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
        let grid = parse_input(&input).unwrap();
        let solution = solve_part_one(&grid);
        assert_eq!(solution, 1);
    }

    #[test]
    fn part_two() {
        let input = load_test_input!();
        let grid = parse_input(&input).unwrap();
        let solution = solve_part_two(&grid);
        assert_eq!(solution, 5);
    }
}
