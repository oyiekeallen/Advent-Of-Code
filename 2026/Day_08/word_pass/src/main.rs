use std::io::{self, BufReader};
use std::fs::File;
use word_pass::{generate_password};

fn main() -> io::Result<()> {

    let file = File::open("input.txt")?;
    let mut buffer = BufReader::new(file);

    println!(" Password : {}", generate_password(&mut buffer, 1405, 16));
    println!("Correct Password : {}", generate_password(&mut buffer, 100000000000000 + 1405, 16));

    Ok(())
}
