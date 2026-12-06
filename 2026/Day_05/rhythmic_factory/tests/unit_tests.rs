use rhythmic_factory::{perform_instructions, sum_distinct_reachable_numbers, sum_all_reachable_four_digit_numbers};
use std::io::Cursor;


#[test]
fn test_sample_4268() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(sum_distinct_reachable_numbers(&mut Cursor::new(input)), 4268);
}

#[test]
fn test_sample_single_instruction_with_replacement() {
    let input = "[2]";
    assert_eq!(sum_distinct_reachable_numbers(&mut Cursor::new(input)), 222);
}

#[test]
fn test_sample_multiline_deduplication() {
    let input = concat!(
        "[9] [*9] [/2] [1->9] [oct] [bksp]\n",
        "[9] [*9] [/2] [1->9] [oct] [bksp]",
    );
    assert_eq!(sum_distinct_reachable_numbers(&mut Cursor::new(input)), 4268);
}

#[test]
fn test_part2_sample_35332647() {
    let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    assert_eq!(
        sum_all_reachable_four_digit_numbers(&mut Cursor::new(input)),
        35332647
    );
}

#[test]
fn test_part2_four_digit_cap_safety() {
     let input = "[1] [*2]";
    assert_eq!(
        sum_all_reachable_four_digit_numbers(&mut Cursor::new(input)),
        630549
    );
}

#[test]
fn test_edge_empty_input() {
    let input = "";
    assert_eq!(sum_distinct_reachable_numbers(&mut Cursor::new(input)), 0);
}

#[test]
fn test_perform_instructions_individual_ops() {
    assert_eq!(perform_instructions("[9]", 0), 9);
    assert_eq!(perform_instructions("[*9]", 9), 81);
    assert_eq!(perform_instructions("[/2]", 81), 40);
    assert_eq!(perform_instructions("[oct]", 8), 10);
    assert_eq!(perform_instructions("[bksp]", 54), 5);
    assert_eq!(perform_instructions("[1->9]", 151), 959);
}
