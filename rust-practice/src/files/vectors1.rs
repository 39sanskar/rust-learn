// Q: Write a function that takes a vector as an input and returns a vector with even values
// Approach #1

fn even_values(v: &mut Vec<i32>) {
  let mut i = 0;
  while i < v.len() {
    if v[i] % 2 != 0 {   // if this is a odd number.
      v.remove( i); // remove from the vector
    } else {
      i += 1;
    }
  }
}

pub fn show_even_values(){
  let mut vec = Vec::new();
  vec.push(1);
  vec.push(2);
  vec.push(3);
  vec.push(4);
  vec.push(5);
  vec.push(6);

  even_values(&mut vec);
  println!("Updated vector is {:?}", vec);
}
