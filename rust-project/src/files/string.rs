pub fn show_string() {
  let greeting = String::from("hello world");
  println!("{}", greeting);

  let char1 = greeting.chars().nth(1); // the rust compiler does not let you assume the type of this will be character. (optionally a character it could be nothing as well).

  // first make sure it is character
  match char1 {
    Some(c) => println!("{}", c),
    None => println!("No character at index 1000")
  }
  println!("char1: {}", char1.unwrap()); // when you writing unwrap you are literally telling the compiler it's ok with run time exception if it happen. 

}
