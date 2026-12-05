use std::io;
use std::io::{BufReader};
use std::fs::File;

use perilous_pier::{minimum_instructions_multiline, minimum_instructions_single_line};

fn main() -> io::Result<()>
{
    let file = File::open("input.txt")?;
    let mut reader = BufReader::new(file);
    
    println!(" Minimum instructions singleline {} vs multiline {}", minimum_instructions_single_line(&mut reader), minimum_instructions_multiline(&mut reader));

    Ok(())
}
