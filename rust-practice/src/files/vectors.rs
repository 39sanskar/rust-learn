// Vectors => Vectors allow you to store more than one value in a single data structure that puts all the values next to each other in memory. It is basicaslly store on the Heap.

// Write a function that takes a vector as an input and returns a vector with even values.
pub fn show_vector() {
  let mut vec = Vec::new();
  vec.push(1);
  vec.push(2);
  vec.push(9);
  vec.push(23);
  vec.push(28);
  vec.push(30);

  let ans = even_filter(&vec);

  println!("Even Array is: {:?}", ans);

  println!("Original Array: {:?}", vec);
}

fn even_filter(vec: &Vec<i32>) -> Vec<i32> {
  let mut new_vec = Vec::new();
  for val in vec {
    if val % 2 == 0 {
      new_vec.push(*val); // dreference the value.
    }
  }
  return new_vec;
}

// Note: Vectors and Strings are very similar, strings are basically vectors their are bunch of character one after the other.
