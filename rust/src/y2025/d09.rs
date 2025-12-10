use crate::Day;
use std::cmp::{min,max,Ordering};

pub fn solvers() -> Day {
  (Some(p01),
   Some(p02),
  )
}

pub fn p01(input: &String) -> String {
  let coords: Vec<(i64,i64)> = input.lines().map(|l| {
    let (x, y) = l.split_once(',').unwrap();
    (x.parse().unwrap(), y.parse().unwrap())
  }).collect();

  let mut max_area = 0i64;
  for i in 0..coords.len() - 1 {
    for j in i + 1..coords.len() {
      let area = ((coords[i].0 - coords[j].0).abs() + 1) * ((coords[i].1 - coords[j].1).abs() + 1);
      max_area = max(area, max_area);
    }
  }

  max_area.to_string()
}

const N: u8 = 1;
const E: u8 = 2;
const S: u8 = 4;
const W: u8 = 8;

const NW: u8 = 1;
const NE: u8 = 2;
const SE: u8 = 4;
const SW: u8 = 8;

#[derive(Debug,core::cmp::Ord,core::cmp::PartialOrd,core::cmp::Eq,core::cmp::PartialEq)]
struct Corner {
  x: i64,
  y: i64,
  quadrants: u8,
}

impl Corner {
  fn contains_in_quadrant(&self, other: &Corner) -> bool {
    let mask = match (self.x.cmp(&other.x), self.y.cmp(&other.y)) {
      (Ordering::Less, Ordering::Less) => SE,
      (Ordering::Less, Ordering::Greater) => NE,
      (Ordering::Less, Ordering::Equal) => NE|SE,
      (Ordering::Greater, Ordering::Less) => SW,
      (Ordering::Greater, Ordering::Greater) => NW,
      (Ordering::Greater, Ordering::Equal) => NW|SW,
      (Ordering::Equal, Ordering::Less) => SE|SW,
      (Ordering::Equal, Ordering::Greater) => NE|NW,
      (Ordering::Equal, Ordering::Equal) => NW|NE|SE|SW,
    };

    (mask&self.quadrants) > 0
  }
}

#[derive(Debug,core::cmp::Ord,core::cmp::PartialOrd,core::cmp::Eq,core::cmp::PartialEq)]
struct Edge {
  pos: i64,
  from: i64,
  to: i64,
}

pub fn p02(input: &String) -> String {
  let mut corners: Vec<Corner> = input.lines().map(|l| {
    let (x, y) = l.split_once(',').unwrap();
    Corner{x: x.parse().unwrap(), y: y.parse().unwrap(), quadrants: 0}
  }).collect();

  let len = corners.len();
  let next = |idx: usize| -> usize {
    let n = idx + 1;
    if n == len {
      0
    } else {
      n
    }
  };

  let topleft_idx = corners.iter().enumerate().min_by(|x, y| {
    x.1.cmp(y.1)
  }).unwrap().0;

  let mut vs = Vec::new();
  let mut hs  = Vec::new();

  let mut idx = next(topleft_idx);
  let (mut dir, mask) = if corners[topleft_idx].x == corners[idx].x {
    (S, !(NW|NE|SE|SW))
  } else {
    (E, 0)
  };
  loop {
    let next_idx = next(idx);
    let (next_dir, quadrants) = match (dir, corners[idx].x.cmp(&corners[next_idx].x), corners[idx].y.cmp(&corners[next_idx].y)) {
      (N, Ordering::Less, Ordering::Equal) => (E, SE),
      (N, Ordering::Greater, Ordering::Equal) => (W, SE|NE|NW),
      (E, Ordering::Equal, Ordering::Less) => (S, SW),
      (E, Ordering::Equal, Ordering::Greater) => (N, SW|SE|NE),
      (S, Ordering::Less, Ordering::Equal) => (E, NW|SW|SE),
      (S, Ordering::Greater, Ordering::Equal) => (W, NW),
      (W, Ordering::Equal, Ordering::Less) => (S, SW|NW|NE),
      (W, Ordering::Equal, Ordering::Greater) => (N, NE),
      other => panic!("invalid corner: {:?}", other),
    };

    corners[idx].quadrants = quadrants^mask;
    match next_dir {
      N => vs.push(Edge{pos: corners[idx].x, from: corners[idx].y, to: corners[next_idx].y}),
      E => hs.push(Edge{pos: corners[idx].y, from: corners[idx].x, to: corners[next_idx].x}),
      S => vs.push(Edge{pos: corners[idx].x, from: corners[next_idx].y, to: corners[idx].y}),
      W => hs.push(Edge{pos: corners[idx].y, from: corners[next_idx].x, to: corners[idx].x}),
      other => panic!("wrong direction: {}", other),
    };

    if idx == topleft_idx {
      break
    }
    idx = next_idx;
    dir = next_dir;
  }

  vs.sort();
  hs.sort();

  let mut max_area = 0i64;
  for i in 0..len - 1 {
    for j in i + 1..len {
      if !(corners[i].contains_in_quadrant(&corners[j]) && corners[j].contains_in_quadrant(&corners[i])) {
        continue
      }

      let w = min(corners[i].x, corners[j].x);
      let e = max(corners[i].x, corners[j].x);
      let n = min(corners[i].y, corners[j].y);
      let s = max(corners[i].y, corners[j].y);

      if contains_intersecting_edge(&vs, w, e, n, s) ||
         contains_intersecting_edge(&hs, n, s, w, e) {
          continue
      }

      let area = (e - w +1) * (s - n +1);
      max_area = max(area, max_area);
    }
  }

  max_area.to_string()
}

fn contains_intersecting_edge(
  edges: &Vec<Edge>,
  start_pos: i64, end_pos: i64,
  from: i64, to: i64,
) -> bool {
  let start_idx = edges.partition_point(|e| {
    e.pos <= start_pos
  });

  if start_idx == edges.len() {
    return false
  }

  edges[start_idx..].iter().take_while(|e| {
    e.pos < end_pos
  }).any(|e| {
    // TODO: we ignore here some edge cases
    //
    // OX# #XO <-- this isn't a valid 7x1 rectangle, even though no edges intersect it
    // XXX XXX
    // XX#X#XX
    // XXXXXXX
    // #XXXXX#
    //
    // OX##X#
    // XXXXXX
    // XX##X#
    // #XXXXO <-- this is a valid 6x4 rectangle, although some edges intersect it
    e.from < to && e.to > from
  })
}