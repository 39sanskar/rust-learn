use std::io;

pub fn show_fib() {
  println!("Enter a number (n) to find the nth Fibonacci number:");

  let mut input = String::new();

  match io::stdin().read_line(&mut input) {
    Ok(_) => {
      // Try to parse input an integer
      match input.trim().parse::<u32>() {
        Ok(num) => {
          let result = fib(num);
          println!("Fibonacci number at position {} is {}", num, result);
        }
        Err(_) => {
          println!("Invalid input! Please enter a valid positive integer.");
        }
      };
    }
    Err(_) => {
      println!("Failed to read input. Try again.");
    }
  }
}

// Iterative Fibonacci function
fn fib(num: u32 ) -> u32 {
  let mut first_number = 0;
  let mut second_number = 1;

  if num == 0 {
    return first_number;
  }

  if num == 1 {
    return second_number;
  }

  for _ in 0..(num - 1) {
    let temp = second_number;
    second_number = first_number + second_number;
    first_number = temp;
  }
  return second_number;
}

// Fibonacci formula => F(n) = F(n-1) + F(n-2) 
