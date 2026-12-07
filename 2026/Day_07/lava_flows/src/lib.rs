use good_lp::{constraint, microlp, variables, Expression, Solution, SolverModel, Variable};
use scan_fmt::scan_fmt;
use std::collections::HashMap;
use std::io::{BufRead, Seek, SeekFrom};

#[derive(Clone, Debug)]
pub enum Equation {
    At(String, i32, i32),
    From(String, i32, i32, String),
    Between(String, String, String),
}

pub fn parse_coordinates<T: BufRead + Seek>(input: &mut T) -> Vec<Equation> {
    input.seek(SeekFrom::Start(0)).unwrap();

    input
        .lines()
        .map_while(Result::ok)
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let line = line.trim();
            if let Ok((lhs, x, y)) = scan_fmt!(line, "{} is at {},{}", String, i32, i32) {
                Equation::At(lhs, x, y)
            } else if let Ok((lhs, dx, dy, rhs)) =
                scan_fmt!(line, "{} is {},{} from {}", String, i32, i32, String)
            {
                Equation::From(lhs, dx, dy, rhs)
            } else if let Ok((lhs, a, b)) =
                scan_fmt!(line, "{} is between {} and {}", String, String, String)
            {
                Equation::Between(lhs, a, b)
            } else {
                panic!("Unrecognized line: {}", line);
            }
        })
        .collect()
}

pub fn get_coordinates(coordinate: &str, equations: &[Equation]) -> (i32, i32) {
    let mut vars = variables!();
    let mut xy: HashMap<String, (Variable, Variable)> = HashMap::new();
    let mut constraints = Vec::new();

    {
        let mut get_xy = |name: &str| {
            *xy.entry(name.to_string())
                .or_insert_with(|| (vars.add_variable(), vars.add_variable()))
        };

        for eq in equations {
            match eq {
                Equation::At(lhs, x, y) => {
                    let (lx, ly) = get_xy(lhs);
                    constraints.push(constraint!(lx == *x as f64));
                    constraints.push(constraint!(ly == *y as f64));
                }
                Equation::From(lhs, dx, dy, rhs) => {
                    let (lx, ly) = get_xy(lhs);
                    let (rx, ry) = get_xy(rhs);
                    constraints.push(constraint!(lx - rx == *dx as f64));
                    constraints.push(constraint!(ly - ry == *dy as f64));
                }
                Equation::Between(lhs, a, b) => {
                    let (lx, ly) = get_xy(lhs);
                    let (ax, ay) = get_xy(a);
                    let (bx, by) = get_xy(b);
                    constraints.push(constraint!(2.0 * lx - ax - bx == 0.0));
                    constraints.push(constraint!(2.0 * ly - ay - by == 0.0));
                }
            }
        }
    } // `get_xy` drops here, releasing the borrow on `vars`

    let mut problem = vars.minimise(Expression::from(0)).using(microlp);
    for c in constraints {
        problem = problem.with(c);
    }

    let sol = problem.solve().expect("No valid coordinate solution");
    let &(ux, uy) = xy.get(coordinate).unwrap_or_else(|| panic!("Missing '{}'", coordinate));

    (sol.value(ux).round() as i32, sol.value(uy).round() as i32)
}
