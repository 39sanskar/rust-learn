// Traits => A trait defines the functionality a particular type has and can share with other types. We can use traits to define shared behaviour in an abstract way. We can trait bounds to specify that a generic type can be any type that has certain behaviour.

trait Summary {
  fn summarize(&self) -> String;
}

struct User {
  name: String,
  age: u32,
}

impl Summary for User {
  fn summarize(&self) -> String {
      return format!("User {} is {} years old", self.name, self.age);
  }
}

pub fn show_traits() {
  let user = User {
    name: String::from("Sanskar"),
    age: 21,
  };
  println!("{}", user.summarize())
}

