use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::fs::File;
use icy_expanse::{part1, part2};

fn main() -> io::Result<()> {

    let file = File::open("input.txt")?;
    let mut buffer = BufReader::new(file);

    println!("Shortest distance: {}", part1(&mut buffer)?);

    buffer.seek(SeekFrom::Start(0))?;
    println!("Shortest broadcast distance: {}", part2(&mut buffer)?);
    Ok(())
}