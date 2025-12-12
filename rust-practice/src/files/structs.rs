struct User{
  active: bool,
  username: String,
  email: String,
  sign_in_count: u64,
}

pub fn show_structs() {
  let user = User {
    active: true,
    username: String::from("someusername123"),
    email: String::from("someone@exmple.com"),
    sign_in_count: 1,
  };
  println!("User 1 username: {:?}", user.username);
}
