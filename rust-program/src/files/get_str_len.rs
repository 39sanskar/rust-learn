use std::io::{self, Write};

pub fn show_str_len() {
  // Ask the user for input
  print!("Enter a string to measure its length: ");
  io::stdout().flush().unwrap(); // Make sure the prompt appears

  let mut input = String::new();

  match io::stdin().read_line(&mut input) {
    Ok(_) => {
      let trimmed_input = input.trim(); // Remove trailing newline
      if trimmed_input.is_empty() {
        println!("Error: You did not enter any string!");
      } else {
        let len = get_str_len(trimmed_input);
        println!("The length of the string is {}", len);
      }
    }
    Err(_) => {
      println!("Error: Failed to read input. Please try again.");
    }
  }
}

// Accepts a string slice for flexibility
fn get_str_len(s: &str) -> usize {
  s.chars().count()  // handles Unicode characters properly
}

/*

- use std::io::{self, Write};
- std::io → Rust’s standard library module for input/output.
- self → allows using io::stdin() and io::stdout() directly.
- Write → trait required for .flush() on stdout.

- match io::stdin().read_line(&mut input)
- io::stdin() → gets a handle to standard input (keyboard).
- read_line(&mut input) → reads a line from the user and stores it in input.
- Returns a Result<usize, std::io::Error>:
- Ok(n) → successfully read n bytes.
- Err(e) → some error occurred while reading.
*/

/*

.flush() is an important concept when dealing with output in Rust.

- What .flush() does
- In Rust, print!() and other output functions write to a buffer, not directly to the screen.
- The buffer only prints to the terminal when it’s full, when you write a newline (\n), or when the program ends.
- .flush() forces the buffer to be written immediately to the screen.

*/