use std::collections::HashMap;

use crate::Day;

pub fn solvers() -> Day {
    (Some(p01),
     Some(p02),
    )
}

pub fn p01(input: &String) -> String {
  let mut counts: HashMap<u32, u32> = HashMap::new();
  input.lines().for_each(|line| {
    *(counts.entry(line.parse().unwrap()).or_default()) += 1;
  });

  let mut top3 = [(0 as u32, 0 as u32); 3];
  for (&item, &count) in counts.iter() {
    if count > top3[0].1 {
      top3[2] = top3[1];
      top3[1] = top3[0];
      top3[0] = (item, count)
    } else if count > top3[1].1 {
      top3[2] = top3[1];
      top3[1] = (item, count)
    } else if count > top3[2].1 {
      top3[2] = (item, count)
    }
  }

  return (top3[0].0 * top3[1].0 * top3[2].0).to_string()
}

pub fn p02(input: &String) -> String {
  let mut counts: HashMap<u32, u32> = HashMap::new();
  input.lines().for_each(|line| {
    *(counts.entry(line.parse().unwrap()).or_default()) += 1;
  });

  let mut bottom3 = [(0 as u32, u32::MAX); 3];
  for (&item, &count) in counts.iter() {
    if count < bottom3[0].1 {
      bottom3[2] = bottom3[1];
      bottom3[1] = bottom3[0];
      bottom3[0] = (item, count)
    } else if count < bottom3[1].1 {
      bottom3[2] = bottom3[1];
      bottom3[1] = (item, count)
    } else if count < bottom3[2].1 {
      bottom3[2] = (item, count)
    }
  }

  return (bottom3[0].0 * bottom3[1].0 * bottom3[2].0).to_string()
}
