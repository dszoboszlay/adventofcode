use crate::Day;

pub fn solvers() -> Day {
    (Some(p01),
     Some(p02),
    )
}

fn min_instructions(barcode: &[u8]) -> usize {
  let mut n = 0;
  loop {
    n += 1;

    let mut pattern = Vec::new();
    barcode[..n].clone_into(&mut pattern);

    let mut b = n;
    let mut p = 0;
    while b < barcode.len() {
      if pattern[p] == '?' as u8 {
        pattern[p] = barcode[b];
      } else if pattern[p] != barcode[b] && barcode[b] != '?' as u8 {
        break;
      }

      b += 1;
      p += 1;
      if p == n {
        p = 0;
      }
    }

    if b == barcode.len() {
      return  n;
    }
  }
}

pub fn p01(input: &String) -> String {
  let res: usize = input.lines().map(|l| { return min_instructions(l.as_bytes()); }).sum();
  return res.to_string();
}

pub fn p02(input: &String) -> String {
  let barcode: Vec<u8> = input.as_bytes().iter().copied().filter(|&c| { return c != '\n' as u8; }).collect();
  return min_instructions(&barcode).to_string()
}
