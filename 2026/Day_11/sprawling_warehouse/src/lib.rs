use std::io::{BufRead, Seek, SeekFrom};

pub fn get_location<T: BufRead + Seek>(input: &mut T, start_point: i64) -> i64 {
    input.seek(SeekFrom::Start(0)).unwrap();

    let mut accumulator = start_point;

    for line in input.lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            continue;
        }
        
        let instruction = translate_instruction(&line);
        accumulator = instruction(accumulator);
    }

    accumulator
}

fn translate_instruction(line: &str) -> impl Fn(i64) -> i64 {
    let instructions: Vec<&str> = line.split_whitespace().collect();

    let (op, val): (char, i64) = if instructions[2] == "acc" {
        ('+', instructions[4].parse().unwrap())
    } else {
        ('-', instructions[2].parse().unwrap())
    };

    let (cmp, limit): (char, i64) = if instructions.len() > 5 {
        (instructions[7].chars().next().unwrap(), instructions[8].parse().unwrap())
    } else {
        (' ', 0)
    };

    move |acc| {
        let run = match cmp {
            '<' => acc < limit,
            '>' => acc > limit,
            _ => true,
        };

        if run {
            if op == '+' {
                acc + val
            } else {
                val - acc
            }
        } else {
            acc
        }
    }
}
