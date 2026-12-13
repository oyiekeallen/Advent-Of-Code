use pathfinding::prelude::{astar, bfs, kuhn_munkres_min, Matrix};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead};

type Point = (usize, usize);

pub fn part1<R: BufRead>(reader: &mut R) -> io::Result<u64> {
    solve_all_regions(reader, part1_region)
}

pub fn part2<R: BufRead>(reader: &mut R) -> io::Result<u64> {
    solve_all_regions(reader, part2_region)
}

fn solve_all_regions<R, F>(reader: &mut R, region_solver: F) -> io::Result<u64>
where
    R: BufRead,
    F: Fn(&[Vec<char>]) -> io::Result<u64>,
{
    let mut total_product: u64 = 1;
    let mut current_grid: Vec<Vec<char>> = Vec::new();

    for line_res in reader.lines() {
        let line = line_res?;
        let trimmed = line.trim();

        if trimmed.is_empty() {
            if !current_grid.is_empty() {
                let val = region_solver(&current_grid)?;
                total_product = total_product.checked_mul(val).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "Integer overflow")
                })?;
                current_grid.clear();
            }
        } else {
            current_grid.push(trimmed.chars().collect());
        }
    }

    if !current_grid.is_empty() {
        let val = region_solver(&current_grid)?;
        total_product = total_product
            .checked_mul(val)
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Integer overflow"))?;
    }

    Ok(total_product)
}

fn part1_region(grid: &[Vec<char>]) -> io::Result<u64> {
    let rows = grid.len();
    let cols = grid[0].len();

    let mut robots: Vec<Point> = Vec::new();
    let mut shelters: Vec<Point> = Vec::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            match ch {
                '@' => robots.push((r, c)),
                'S' => shelters.push((r, c)),
                _ => {}
            }
        }
    }

    if robots.is_empty() {
        return Ok(1);
    }
    if shelters.len() < robots.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Fewer shelters than robots",
        ));
    }

    let inf = i64::MAX / 4;

    let weights = Matrix::from_fn(robots.len(), shelters.len(), |(r_idx, s_idx)| {
        let start = robots[r_idx];
        let goal = shelters[s_idx];

        let path = bfs(
            &start,

            |&(r, c)| {
                let mut neighbors = Vec::with_capacity(4);
                for (dr, dc) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                    let nr = r.wrapping_add_signed(dr);
                    let nc = c.wrapping_add_signed(dc);
                    if nr < rows && nc < cols && grid[nr][nc] != '#' && grid[nr][nc] != '@' {
                        neighbors.push((nr, nc));
                    }
                }
                neighbors
            },

            |&pos| pos == goal,
        );

        match path {
            Some(p) => (p.len() - 1) as i64,
            None => inf,
        }
    });

    let (min_cost, _) = kuhn_munkres_min(&weights);

    if min_cost >= inf {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "No valid 1-to-1 assignment exists",
        ));
    }

    Ok(min_cost as u64)
}

fn part2_region(grid: &[Vec<char>]) -> io::Result<u64> {
    let rows = grid.len();
    let cols = grid[0].len();

    let mut initial_robots: Vec<Point> = Vec::new();
    let mut shelters: HashSet<Point> = HashSet::new();

    for (r, row) in grid.iter().enumerate() {
        for (c, &ch) in row.iter().enumerate() {
            match ch {
                '@' => initial_robots.push((r, c)),
                'S' => {
                    shelters.insert((r, c));
                }
                _ => {}
            }
        }
    }

    if initial_robots.is_empty() {
        return Ok(1);
    }

    let mut min_dist_to_shelter: HashMap<Point, u64> = HashMap::new();
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != '#' {
                if let Some(p) = bfs(
                    &(r, c),

                    |&(cr, cc)| {
                        let mut n = Vec::with_capacity(4);
                        for (dr, dc) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                            let nr = cr.wrapping_add_signed(dr);
                            let nc = cc.wrapping_add_signed(dc);
                            if nr < rows && nc < cols && grid[nr][nc] != '#' {
                                n.push((nr, nc));
                            }
                        }
                        n
                    },

                    |pos| shelters.contains(pos),
                ) {
                    min_dist_to_shelter.insert((r, c), (p.len() - 1) as u64);
                }
            }
        }
    }

    initial_robots.sort_unstable();

    let directions: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

    let result = astar(
        &initial_robots,

        |state| {
            let mut next_states = Vec::with_capacity(4);

            for &(dr, dc) in &directions {
                let mut next_robots = state.clone();

                next_robots.sort_by(|a, b| match (dr, dc) {
                    (-1, 0) => a.0.cmp(&b.0),
                    (1, 0) => b.0.cmp(&a.0),
                    (0, -1) => a.1.cmp(&b.1),
                    (0, 1) => b.1.cmp(&a.1),
                    _ => unreachable!(),
                });

                let mut occupied: HashSet<Point> = next_robots.iter().copied().collect();

                for robot in &mut next_robots {
                    let nr = robot.0.wrapping_add_signed(dr);
                    let nc = robot.1.wrapping_add_signed(dc);

                    if nr < rows && nc < cols && grid[nr][nc] != '#' && !occupied.contains(&(nr, nc))
                    {
                        occupied.remove(robot);
                        *robot = (nr, nc);
                        occupied.insert(*robot);
                    }
                }

                next_robots.sort_unstable();
                next_states.push((next_robots, 1u64));
            }

            next_states
        },

        |state| {
            state
                .iter()
                .map(|pos| *min_dist_to_shelter.get(pos).unwrap_or(&0))
                .max()
                .unwrap_or(0)
        },

        |state| state.iter().all(|pos| shelters.contains(pos)),
    );

    match result {
        Some((_path, cost)) => Ok(cost),
        None => Err(io::Error::new(
            io::ErrorKind::NotFound,
            "No broadcast instruction sequence can shelter all robots",
        )),
    }
}
