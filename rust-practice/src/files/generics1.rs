pub fn run_all() {
  let bigger = largest(1, 32);
  let bigger_char = largest('a', 'b');
  println!("{}", bigger);
  println!("{}", bigger_char)
}

fn largest<T: std::cmp::PartialOrd>(a: T, b: T) -> T {
  // it has a generic type, (which means you can call this function with anything a number, character or string.)
  if a > b {
    a
  } else {
    b
  }
}
