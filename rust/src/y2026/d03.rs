use crate::Day;
use crate::utils::charmap::{CharMap,Field};

pub fn solvers() -> Day {
    (Some(p01),
     Some(p02),
    )
}

fn is_tree(f: &Field) -> bool {
  return *f == '#'
}

pub fn p01(input: &String) -> String {
  let map = CharMap::new(input, '.');
  let mut cnt: u64 = 0;

  for field in map.iter().filter(is_tree) {
    let (x, y) = field.coords();
    let mut size = Ord::min(map.width() - x, map.height() - y) - 1;
    while size > 0 {
      if map[(x + size, y)] == '#' as u8 &&
        map[(x, y + size)] == '#' as u8 &&
        map[(x + size, y + size)] == '#' as u8 {
          cnt += 1;
        }
      size -= 1;
    }
  }

    return cnt.to_string()
}

pub fn p02(input: &String) -> String {
  let map = CharMap::new(input, '.');
  let mut cnt: u64 = 0;

  for a in map.iter().filter(is_tree) {
    let (xa, ya) = a.coords();

    for b in map.iter().filter(is_tree) {
      let (xb, yb) = b.coords();
      if xb <= xa || yb < ya {
        continue;
      }

      let x = xb - xa;
      let y = yb - ya;

      if xa < y {
        continue;
      }

      let xc = xb - y;
      let yc = yb + x;
      let xd = xa - y;
      let yd = ya + x;

      if yc < map.height() &&
        map[(xc, yc)] == '#' as u8 &&
        map[(xd, yd)] == '#' as u8 {
        cnt += 1;
      }
    }
  }

  return cnt.to_string()
}
