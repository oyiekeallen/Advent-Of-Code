use std::io::{BufRead, Seek, SeekFrom};
use std::collections::HashSet;

/// Counts all squares (both axis-aligned and diagonal/rotated) from any BufRead source.
pub fn count_squares<R: BufRead + Seek>(mut reader: R) -> usize {
    reader.seek(SeekFrom::Start(0)).unwrap();
    count_squares_filtered(reader, false)
}

/// Counts only diagonal/rotated squares from any BufRead source.
pub fn count_diagonal_squares<R: BufRead + Seek>(mut reader: R) -> usize {
    reader.seek(SeekFrom::Start(0)).unwrap();
    count_squares_filtered(reader, true)
}

fn count_squares_filtered<R: BufRead + Seek>(reader: R, diagonal_only: bool) -> usize {
    let mut points = HashSet::new();

    for (r, line) in reader.lines().enumerate() {
        let row = line.expect("Failed to read line from input");
        for (c, ch) in row.chars().enumerate() {
            if ch == '#' {
                points.insert((r as isize, c as isize));
            }
        }
    }

    let pts_vec: Vec<(isize, isize)> = points.iter().copied().collect();
    let mut directed_edges = 0;

    for i in 0..pts_vec.len() {
        for j in 0..pts_vec.len() {
            if i == j {
                continue;
            }

            let (r1, c1) = pts_vec[i];
            let (r2, c2) = pts_vec[j];

            let dr = r2 - r1;
            let dc = c2 - c1;

            if diagonal_only && (dr == 0 || dc == 0) {
                continue;
            }

            let p3 = (r1 - dc, c1 + dr);
            let p4 = (r2 - dc, c2 + dr);

            if points.contains(&p3) && points.contains(&p4) {
                directed_edges += 1;
            }
        }
    }

    directed_edges / 4
}
