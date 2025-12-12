pub fn run_all() {
  let bigger = largest_i32(1, 2);
  let bigger_char = largest_char('a', 'b');
  println!("{}", bigger);
  println!("{}", bigger_char);
}

fn largest_i32(a: i32, b: i32) -> i32 {
  if a > b {
    a  // it means return a (also write without the semicolumn)
  } else {
    b  // return b
  }
}
fn largest_char(a: char, b: char) -> char {
  if a > b {
    a
  } else {
    b
  }
}

// basically Generics help you remove code repetition in Rust
