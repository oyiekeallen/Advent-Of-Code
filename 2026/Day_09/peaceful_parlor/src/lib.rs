use good_lp::{constraint, microlp, variable, variables, Expression, Solution, SolverModel, Variable};
use std::collections::VecDeque;
use std::collections::HashMap;
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};

// 4-bit direction masks: Up = 1, Down = 2, Left = 4, Right = 8
const UP: u8 = 1 << 0;
const DOWN: u8 = 1 << 1;
const LEFT: u8 = 1 << 2;
const RIGHT: u8 = 1 << 3;
const ALL_DIRS: u8 = UP | DOWN | LEFT | RIGHT;

fn tile_mask(tile: u8) -> Option<u8> {
    match tile {
        b'|' => Some(UP | DOWN),
        b'-' => Some(LEFT | RIGHT),
        b'F' => Some(DOWN | RIGHT),
        b'7' => Some(DOWN | LEFT),
        b'L' => Some(UP | RIGHT),
        b'J' => Some(UP | LEFT),
        _ => None,
    }
}

fn mask_to_tile(mask: u8) -> Option<u8> {
    match mask {
        m if m == UP | DOWN => Some(b'|'),
        m if m == LEFT | RIGHT => Some(b'-'),
        m if m == DOWN | RIGHT => Some(b'F'),
        m if m == DOWN | LEFT => Some(b'7'),
        m if m == UP | RIGHT => Some(b'L'),
        m if m == UP | LEFT => Some(b'J'),
        _ => None,
    }
}

fn base_cost(tile: u8) -> u64 {
    match tile {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

/// Canonical undirected edge between two grid cells
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Edge((usize, usize), (usize, usize));

impl Edge {
    fn new(a: (usize, usize), b: (usize, usize)) -> Self {
        if a < b { Self(a, b) } else { Self(b, a) }
    }
}

pub fn solve_mainboard<R: BufRead>(reader: &mut R) -> io::Result<u64> {
    let mut grid: Vec<Vec<u8>> = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            grid.push(trimmed.as_bytes().to_vec());
        }
    }

    if grid.is_empty() {
        return Ok(0);
    }

    let rows = grid.len();
    let cols = grid[0].len();

    const NEIGHBORS: [(isize, isize, u8, u8); 4] = [
        (-1, 0, UP, DOWN),
        (1, 0, DOWN, UP),
        (0, -1, LEFT, RIGHT),
        (0, 1, RIGHT, LEFT),
    ];

    let mut queue = VecDeque::new();
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == b'.' {
                queue.push_back((r, c));
            }
        }
    }

    while let Some((r, c)) = queue.pop_front() {
        if grid[r][c] != b'.' {
            continue;
        }

        let mut must_connect: u8 = 0;
        let mut cannot_connect: u8 = 0;

        for (dr, dc, dir, opp_dir) in NEIGHBORS {
            let nr = r as isize + dr;
            let nc = c as isize + dc;

            if nr < 0 || nr >= rows as isize || nc < 0 || nc >= cols as isize {
                cannot_connect |= dir;
                continue;
            }

            let neighbor = grid[nr as usize][nc as usize];
            if neighbor == b'#' {
                cannot_connect |= dir;
            } else if let Some(n_mask) = tile_mask(neighbor) {
                if (n_mask & opp_dir) != 0 {
                    must_connect |= dir;
                } else {
                    cannot_connect |= dir;
                }
            }
        }

        let deduced_mask = if must_connect.count_ones() == 2 {
            Some(must_connect)
        } else if cannot_connect.count_ones() == 2 {
            Some(ALL_DIRS & !cannot_connect)
        } else {
            None
        };

        if let Some(mask) = deduced_mask {
            if let Some(tile) = mask_to_tile(mask) {
                grid[r][c] = tile;

                for (dr, dc, _, _) in NEIGHBORS {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    if nr >= 0 && nr < rows as isize && nc >= 0 && nc < cols as isize {
                        let (nr, nc) = (nr as usize, nc as usize);
                        if grid[nr][nc] == b'.' {
                            queue.push_back((nr, nc));
                        }
                    }
                }
            }
        }
    }

    let mut total_microseconds: u64 = 0;
    for r in 0..rows {
        for c in 0..cols {
            let cost = base_cost(grid[r][c]);
            if cost > 0 {
                let factor = 1 + (r as u64) + 1000 * (c as u64);
                total_microseconds += cost * factor;
            }
        }
    }

    Ok(total_microseconds)
}

