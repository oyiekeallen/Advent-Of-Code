use std::io::{self, BufReader};
use std::fs::File;
use peaceful_parlor::{solve_mainboard, solve_mainboard_ilp};

fn main() -> io::Result<()> {

    let file = File::open("input.txt")?;
    let mut buffer = BufReader::new(file);

    println!("Print time : {}", solve_mainboard(&mut buffer)?);
    println!("Part 2 Print time : {}", solve_mainboard_ilp(&mut buffer)?);

    Ok(())
}
