use std::collections::{HashMap, BinaryHeap};
use std::io::{BufRead};
use std::error::Error;
use std::cmp::Reverse;


pub fn ids_count(input: &mut impl BufRead) -> HashMap<u32,u32>
{
  let mut ids : HashMap<u32, u32> = HashMap::new();

  for line_result in input.lines()
  {
    if let Ok(line) = line_result {
      if let Ok(id) = line.trim().parse::<u32>() {
        *ids.entry(id).or_insert(0) += 1;
      }
    }
  }

  ids
}

pub fn most_common_ids(ids: &HashMap<u32, u32>) -> Result<(u32, u32, u32), Box<dyn Error>>
{
  let mut max_heap = BinaryHeap::new();

  for (id, count) in ids
  {
    max_heap.push((count, id));
  }

  Ok((
      *max_heap.pop().ok_or("heap is empty")?.1,
      *max_heap.pop().ok_or("heap is empty")?.1,
      *max_heap.pop().ok_or("heap is empty")?.1,
  ))
}

pub fn least_common_ids(ids: &HashMap<u32, u32>) -> Result<(u32, u32, u32), Box<dyn Error>>
{
  let mut min_heap = BinaryHeap::new();

  for (id, count) in ids
  {
    min_heap.push(Reverse((count, id)));
  }

  Ok((
      *min_heap.pop().ok_or("heap is empty")?.0.1,
      *min_heap.pop().ok_or("heap is empty")?.0.1,
      *min_heap.pop().ok_or("heap is empty")?.0.1,
  ))
}