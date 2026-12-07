
use std::io;
use std::io::{BufReader};
use std::fs::File;

use lava_flows::{parse_coordinates, get_coordinates};

fn main() -> io::Result<()> 
{
    let file = File::open("input.txt")?;
    let mut buffer = BufReader::new(file);

    let mut coordinates = parse_coordinates(&mut buffer);

    println!("Shovel coordinates {:#?}", get_coordinates("SHOVEL", &mut coordinates));
    println!("Quantum uncertainty coordinates {:#?}", get_coordinates("X", &mut coordinates));
    
    Ok(())
}
