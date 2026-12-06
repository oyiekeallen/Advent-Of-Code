use obscure_airfield::{get_center_light, get_light_coordinates};
use std::io::Cursor;

// 3x3 sample grid from the prompt:
//   7 - 8 - 3
//   |   |   |
//   5 - 6 - 1
//   |   |   |
//   2 - 9 - 4
const SAMPLE_3X3: &str = r#"7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3"#;

#[test]
fn test_sample_prompt_orientation() {
    let coords = get_light_coords(
        &mut Cursor::new(SAMPLE_3X3),
        (11, 20), // Light 1
        (10, 22), // Light 2
        (12, 20), // Light 3
        7,        // Target
    );
    assert_eq!(coords, (12, 22));
}

#[test]
fn test_rotated_and_scaled_grid() {
    // Tests non-axis-aligned rotation + scaling (similar to the real input's (9, 5) slope):
    // Transformation: X = 47 + 9*u - 5*v, Y = 30 + 5*u + 9*v
    //   Light 1 (2, 1) -> (60, 49)
    //   Light 2 (0, 2) -> (37, 48)
    //   Light 3 (2, 0) -> (65, 40)
    //   Light 7 (0, 0) -> (47, 30)
    let coords = get_light_coords(
        &mut Cursor::new(SAMPLE_3X3),
        (60, 49), // Light 1
        (37, 48), // Light 2
        (65, 40), // Light 3
        7,        // Target
    );
    assert_eq!(coords, (47, 30));
}

#[test]
fn test_flipped_orientation() {
    // Tests reflection across axes
    let coords = get_light_coords(
        &mut Cursor::new(SAMPLE_3X3),
        (100, 200), // Light 1
        (104, 198), // Light 2
        (98, 200),  // Light 3
        7,          // Target
    );
    assert_eq!(coords, (98, 196));
}

#[test]
fn test_multi_digit_grid_3x4() {
    // 3x4 grid with two-digit node IDs (1..=12):
    //   1  - 2  - 3  - 4
    //   |    |    |    |
    //   5  - 6  - 7  - 8
    //   |    |    |    |
    //   9  - 10 - 11 - 12
    let input = r#"1-2,5
2-3,6
3-4,7
4-8
5-6,9
6-7,10
7-8,11
8-12
9-10
10-11
11-12"#;

    // Place Light 1 at (0, 0), Light 2 at (10, 0), Light 3 at (20, 0)
    // Light 12 is at grid (3, 2) -> (30, 20)
    let coords = get_light_coords(
        &mut Cursor::new(input),
        (0, 0),  // Light 1
        (10, 0), // Light 2
        (20, 0), // Light 3
        12,      // Target
    );
    assert_eq!(coords, (30, 20));
}

#[test]
fn test_sample() {
    let input = r#"7-8
      6-9,8
      1-4,6
      5-7,6,2
      9-2,4
      3-1
      8-3"#;

    assert_eq!(get_center_light(&mut Cursor::new(input)), 6);
}
