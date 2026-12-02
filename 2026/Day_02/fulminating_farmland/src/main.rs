use std::fs::File;
use std::io::{self, BufReader};

use fulminating_farmland::{distance_traveled, max_distance_traveled};


fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    
    let mut reader = BufReader::new(file);

    println!(" Distance traveled is {}", distance_traveled(&mut reader));

    println!(" Re ordered distance traveled is {}", max_distance_traveled(&mut reader));


    Ok(())
}
