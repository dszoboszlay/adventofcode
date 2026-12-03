use crate::Day;

pub fn solvers() -> Day {
    (Some(p01),
     Some(p02),
    )
}

const N: usize = 6;

pub fn c2i(c: u8) -> usize {
  match c as char {
    'r' => 0,
    'o' => 1,
    'y' => 2,
    'g' => 3,
    'b' => 4,
    'v' => 5,
    _ => 0,
  }
}

pub fn p01(input: &String) -> String {
  let (base, offset) = input.as_bytes().iter().
  fold((0, 0), |(base, offset), &c| {
    if c as char == '\n' {
      return (base, offset)
    }

    let n = c2i(c);
    if n <= offset {
      return (base + N, n)
    } else {
      return (base, n)
    }
  });

  return (base + offset).to_string()
}

pub fn p02(input: &String) -> String {
  let mut counts = [0; N];
  input.as_bytes().iter().for_each(|&c| {
    if c as char == '\n' {
      return
    }

    counts[c2i(c)] += 1;
  });

  let mut sum = counts[0] * N;
  let mut n = N;
  let mut i = N - 1;
  while i > 0 {
    if counts[i] > 0 {
      sum += N * counts[i] + i - n;
      n = i;
    }
    i -= 1;
  }

  return sum.to_string()
}
