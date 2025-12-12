use chrono::Local;

pub fn show_time() {
  let now = Local::now();
  println!("current time is {}", now); 
}

// cargo add chrono 
