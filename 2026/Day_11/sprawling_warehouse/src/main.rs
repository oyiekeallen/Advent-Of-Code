use std::io::{self, BufReader};
use std::fs::File;

use sprawling_warehouse::{get_location};

fn main() -> io::Result<()>
{
    let file = File::open("input.txt")?;
    let mut buffer = BufReader::new(file);

    println!("Location ID {}", get_location(&mut buffer, 2026));
    Ok(())
}