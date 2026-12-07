use lava_flows::{get_coordinates, parse_coordinates};
use std::io::Cursor;

#[test]
fn test_parse_and_get_direct_and_relative_coordinates() {
    let input = "\
A is at 10606,13707
B is +76,-39 from A
SHOVEL is -100,200 from B
";
    let mut cursor = Cursor::new(input);
    let mut coords = parse_coordinates(&mut cursor);

    assert_eq!(get_coordinates("A", &mut coords), (10606, 13707));
    assert_eq!(get_coordinates("B", &mut coords), (10682, 13668));
    assert_eq!(get_coordinates("SHOVEL", &mut coords), (10582, 13868));
}

#[test]
fn test_get_between_midpoint() {
    let input = "\
RHMP is at 100,200
PCJTBH is at 300,600
SHOVEL is between RHMP and PCJTBH
";
    let mut cursor = Cursor::new(input);
    let mut coords = parse_coordinates(&mut cursor);

    assert_eq!(get_coordinates("SHOVEL", &mut coords), (200, 400));
}

#[test]
fn test_solve_for_unknown_backward_chain() {
    let input = "\
SHOVEL is at 500,800
SHOVEL is +50,-100 from MID
MID is between KNOWN and X
KNOWN is at 400,1000
";
    let mut cursor = Cursor::new(input);
    let mut coords = parse_coordinates(&mut cursor);

    assert_eq!(get_coordinates("SHOVEL", &mut coords), (500, 800));
    assert_eq!(get_coordinates("X", &mut coords), (500, 800));
}

#[test]
fn test_solve_for_unknown_shared_between_cancellation() {
    let input = "\
GCJDCK is at 1000,2000
JHM is at 3000,4000
WFFG is between GCJDCK and JHM
RHTC is between WFFG and QNCRK
RHTC is between X and QNCRK
SHOVEL is +10,20 from WFFG
";
    let mut cursor = Cursor::new(input);
    let mut coords = parse_coordinates(&mut cursor);

    assert_eq!(get_coordinates("SHOVEL", &mut coords), (2010, 3020));
    assert_eq!(get_coordinates("X", &mut coords), (2000, 3000));
}

#[test]
fn test_solve_for_unknown_coupled_equations() {
    let input = "\
SHOVEL is at 100,200
SHOVEL is between A and B
A is +40,-60 from B
X is +10,5 from B
";
    let mut cursor = Cursor::new(input);
    let mut coords = parse_coordinates(&mut cursor);

    assert_eq!(get_coordinates("SHOVEL", &mut coords), (100, 200));
    assert_eq!(get_coordinates("X", &mut coords), (90, 235));
}
