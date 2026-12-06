use std::io::{self, BufReader};
use std::fs::File;

use obscure_airfield::{get_center_light, get_light_coordinates};

fn main() -> io::Result<()>
{
  let file = File::open("input.txt")?;
  let mut buffer = BufReader::new(file);

  println!(" Center light is {}", get_center_light(&mut buffer));

  let (x, y) = get_light_coordinates(
    &mut buffer,
    (47, 30), 
    (29, 59), 
    (56, 35),
    2026,   
  );

  println!("Light 2026 coordinates: {},{}", x, y);

  Ok(())
}