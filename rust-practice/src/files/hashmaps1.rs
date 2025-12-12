use std::collections::HashMap;
use std::io;
pub fn show_hashmaps() {
  let mut users: HashMap<String, u32> = HashMap::new();

  loop {
    println!("\n--- User Management ---");
    println!("1. Add User");
    println!("2. Get User Age");
    println!("3. Update User Age and Name.");
    println!("4. Remove User");
    println!("5. Show All Users");
    println!("6. Exit");
    println!("Enter your choice: ");

    let choice = read_line().trim().to_string();

    match choice.as_str() {
      "1" => add_user(&mut users),
      "2" => get_user(&users),
      "3" => update_user(&mut users),
      "4" => remove_user(&mut users),
      "5" => print_users(&users),
      "6" => {
        println!("Exiting...");
        break;
      }
      _ => println!("Invalid choice. Try again!"),
    }
  }
}

fn add_user(users: &mut HashMap<String, u32>) {
  println!("Enter username: ");
  let name = read_line().trim().to_string();

  println!("Enter age: ");
  let age_input = read_line();
  let age: u32 = match age_input.trim().parse() {
    Ok(num) => num,
    Err(_) => {
      println!("Invalid age");
      return;
    }
  };

  users.insert(name.clone(), age);
  println!("User '{}' added successfully!", name);
}

fn get_user(users: &HashMap<String, u32>) {
  println!("Enter username to search: ");
  let name = read_line().trim().to_string();

  match users.get(&name) {
    Some(age) => println!("{} is {} years old.", name, age),
    None => println!("User '{}' not found.", name),
  }
}

fn update_user(users: &mut HashMap<String, u32>) {
  println!("Enter username to update: ");
  let old_name = read_line().trim().to_string();

  // Check if the user exists
  if let Some(age_value) = users.get(&old_name) {
    println!("User '{}' found with age {}", old_name, age_value);

    // ---------------------------
    // Update Age (Optional)
    // ---------------------------
    println!("Enter new age (or press ENTER to skip): ");
    let age_input = read_line();
    let new_age = if age_input.trim().is_empty() {
      *age_value // keep old age
    } else {
      match age_input.trim().parse::<u32>(){
        Ok(num) => num,
        Err(_) => {
          println!("Invalid age!");
          return;
        }
      }
    };

    // --------------------------
    // Update name (Optional)
    // --------------------------
    println!("Enter new name (or press ENTER to skip): ");
    let new_name_input = read_line();
    let new_name = if new_name_input.trim().is_empty() {
      old_name.clone() // keep old name
    } else {
      new_name_input.trim().to_string()
    };

    // Remove old entry
    users.remove(&old_name);

    // Insert new one with updated name & age
    users.insert(new_name.clone(), new_age);

    println!("Updated user '{}' -> '{}', age {}.", old_name, new_name, new_age);

  } else {
    println!("User '{}' not found.", old_name);
  }
}

fn remove_user(users: &mut HashMap<String, u32>) {
  println!("Enter username to remove: ");
  let name = read_line().trim().to_string();

  if users.remove(&name).is_some() {
    println!("User '{}' removed.", name);
  } else {
    println!("User '{}' not found.", name);
  }
}

fn print_users(users: &HashMap<String, u32>) {
  println!("\n--- All Users ---");

  if users.is_empty() {
    println!("No users found.");
    return;
  }

  for (name, age) in users {
    println!("{} -> {}", name, age);
  }
}

fn read_line() -> String {
  let mut input = String::new();
  match io::stdin().read_line(&mut input) { // Read user input into that String
    Ok(_) => {
      println!("Input read successfully");
      input.trim().to_string()   // Removes newline \n return cleaned input
    }
    Err(e) => {
      println!("Error reading input: {}", e);
      String::new() // return empty string on error
    }
  } 
}


/*

Summary 

unwrap() - Get value or crash without message
except(msg) - Get value or crash with custom message
match - Proper safe error handling.

*/