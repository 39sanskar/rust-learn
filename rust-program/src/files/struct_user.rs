struct User {
  first_name: String,
  last_name: String,
  age: i32,
}

pub fn show_struct() {
  let user = User {
    first_name: String::from("Sanskar"),
    last_name: String::from("Mishra"),
    age: 32,
  };

  println!("user name: {}, {}, age is: {}", user.first_name, user.last_name, user.age);
}
