use std::io::{BufRead, Seek, SeekFrom};

pub fn minimum_instructions_single_line<R: BufRead + Seek>(input: &mut R) -> i32 {
    input.seek(SeekFrom::Start(0)).unwrap();

    let single_barcode: String = input
        .lines()
        .map(|line| line.unwrap().trim().to_string())
        .collect();

    if single_barcode.is_empty() {
        return 0;
    }

    get_min_instructions_for_barcode(&single_barcode)
}

pub fn minimum_instructions_multiline<R: BufRead + Seek>(input: &mut R) -> i32 {
    let mut result = 0;
    input.seek(SeekFrom::Start(0)).unwrap();

    for line in input.lines() {
        let barcode = line.unwrap();
        let trimmed = barcode.trim();
        if !trimmed.is_empty() {
            result += get_min_instructions_for_barcode(trimmed);
        }
    }

    result
}

pub fn get_min_instructions_for_barcode(barcode: &str) -> i32 {
    let chars: Vec<char> = barcode.chars().collect();
    let n = chars.len();

    for p in 1..=n {
        let mut is_valid = true;

        for i in 0..p {
            let mut expected_color: Option<char> = None;

            for j in (i..n).step_by(p) {
                if chars[j] != '?' {
                    match expected_color {
                        None => expected_color = Some(chars[j]),
                        Some(color) if color != chars[j] => {
                            is_valid = false;
                            break;
                        }
                        _ => {}
                    }
                }
            }

            if !is_valid {
                break;
            }
        }

        if is_valid {
            return p as i32;
        }
    }

    n as i32
}