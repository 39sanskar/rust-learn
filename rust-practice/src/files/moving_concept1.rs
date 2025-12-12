// You can return the value from a function Back to the function clling it.
fn create_string() {
  let mut s1 = String::from("Hello");
  s1 = print_str(s1);

  println!("{}", s1);
}

fn print_str(s2: String) -> String {
  println!("{}", s2);
  return s2; // here if you return s2 the ownership get move back to s1 
}

pub fn show_moving() {
  // Call the function
  create_string();
}
