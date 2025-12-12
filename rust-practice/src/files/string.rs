// Creating a string
pub fn create_str() {
  let name = String::from("Sanskar");
  println!("Created string: {}", name);
}

// Mutating a string
pub fn mutate_str() {
  let mut name = String::from("Sanskar");
  name.push_str(" Mishra");
  println!("Mutated string: {}", name);
}

// Delete a string
pub fn delete_str() {
  let mut name = String::from("Sanskar");
  name.push_str(" mishra");
  println!("Before delete: {}", name);

  name.replace_range(8..name.len(), "");
  println!("After delete: {}", name);
}

// Call all three in order
pub fn run_all() {
  create_str();
  mutate_str();
  delete_str();
}

