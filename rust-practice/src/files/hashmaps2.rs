// Write a function that takes a vector of tuples (each tuple containing a key and a value) and returns a Hashmap where the keys are the unique keys from the input tuples and the values are vectors of all corresponding values associated with each key.

use std::collections::HashMap;

fn group_value_by_keys(vec: Vec<(String, i32)>) -> HashMap<String, i32> {
  let mut hm = HashMap::new();
  for (key, value) in vec {
    hm.insert(key, value);
  }
  return hm;
}

pub fn show_tuples() {
  let input_vec = vec![(String::from("dilip"), 26), (String::from("aman"), 22)];

  let hm = group_value_by_keys(input_vec);

  println!("{:?}", hm); // this is how you print a vector or hashmap. 
}
