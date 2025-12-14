use std::io::{self, Write};

// ---------------------------------------
// Finds first occurrence of 'a'
// ---------------------------------------
fn find_first_a(s: &str) -> Option<usize> {
    // rust doesn't have a concept of null, you can return an option it might return an index or it might return None.
    for (index, character) in s.chars().enumerate() {
      // enumerate() is an iterator adaptor that gives you both the index and the value
        if character == 'a' {
            return Some(index);
        }
    }
    None
}

// ---------------------------------------
// Reads input safely from user
// ---------------------------------------
fn read_input() -> Result<String, io::Error> {
    let mut input = String::new();

    print!("Enter a string: ");
    io::stdout().flush()?; // ensure prompt prints before input

    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

// ---------------------------------------
// Entry function
// ---------------------------------------
pub fn show_option() {
    match read_input() {
        Ok(input) => {
            if input.is_empty() {
                eprintln!("Error: input cannot be empty");
                return;
            }

            match find_first_a(&input) {
                Some(index) => {
                    println!("The letter 'a' is found at index: {}", index);
                }
                None => {
                    println!("The letter 'a' is not found in the string.");
                }
            }
        }
        Err(err) => {
            eprintln!("Failed to read input: {}", err);
            // eprintln!() is a Rust macro used to print messages to the standard error stream (stderr) instead of the standard output (stdout).
            // println!() → normal output
            // eprintln!() → error / diagnostic output
        }
    }
}


/*

.enumerate()
- Wraps the iterator
- Adds a counter starting from 0
- Produces tuples
So now the loop receives:

(index, character)

*/