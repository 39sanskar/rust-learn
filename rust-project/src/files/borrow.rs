pub fn show_borrow() {
  let my_string = String::from("Hello, Rust!");
  borrow_variable(&my_string); // Pass a reference to my_string
  println!("{}", my_string); // This is valid bacause ownership was not transferred
}

fn borrow_variable(some_string: &String) {
  println!("{}", some_string); // some-string is borrowed and moved
}
