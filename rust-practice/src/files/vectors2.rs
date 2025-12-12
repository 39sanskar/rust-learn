// Approach #2

fn even_values(v: Vec<i32>) -> Vec<i32> {
  let mut new_vec = Vec::new();
  for value in v {
    if value % 2 == 0 {
      new_vec.push(value)
    }
  }
  return new_vec;
}

pub fn show_even_values(){
  let mut vec = Vec::new();
  vec.push(1);
  vec.push(2);
  vec.push(3);
  vec.push(100);
  let new_vec = even_values(vec);
  println!("Updated vector is {:?}", new_vec);
}

/* 

// Initialising using rust macros ( macro - something that which is expand something else.)

fn main() {
  let numbers = vec![1, 2, 3]; // it create fresh vector first and push elements.
  for number in numbers {
    println!("{}", number);
  }
}

*/


/* 

// Explicitly giving type using generics.

fn main() {
  let numbers: Vec<i32> = vec![1, 2, 3];
  for number in numbers {
    println!("{}", number);
  }
}

*/