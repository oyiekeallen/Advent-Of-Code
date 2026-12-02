use std::io::{BufRead, Cursor, Seek, SeekFrom};
use std::collections::HashMap;

pub fn distance_traveled(input: &mut impl BufRead) -> i32
{
  let list : HashMap<char, i32> = HashMap::from([
    ('r', 0),
    ('o', 1),
    ('y', 2),
    ('g', 3),
    ('b', 4),
    ('v', 5),
  ]);

  let mut result : i32 = 0;
  let mut previous_position : char = 'r';

  for input_line in input.lines()
  {
    let line = input_line.unwrap();

    for (count, character) in line.chars().enumerate()
    {
      if count == 0
      {
        if character == previous_position
        {
          result += 6;
          continue;
        }
        result += list[&character];
      }
      else if character == previous_position
      {
        result += 6;
      }
      else if list[&character] < list[&previous_position]
      {
        result += 6 - (list[&character] - list[&previous_position]).abs();
      }
      else
      {
        result += list[&character] - list[&previous_position];
      }

      previous_position = character;
    }
  }

  result
}

pub fn max_distance_traveled(input: &mut (impl BufRead + Seek)) -> i32
{
  let mut waypoints : HashMap<char, i32> = HashMap::new();

  input.seek(SeekFrom::Start(0)).unwrap();
  for input_line in input.lines()
  {
    let line = input_line.unwrap();

    for character in line.chars()
    {
      *waypoints.entry(character).or_insert(0) += 1;
    }
  }

  let mut result = String::new();

  for character in "rvbgyo".chars() {
    if let Some(&count) = waypoints.get(&character) {
      result.extend(std::iter::repeat(character).take(count.try_into().unwrap()));
    }
  }

  distance_traveled(&mut Cursor::new(result))
}