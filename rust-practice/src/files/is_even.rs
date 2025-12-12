// Write a function is_even that takes a number as an input and returns true if it is even

use std::io;

pub fn show_even() {
    println!("Enter a number:");

    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(_) => {
            // Try converting input to number
            match input.trim().parse::<i32>() {
                Ok(num) => {
                    println!("Is even: {}", is_even(num));
                }
                Err(_) => {
                    println!("Invalid number! Please enter a valid integer.");
                }
            }
        }
        Err(_) => {
            println!("Failed to read input. Try again.");
        }
    }
}

fn is_even(num: i32) -> bool {
  if num % 2 == 0 {
    return true;
  }
  return false;
}
