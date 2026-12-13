use std::io;
use std::io::{BufReader};
use std::fs::File;

use foggy_forest::{count_squares, count_diagonal_squares};

fn main() -> io::Result<()>
{
    let file = File::open("input.txt")?;
    let mut reader = BufReader::new(file);

    println!("Total squares are {} whilst diagonal are {} and grid are {}", 
        count_squares(&mut reader), 
        count_diagonal_squares(&mut reader), 
        count_squares(&mut reader) - count_diagonal_squares(&mut reader));

    Ok(())
}