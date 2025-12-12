use std::io;

pub fn show_first_occurrence() {
  // Ask for string input
  println!("Enter a string:");

  let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
  let input = input.trim().to_string();

  if input.is_empty() {
      println!("Please provide a valid input string");
      return;
  }

  // Count total characters
  let total_chars = input.chars().count();
  println!("Total characters in the input string: {}", total_chars);
  
  // Ask for character input
  println!("Enter a character to search:");

  let mut char_input = String::new();
  io::stdin().read_line(&mut char_input).unwrap();
  let char_input = char_input.trim();

  // Validate character input
  if char_input.len() != 1 {
      println!("Please provide a valid character");
      return;
  }

  let target_char = char_input.chars().next().unwrap();

  // Search for the character
  let (first_index, count) = find_char_info(input, target_char);

  match first_index {
      Some(index) => {
          println!("Character '{}' found at index {}", target_char, index);
          println!("Character '{}' appears {} time(s)", target_char, count);
      }
      None => {
          println!("Character '{}' not found", target_char);
      }
  }
}

fn find_char_info(s: String, target: char) -> (Option<i32>, i32) {
  let mut first_index: Option<i32> = None;
  let mut count = 0;

  for (index, ch) in s.chars().enumerate() {
    if ch == target {
      count += 1;
      if first_index.is_none() {
        first_index = Some(index as i32);
      }
    }
  }
  (first_index, count)
}
