// Write a function fib that finds the fibbonacci of a number it takes as input

use std::io;

pub fn show_fib() {
    println!("Enter a number:");

    let mut input = String::new();

    // Try to read input
    if let Err(_) = io::stdin().read_line(&mut input) {
        println!("Failed to read input");
        return;
    }

    // Try to parse input
    let num: i32 = match input.trim().parse() {
        Ok(val) => val,
        Err(_) => {
            println!("Please enter a valid number");
            return;
        }
    };

    println!("Fibonacci number: {}", fib_num(num));
}

fn fib_num(num: i32) -> i32 {
    let mut first = 0;
    let mut second = 1;

    if num == 0 {
        return first;
    }
    if num == 1 {
        return second;
    }

    for _i in 0..(num-1) {
        let temp = second;
        second = second + first;
        first = temp;
    }
    second
}
