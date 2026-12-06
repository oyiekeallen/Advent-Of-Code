use std::collections::{HashSet, VecDeque};
use std::io::{BufRead, Seek, SeekFrom};

pub fn sum_all_reachable_four_digit_numbers<R: BufRead + Seek>(input: &mut R) -> i64 {
    input.seek(SeekFrom::Start(0)).unwrap();

    let mut result: HashSet<i64> = HashSet::new();

    for line in input.lines() {
        let line = line.unwrap();
        let instructions: Vec<&str> = line.split_whitespace().collect();

        if instructions.is_empty() {
            continue;
        }

        let mut visited: HashSet<i64> = HashSet::new();
        let mut queue: VecDeque<i64> = VecDeque::new();

        visited.insert(0);
        queue.push_back(0);

        while let Some(current) = queue.pop_front() {
            for &instruction in &instructions {
                let next = perform_instructions(instruction, current);

                if (0..=9999).contains(&next) && visited.insert(next) {
                    queue.push_back(next);
                }
            }
        }

        result.extend(visited);
    }

    result.iter().sum()
}

pub fn sum_distinct_reachable_numbers<R: BufRead + Seek>(input: &mut R) -> i64 {
    input.seek(SeekFrom::Start(0)).unwrap();

    let mut result: HashSet<i64> = HashSet::new();

    for line in input.lines() {
        let line = line.unwrap();
        let instructions: Vec<&str> = line.split_whitespace().collect();

        if instructions.is_empty() {
            continue;
        }

        for &x_instruction in &instructions {
            for &y_instruction in &instructions {
                for &z_instruction in &instructions {
                    result.insert(perform_instructions(
                        z_instruction,
                        perform_instructions(
                            y_instruction,
                            perform_instructions(x_instruction, 0),
                        ),
                    ));
                }
            }
        }
    }

    result.iter().sum()
}

pub fn perform_instructions(instruction: &str, input: i64) -> i64 {
    if instruction.contains('*') {
        let val = instruction
            .get(2..3)
            .and_then(|x| x.parse::<i64>().ok())
            .expect("Oopsie");
        input * val
    } else if instruction.contains('/') {
        let val = instruction
            .get(2..3)
            .and_then(|x| x.parse::<i64>().ok())
            .expect("Oopsie");
        input / val
    } else if instruction.contains("oct") {
        to_octal_i64(input)
    } else if instruction.contains("bksp") {
        input / 10
    } else if instruction.contains("->") {
        let search = instruction.get(1..2).expect("Oopsie");
        let replace = instruction.get(4..5).expect("Oopsie");
        input
            .to_string()
            .replace(search, replace)
            .parse()
            .unwrap()
    } else {
        let val = instruction
            .get(1..2)
            .and_then(|x| x.parse::<i64>().ok())
            .expect("Oopsie");
        input * 10 + val
    }
}

fn to_octal_i64(mut n: i64) -> i64 {
    let mut octal = 0;
    let mut place = 1;
    while n != 0 {
        octal += (n % 8) * place;
        n /= 8;
        place *= 10;
    }
    octal
}
