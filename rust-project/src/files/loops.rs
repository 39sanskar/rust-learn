// cannot name a module loop, Because loop is a built-in keyword:  fn, let, if, for, match, loop, enum, struct, etc.

pub fn show_loop() {
  for i in 0..11 { // here 11 is exclude
    print!("{}", i);
    
  }
  println!(" ");
  for i in 0..=5 { // here 5 is include 
    print!("{}", i)
  }
  println!(" ");
}
