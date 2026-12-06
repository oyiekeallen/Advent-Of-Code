use std::fs::File;
use std::io::{self, BufReader};

use rhythmic_factory::{sum_distinct_reachable_numbers, sum_all_reachable_four_digit_numbers};

fn main() -> io::Result<()> 
{
    let file = File::open("input.txt")?;
    let mut buffer = BufReader::new(file);

    println!(
        "Part 1 - Sum of 3-press reachable distinct numbers: {}",
        sum_distinct_reachable_numbers(&mut buffer)
    );
    println!(
        "Part 2 - Sum of all reachable distinct numbers (<= 4 digits): {}",
        sum_all_reachable_four_digit_numbers(&mut buffer)
    );
    
    Ok(())
}