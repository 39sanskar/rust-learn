use chrono::Utc;

pub fn show_date_time() {
  let now = Utc::now();
  println!("Current time is {}", now);
}

// cargo add chrono
