use std::io::Cursor;
use foggy_forest::{count_diagonal_squares, count_squares};

// Normal 

#[test]
fn test_sample_1_outer_corners_square() {
    let input = concat!(
        "#...#\n",
        ".....\n",
        ".....\n",
        ".....\n",
        "#...#",
    );
    assert_eq!(count_squares(&mut Cursor::new(input)), 1);
}

#[test]
fn test_sample_2_tilted_1_3_square() {
    let input = concat!(
        ".#...\n",
        "....#\n",
        ".....\n",
        "#....\n",
        "...#.",
    );
    assert_eq!(count_squares(&mut Cursor::new(input)), 1);
}

#[test]
fn test_sample_3_diamond_45_deg_square() {
    let input = concat!(
        "..#..\n",
        ".....\n",
        "#...#\n",
        ".....\n",
        "..#..",
    );
    assert_eq!(count_squares(&mut Cursor::new(input)), 1);
}

#[test]
fn test_sample_4_large_tilted_2_4_square() {
    let input = concat!(
        "....#..\n",
        ".......\n",
        "#......\n",
        ".......\n",
        "......#\n",
        ".......\n",
        "..#....",
    );
    assert_eq!(count_squares(&mut Cursor::new(input)), 1);
}

#[test]
fn test_six_squares_axis_aligned() {
    let input = concat!(
        "#..#..#\n",
        ".......\n",
        ".......\n",
        "#..#..#\n",
        ".......\n",
        ".......\n",
        "#..#..#",
    );
    assert_eq!(count_squares(&mut Cursor::new(input)), 6);
}

#[test]
fn test_six_squares_tilted() {
    let input = concat!(
        "..#....\n",
        "....#..\n",
        ".#....#\n",
        "...#...\n",
        "#....#.\n",
        "..#....\n",
        "....#..",
    );
    assert_eq!(count_squares(&mut Cursor::new(input)), 6);
}

#[test]
fn test_five_squares_mixed() {
    let input = concat!(
        "#.###\n",
        ".##.#\n",
        "##.##\n",
        ".#.#.\n",
        ".##.#",
    );
    assert_eq!(count_squares(&mut Cursor::new(input)), 5);
}

#[test]
fn test_full_7x7_grid_196_squares() {
    let input = concat!(
        "#######\n",
        "#######\n",
        "#######\n",
        "#######\n",
        "#######\n",
        "#######\n",
        "#######",
    );
    assert_eq!(count_squares(&mut Cursor::new(input)), 196);
}

// Diagonal 
#[test]
fn test_sample_1_outer_corners_diagonal() {
    let input = concat!(
        "#...#\n",
        ".....\n",
        ".....\n",
        ".....\n",
        "#...#",
    );
    assert_eq!(count_diagonal_squares(&mut Cursor::new(input)), 0);
}

#[test]
fn test_sample_2_tilted_1_3_diagonal() {
    let input = concat!(
        ".#...\n",
        "....#\n",
        ".....\n",
        "#....\n",
        "...#.",
    );
    assert_eq!(count_diagonal_squares(&mut Cursor::new(input)), 1);
}

#[test]
fn test_sample_3_diamond_45_deg_diagonal() {
    let input = concat!(
        "..#..\n",
        ".....\n",
        "#...#\n",
        ".....\n",
        "..#..",
    );
    assert_eq!(count_diagonal_squares(&mut Cursor::new(input)), 1);
}

#[test]
fn test_sample_4_large_tilted_2_4_diagonal() {
    let input = concat!(
        "....#..\n",
        ".......\n",
        "#......\n",
        ".......\n",
        "......#\n",
        ".......\n",
        "..#....",
    );
    assert_eq!(count_diagonal_squares(&mut Cursor::new(input)), 1);
}

#[test]
fn test_six_squares_axis_aligned_diagonal() {
    let input = concat!(
        "#..#..#\n",
        ".......\n",
        ".......\n",
        "#..#..#\n",
        ".......\n",
        ".......\n",
        "#..#..#",
    );
    assert_eq!(count_diagonal_squares(&mut Cursor::new(input)), 1);
}

#[test]
fn test_six_squares_tilted_diagonal() {
    let input = concat!(
        "..#....\n",
        "....#..\n",
        ".#....#\n",
        "...#...\n",
        "#....#.\n",
        "..#....\n",
        "....#..",
    );
    assert_eq!(count_diagonal_squares(&mut Cursor::new(input)), 6);
}

#[test]
fn test_five_squares_mixed_diagonal() {
    let input = concat!(
        "#.###\n",
        ".##.#\n",
        "##.##\n",
        ".#.#.\n",
        ".##.#",
    );
    assert_eq!(count_diagonal_squares(&mut Cursor::new(input)), 4);
}

#[test]
fn test_full_7x7_grid_diagonal_squares() {
    let input = concat!(
        "#######\n",
        "#######\n",
        "#######\n",
        "#######\n",
        "#######\n",
        "#######\n",
        "#######",
    );
    assert_eq!(count_diagonal_squares(&mut Cursor::new(input)), 105);
}

