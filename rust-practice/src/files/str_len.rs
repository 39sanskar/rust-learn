// Write a function get_string_length that takes a string as an input and returns its length
use std::io;

pub fn show_str_len() {
  println!("Enter a string:");

  let mut input = String::new();
  match io::stdin().read_line(&mut input) {
    Ok(_) => {
      let length = get_string_length(input);
      println!("The number of characters in the string is: {}", length);
    }
    Err(_) => {
      println!("Failed to read input");
    }
  }
}

fn get_string_length(str: String) -> usize {
  str.trim().chars().count()
}
