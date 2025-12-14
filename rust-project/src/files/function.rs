pub fn function_example() {
  let a = 10;
  let b = 20;
  let sum = do_sum(a, b);
  println!("Sum of {} and {} is {}", a, b, sum);
}

// Everything is immutable in rust.

// need to specify return type any function whenecver defining it.

// In TypeScript, return types can be inferred automatically by the compiler most of the time.

// In Rust, return types cannot be inferred and must always be explicitly declared, because Rust requires functions to have a clear and fixed return type.
fn do_sum(a: i32, b: i32) -> i32 {
  return a + b; 
}