pub fn solve_mainboard_ilp<R: BufRead + Seek>(reader: &mut R) -> io::Result<u64> {
    reader.seek(SeekFrom::Start(0))?;
    let mut grid: Vec<Vec<u8>> = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let trimmed = line.trim();
        if !trimmed.is_empty() {
            grid.push(trimmed.as_bytes().to_vec());
        }
    }

    if grid.is_empty() {
        return Ok(0);
    }

    let rows = grid.len();
    let cols = grid[0].len();

    let mut vars = variables!();
    let mut edge_vars: HashMap<Edge, Variable> = HashMap::new();
    let mut cell_edges: HashMap<(usize, usize), Vec<(u8, Edge, Variable)>> = HashMap::new();

    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == b'#' {
                continue;
            }
            cell_edges.entry((r, c)).or_default();

            if c + 1 < cols && grid[r][c + 1] != b'#' {
                let edge = Edge::new((r, c), (r, c + 1));
                let var = vars.add(variable().binary());
                edge_vars.insert(edge, var);
                cell_edges.entry((r, c)).or_default().push((RIGHT, edge, var));
                cell_edges.entry((r, c + 1)).or_default().push((LEFT, edge, var));
            }

            if r + 1 < rows && grid[r + 1][c] != b'#' {
                let edge = Edge::new((r, c), (r + 1, c));
                let var = vars.add(variable().binary());
                edge_vars.insert(edge, var);
                cell_edges.entry((r, c)).or_default().push((DOWN, edge, var));
                cell_edges.entry((r + 1, c)).or_default().push((UP, edge, var));
            }
        }
    }

    let mut base_constraints = Vec::new();

    for (&(r, c), incident) in &cell_edges {
        let degree_sum: Expression = incident.iter().map(|&(_, _, v)| v).sum();
        base_constraints.push(constraint!(degree_sum == 2));

        if let Some(required_mask) = tile_mask(grid[r][c]) {
            let mut present_dirs = 0u8;
            for &(dir, _, var) in incident {
                present_dirs |= dir;
                if (required_mask & dir) != 0 {
                    base_constraints.push(constraint!(var == 1));
                } else {
                    base_constraints.push(constraint!(var == 0));
                }
            }
            assert_eq!(
                present_dirs & required_mask,
                required_mask,
                "Known tile at ({r}, {c}) connects into a wall or out of bounds"
            );
        }
    }

    let mut subtour_cuts: Vec<Vec<Variable>> = Vec::new();
    let total_cells = cell_edges.len();

    let final_active_edges: HashMap<Edge, bool> = loop {
        let mut model = vars.clone().maximise(0).using(microlp);

        for c in &base_constraints {
            model = model.with(c.clone());
        }
        for cut_vars in &subtour_cuts {
            let sum: Expression = cut_vars.iter().copied().sum();
            let rhs = (cut_vars.len() - 1) as f64;
            model = model.with(constraint!(sum <= rhs));
        }

        let solution = model.solve().expect("ILP model infeasible!");

        let mut adj: HashMap<(usize, usize), Vec<(usize, usize)>> = HashMap::new();
        for (&edge, &var) in &edge_vars {
            if solution.value(var) > 0.5 {
                adj.entry(edge.0).or_default().push(edge.1);
                adj.entry(edge.1).or_default().push(edge.0);
            }
        }

        let mut visited = std::collections::HashSet::new();
        let mut cycles: Vec<Vec<Edge>> = Vec::new();

        for &start in adj.keys() {
            if visited.contains(&start) {
                continue;
            }
            let mut cycle_edges = Vec::new();
            let mut curr = start;
            let mut prev = (usize::MAX, usize::MAX);

            loop {
                visited.insert(curr);
                let next = *adj[&curr]
                    .iter()
                    .find(|&&nxt| nxt != prev)
                    .expect("Node must have degree 2");
                cycle_edges.push(Edge::new(curr, next));
                prev = curr;
                curr = next;
                if curr == start {
                    break;
                }
            }
            cycles.push(cycle_edges);
        }

        if cycles.len() == 1 && cycles[0].len() == total_cells {
            let mut result = HashMap::new();
            for (&edge, &var) in &edge_vars {
                result.insert(edge, solution.value(var) > 0.5);
            }
            break result;
        }

        // Otherwise, forbid every sub-loop found in this iteration
        for cycle in cycles {
            let vars_in_cycle: Vec<Variable> = cycle.iter().map(|e| edge_vars[e]).collect();
            subtour_cuts.push(vars_in_cycle);
        }
    };

    // 4. Reconstruct final tile shapes and sum the print time
    let mut total_microseconds: u64 = 0;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] == b'#' {
                continue;
            }
            let mut mask = 0u8;
            for &(dir, edge, _) in &cell_edges[&(r, c)] {
                if final_active_edges[&edge] {
                    mask |= dir;
                }
            }
            let tile = mask_to_tile(mask);
            let factor = 1 + (r as u64) + 1000 * (c as u64);
            total_microseconds += base_cost(tile.expect("Unable to parse")) * factor;
        }
    }

    Ok(total_microseconds)
}