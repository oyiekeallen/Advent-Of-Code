use word_pass::{generate_password};
use std::io::Cursor;

#[test]
fn part_a_test_one()
{
  assert_eq!(generate_password(Cursor::new(String::from("abcde")), 60, 8), String::from("dceacbed"));
}