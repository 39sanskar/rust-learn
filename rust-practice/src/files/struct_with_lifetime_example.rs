struct User<'a, 'b> {
  first_name: &'a str,
  last_name: &'b str,
}

pub fn struct_with_lifetime() {
  let user: User;
  let first_name = String::from("Sanskar");
  {
    let last_name = String::from("Mishra");
    user = User { first_name: &first_name, last_name: &last_name }; // This code doesn't compile Because last_name doesn't live long enough.
  }
  println!("The name of the user is {}", user.first_name)
}
