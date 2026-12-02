use fulminating_farmland::{distance_traveled,max_distance_traveled};
use std::io::Cursor;


#[test]
fn test_1()
{
  assert_eq!(distance_traveled(&mut Cursor::new(String::from("obbvb"))), 16);
}

#[test]
fn test_2()
{
  assert_eq!(distance_traveled(&mut Cursor::new(String::from("roygbv"))), 11);
}

#[test]
fn test_3()
{
  assert_eq!(distance_traveled(&mut Cursor::new(String::from("vbgyor"))), 30);
}

#[test]
fn test_4()
{
  assert_eq!(distance_traveled(&mut Cursor::new(String::from("vvvvvv"))), 35);
}

#[test]
fn part_b_test_1()
{
  assert_eq!(max_distance_traveled(&mut Cursor::new(String::from("rybryb"))), 32);
}

#[test]
fn part_b_test_2()
{
  assert_eq!(max_distance_traveled(&mut Cursor::new(String::from("vrvbvg"))), 33);
}

#[test]
fn part_b_test_3()
{
  assert_eq!(max_distance_traveled(&mut Cursor::new(String::from("groovyyoyo"))), 55);
}

#[test]
fn part_b_test_4()
{
  assert_eq!(max_distance_traveled(&mut Cursor::new(String::from("roygbvroygbvroygbv"))), 103);
}