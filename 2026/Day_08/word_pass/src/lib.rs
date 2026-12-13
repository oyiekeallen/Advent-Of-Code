use std::io::{BufRead, Seek, SeekFrom};

pub fn generate_password<T: BufRead + Seek>(
    mut input: T,
    password_start: usize,
    password_length: usize,
) -> String {
    let seed: Vec<char> = read_seed(&mut input).chars().collect();
    if seed.is_empty() || password_length == 0 {
        return String::new();
    }

    let start_idx = password_start.saturating_sub(1) as u64;
    let seed_len = seed.len() as u64;

    (0..password_length as u64)
        .map(|offset| {
            let source_idx = trace_to_seed(start_idx + offset, seed_len);
            seed[source_idx]
        })
        .collect()
}

fn trace_to_seed(mut target_idx: u64, seed_len: u64) -> usize {
    while target_idx >= seed_len 
    {
        let generated_offset = target_idx - seed_len;
        let step = ((8 * generated_offset + 1).isqrt() - 1) / 2 + 1;

        let step_start = seed_len + (step - 1) * step / 2;
        let step_window_end = 2 * step - 2;
        let offset_in_step = target_idx - step_start;

        target_idx = step_window_end - offset_in_step;
    }
    target_idx as usize
}

fn read_seed<T: BufRead + Seek>(input: &mut T) -> String {
    input.seek(SeekFrom::Start(0)).unwrap();
    input
        .lines()
        .map(Result::unwrap)
        .find(|line| !line.is_empty())
        .unwrap_or_default()
}