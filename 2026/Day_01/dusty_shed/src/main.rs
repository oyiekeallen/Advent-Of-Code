use std::fs::File;
use std::io::{self, BufReader};

use dusty_shed::{ids_count, most_common_ids, least_common_ids};


fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    
    let mut reader = BufReader::new(file);

    let ids = ids_count(&mut reader);

    let Ok((a, b, c)) = most_common_ids(&ids) else { todo!() };

    let Ok((x, y, z)) = least_common_ids(&ids) else { todo!() };

    println!("Top ids: {} , {} , {} whose product is {}", a, b, c, a*b*c);
    println!("Bottom ids: {} , {} , {} whose product is {}", x, y, z, x*y*z);

    Ok(())
}
