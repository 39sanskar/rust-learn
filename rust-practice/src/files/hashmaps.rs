/* 

Hashmaps stores a key value pair in rust
Similar to objects in JS
Dict in Python
Hashmaps in Java 
Maps in C++

*/

use std::collections::HashMap;

pub fn show_hashmaps() {
  let mut users = HashMap::new();

  // Insert some initial values
  users.insert(String::from("sanskar"), 22);
  users.insert(String::from("raman"), 32);
  users.insert(String::from("aman"), 19); 

  // --- 1. Get a value ---
  let first_user_age = users.get("sanskar");

  match first_user_age {
    Some(age) => println!("age is {}", age),
    None => println!("User not found in the DB"),
  }

  // --- 2. Update an existing value ---
  users.insert(String::from("raman"), 33); // overwrites the old value.
  println!("Updated Raman's age: {:?}", users.get("raman"));

  // --- 3. Check if user exists ---
  if users.contains_key("aman") {
        println!("Aman exists in the map");
  }

  // --- 4. Remove a user ---
  users.remove("aman");
  println!("After removing Aman: {:?}", users);

  // --- 5. Insert only if key does not exist (entry API) ---
  users.entry(String::from("raj")).or_insert(40);
  users.entry(String::from("sanskar")).or_insert(100); // already exists, no change

  println!("After entry API: {:?}", users);

  // --- 6. Iterate over HashMap ---
  println!("\nList of all users:");
  for (name, age) in &users {
    println!("{} -> {}", name, age);
  }
}

