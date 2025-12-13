use std::io;
pub fn show_option() {
  println!("Enter a word to search for the character 'a':");

  let mut input = String::new();

  // read input from user
  match io::stdin().read_line(&mut input) {
    Ok(_) => {
      let cleaned = input.trim().to_string();

      if cleaned.is_empty() {
        println!("You entered an empty string.Please enter a valid word.");
        return;
      }

      match find_first_a(cleaned) {
        Some(value) => println!("The first 'a' is found at index {}", value),
        None => println!("The character 'a' was not found in your input.")
      }
    }
    Err(_) => {
      println!("Failed to read input. Please try again.");
    }
  }
}

fn find_first_a(s: String) -> Option<i32> {
  for(index, char) in s.chars().enumerate() {
    if char == 'a' {
      return Some(index as i32);
    }
  }
  return None;
}
