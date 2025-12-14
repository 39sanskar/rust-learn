use chrono::{Local, Utc};

pub fn show_time() {
  // Get the current date and time in UTC
  let now = Utc::now();
  println!("Current date and time in Utc: {}", now);

  // Format the date and time
  let _formatted = now.format("%Y-%m-%d %H:%M:%S");

  // Get local time
  let local = Local::now();
  println!("Current date and time in local: {}", local);
}

// Cargo is the package manager.
