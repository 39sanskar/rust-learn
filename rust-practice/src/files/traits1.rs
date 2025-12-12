// Traits as parameters

trait Summary {
  fn summarize(&self) -> String;
}

struct User {
  name: String,
  age: u32,
}

impl Summary for User {
  fn summarize(&self) -> String {
      format!("{} is {} years old.", self.name, self.age)
  }
}

fn notify(item: &impl Summary) {
  println!("Breaking news! {}", item.summarize());
}

pub fn show_traits() {
  let user = User {
    name: String::from("Sanskar"),
    age: 22,
  };
  notify(&user);
}

// The impl Trait syntax works for straightforword cases but is actually syntax sugar for a longer from known as a  trait bound.

/* 

// Multiple Trait bounds  :[IMPORTANT]

pub fn notify<T: Summary + Fix>(item: &T) {
  println!("Breaking news! {}", item.summarize());
}

*/

